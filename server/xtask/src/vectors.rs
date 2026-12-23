//! `cargo xtask vectors` — run every cross-language vector family (CON-03).
//!
//! The runner is the executable half of `contracts/test-vectors/`. It evaluates
//! every implemented family through the real Rust crates and types that own the
//! rule (PF-T05, `K-06`, SAD v3.2 §6.5): `rust_decimal` for money, `time` for
//! UTC microsecond timestamps, `i64` for bigint, `ums-public-id` /
//! `ums-crypto` for the public identifier, `ums-crypto` for deterministic CBOR
//! and `COSE_Sign1`. A declared family is reported as `NOT IMPLEMENTED` and is
//! never counted as a pass — the plan forbids inventing the values (CON-03).

use std::collections::BTreeSet;
use std::path::Path;

use rust_decimal::{Decimal, RoundingStrategy};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use ums_config::Secret;
use ums_crypto::{cbor_deterministic_reencode, cose_sign1_verify, P256PublicKey};
use ums_public_id::{PublicIdCodec, TenantRef};
use uuid::Uuid;

use crate::gate::Violation;

/// Exit code for a vector failure, matching the gate numbering (41..47 in use).
pub const EXIT_VECTOR_FAILURE: u8 = 50;

/// The result of one case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaseOutcome {
    /// The case ran and produced exactly the expected value.
    Match,
    /// The case ran and produced something else. The string names both sides.
    Mismatch(String),
    /// The case was expected to fail and did not.
    UnexpectedSuccess,
}

/// The summary of one family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyReport {
    pub family: String,
    pub implemented: bool,
    pub blocked_by: String,
    pub passed: usize,
    pub failed: usize,
    pub failures: Vec<String>,
}

impl FamilyReport {
    fn is_pass(&self) -> bool {
        self.implemented && self.failed == 0 && self.passed > 0
    }
}

/// The whole run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorReport {
    pub families: Vec<FamilyReport>,
}

impl VectorReport {
    /// True only when every implemented family matched every case. A declared
    /// family never makes the run pass and never makes it fail; it is reported.
    #[must_use]
    pub fn all_implemented_passed(&self) -> bool {
        // A run with nothing implemented is not a pass: `Iterator::all` over an
        // empty set would return true and the gate would print PASS while
        // executing zero assertions, which is exactly the false-success claim
        // the M5 rules forbid.
        self.implemented_count() > 0
            && self
                .families
                .iter()
                .filter(|f| f.implemented)
                .all(FamilyReport::is_pass)
    }

    #[must_use]
    pub fn total_cases(&self) -> usize {
        self.families.iter().map(|f| f.passed + f.failed).sum()
    }

    #[must_use]
    pub fn implemented_count(&self) -> usize {
        self.families.iter().filter(|f| f.implemented).count()
    }

    #[must_use]
    pub fn declared_count(&self) -> usize {
        self.families.iter().filter(|f| !f.implemented).count()
    }
}

/// Run every family under `contracts/test-vectors`.
pub fn run(root: &Path) -> Result<VectorReport, Vec<Violation>> {
    let dir = root.join("contracts/test-vectors");
    let mut violations = Vec::new();
    let mut families = Vec::new();

    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if !name.starts_with('.') {
                        names.push(name.to_string());
                    }
                }
            }
        }
    }
    names.sort();

    if names.is_empty() {
        return Err(vec![Violation::new(
            "VECTOR-NO-FAMILIES",
            format!("{} holds no vector family", dir.display()),
        )]);
    }

    for name in names {
        match run_family(&dir.join(&name), &name) {
            Ok(report) => families.push(report),
            Err(v) => violations.push(v),
        }
    }

    if violations.is_empty() {
        Ok(VectorReport { families })
    } else {
        Err(violations)
    }
}

fn run_family(dir: &Path, name: &str) -> Result<FamilyReport, Violation> {
    let path = dir.join("cases.json");
    let text = std::fs::read_to_string(&path).map_err(|err| {
        Violation::new(
            "VECTOR-READ",
            format!("cannot read {}: {err}", path.display()),
        )
    })?;
    let doc: Value = serde_json::from_str(&text).map_err(|err| {
        Violation::new(
            "VECTOR-JSON",
            format!("{} is not JSON: {err}", path.display()),
        )
    })?;

    let declared_family = doc.get("family").and_then(Value::as_str).unwrap_or("");
    if declared_family != name {
        return Err(Violation::new(
            "VECTOR-FAMILY-NAME",
            format!(
                "{}: family is `{declared_family}` but the directory is `{name}`",
                path.display()
            ),
        ));
    }

    let implemented = doc
        .get("implemented")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let blocked_by = doc
        .get("blocked_by")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let cases = doc
        .get("cases")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    if !implemented {
        if !cases.is_empty() {
            return Err(Violation::new(
                "VECTOR-INVENTED",
                format!(
                    "{name}: implemented=false but {} case(s) present; CON-03 forbids \
                     inventing values for a family whose dependencies are unresolved",
                    cases.len()
                ),
            ));
        }
        if blocked_by.trim().is_empty() {
            return Err(Violation::new(
                "VECTOR-BLOCKER",
                format!("{name}: implemented=false without blocked_by"),
            ));
        }
        return Ok(FamilyReport {
            family: name.to_string(),
            implemented: false,
            blocked_by,
            passed: 0,
            failed: 0,
            failures: Vec::new(),
        });
    }

    if cases.is_empty() {
        return Err(Violation::new(
            "VECTOR-EMPTY",
            format!("{name}: implemented=true but there is no case"),
        ));
    }

    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut report = FamilyReport {
        family: name.to_string(),
        implemented: true,
        blocked_by,
        passed: 0,
        failed: 0,
        failures: Vec::new(),
    };

    for case in &cases {
        let id = case.get("id").and_then(Value::as_str).unwrap_or("<no id>");
        if !seen.insert(id.to_string()) {
            return Err(Violation::new(
                "VECTOR-DUPLICATE-ID",
                format!("{name}: case id `{id}` appears twice"),
            ));
        }
        match evaluate(name, case) {
            Ok(CaseOutcome::Match) => report.passed += 1,
            Ok(CaseOutcome::Mismatch(detail)) => {
                report.failed += 1;
                report.failures.push(format!("{name}/{id}: {detail}"));
            }
            Ok(CaseOutcome::UnexpectedSuccess) => {
                report.failed += 1;
                report.failures.push(format!(
                    "{name}/{id}: the contract requires a refusal and the case succeeded"
                ));
            }
            Err(message) => {
                report.failed += 1;
                report
                    .failures
                    .push(format!("{name}/{id}: malformed case: {message}"));
            }
        }
    }

    Ok(report)
}

/// Dispatch one case to its family implementation.
fn evaluate(family: &str, case: &Value) -> Result<CaseOutcome, String> {
    match family {
        "money" => Ok(money_case(case)),
        "time" => Ok(time_case(case)),
        "bigint" => Ok(bigint_case(case)),
        "public-id" => public_id_case(case),
        "cbor-deterministic" => cbor_case(case),
        "cose-sign1" => cose_case(case),
        other => Err(format!("no evaluator for family `{other}`")),
    }
}

// ---------------------------------------------------------------------------
// hex helpers (tests vectors carry lowercase hex)
// ---------------------------------------------------------------------------

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn hex_decode(text: &str) -> Result<Vec<u8>, &'static str> {
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err("odd hex length");
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for &[high_byte, low_byte] in bytes.as_chunks::<2>().0 {
        let high = hex_nibble(high_byte).ok_or("invalid hex digit")?;
        let low = hex_nibble(low_byte).ok_or("invalid hex digit")?;
        out.push((high << 4) | low);
    }
    Ok(out)
}

fn hex_encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

fn required_str<'a>(value: &'a Value, pointer: &str) -> Result<&'a str, String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field `{pointer}`"))
}

fn parse_uuid(text: &str) -> Result<Uuid, String> {
    Uuid::parse_str(text).map_err(|_| format!("invalid UUID `{text}`"))
}

// ---------------------------------------------------------------------------
// money (rust_decimal; SAD v3.2 §6.5)
// ---------------------------------------------------------------------------

/// Parse a money value from the JSON contract: a plain decimal string only.
fn parse_money_value(raw: &Value) -> Result<Decimal, &'static str> {
    let Value::String(text) = raw else {
        return Err("not_a_string");
    };
    if text.is_empty()
        || text.contains(['e', 'E'])
        || text.eq_ignore_ascii_case("nan")
        || text.eq_ignore_ascii_case("inf")
        || text.eq_ignore_ascii_case("-inf")
        || text.eq_ignore_ascii_case("+inf")
    {
        return Err("not_a_decimal_string");
    }
    Decimal::from_str_exact(text).map_err(|_| "not_a_decimal_string")
}

/// Whether `a / divisor` has a finite decimal expansion.
///
/// Reduce the ratio of the two integer mantissas: the quotient terminates iff
/// the reduced denominator has no prime factor other than 2 and 5. This avoids
/// `rust_decimal` rounding (for example `10.00 / 3` rounded to 28 places then
/// multiplied by 3 can compare equal to `10.00`).
fn is_exact_division(a: Decimal, divisor: Decimal) -> bool {
    let divisor_mantissa = divisor.mantissa().unsigned_abs();
    let mut remainder = a.mantissa().unsigned_abs();
    let mut gcd = divisor_mantissa;
    while remainder != 0 {
        let next = gcd % remainder;
        gcd = remainder;
        remainder = next;
    }
    let mut reduced = divisor_mantissa / gcd;
    while reduced.is_multiple_of(2) {
        reduced /= 2;
    }
    while reduced.is_multiple_of(5) {
        reduced /= 5;
    }
    reduced == 1
}

fn money_case(case: &Value) -> CaseOutcome {
    let expect = case.get("expect").cloned().unwrap_or(Value::Null);
    if let Some(expected_error) = expect.get("error").and_then(Value::as_str) {
        return match money_compute(case) {
            Err(actual) if actual == expected_error => CaseOutcome::Match,
            Err(actual) => CaseOutcome::Mismatch(format!(
                "expected refusal `{expected_error}`, got `{actual}`"
            )),
            Ok(_) => CaseOutcome::UnexpectedSuccess,
        };
    }

    match money_compute(case) {
        Err(actual) => {
            CaseOutcome::Mismatch(format!("expected a value, got the refusal `{actual}`"))
        }
        Ok((raw, display)) => {
            let want_raw = expect.get("raw").and_then(Value::as_str).unwrap_or("");
            let want_display = expect.get("display").and_then(Value::as_str).unwrap_or("");
            if raw == want_raw && display == want_display {
                CaseOutcome::Match
            } else {
                CaseOutcome::Mismatch(format!(
                    "raw expected {want_raw:?} got {raw:?}; display expected \
                     {want_display:?} got {display:?}"
                ))
            }
        }
    }
}

fn money_compute(case: &Value) -> Result<(String, String), &'static str> {
    let op = case.get("op").and_then(Value::as_str).ok_or("missing op")?;
    let a = parse_money_value(case.get("a").unwrap_or(&Value::Null))?;
    let b_raw = case.get("b").cloned().unwrap_or(Value::Null);

    let result = match op {
        "add" => a
            .checked_add(parse_money_value(&b_raw)?)
            .ok_or("out_of_range")?,
        "sub" => a
            .checked_sub(parse_money_value(&b_raw)?)
            .ok_or("out_of_range")?,
        "mul" => a
            .checked_mul(parse_money_value(&b_raw)?)
            .ok_or("out_of_range")?,
        "div" => {
            let divisor = parse_money_value(&b_raw)?;
            if divisor.is_zero() {
                return Err("division_by_zero");
            }
            if !is_exact_division(a, divisor) {
                return Err("inexact_division");
            }
            a.checked_div(divisor).ok_or("out_of_range")?
        }
        "round" => a,
        other => {
            return Err(if other.is_empty() {
                "missing op"
            } else {
                "unknown_op"
            })
        }
    };

    // `raw`: exact value with trailing zeros removed.
    let raw = result.normalize().to_string();
    // `display`: quantised to 2 decimals with half-up (away from zero) rounding.
    let mut display = result.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    display.rescale(2);
    if display.scale() != 2 {
        return Err("out_of_range");
    }
    Ok((raw, display.to_string()))
}

// ---------------------------------------------------------------------------
// time (time crate; UTC, at most microsecond precision; SAD v3.2 §6.5)
// ---------------------------------------------------------------------------

/// Parse a canonical UTC instant to epoch microseconds, or name the refusal.
fn parse_instant(text: &str) -> Result<i64, &'static str> {
    let bytes = text.as_bytes();
    // The zone diagnostic must be decided before any length check: a value that
    // is too short *because* it has no designator is `missing_zone`, not a
    // generic shape failure. Both are refusals, but the vector names them apart.
    if !text.ends_with('Z') {
        let has_offset = text
            .rfind(['+', '-'])
            .is_some_and(|index| index > 10 && text.len() - index >= 5);
        if has_offset {
            return Err("non_utc_offset");
        }
        // `missing_zone` is reserved for a timestamp that is otherwise a
        // well-formed ISO-8601 local date-time (`YYYY-MM-DDTHH:MM:SS[.frac]`);
        // anything else is a shape failure. Without this check every non-`Z`
        // string, including free text such as `yesterday`, looked like a
        // missing designator and the two refusals became indistinguishable.
        let shape_ok = bytes.len() >= 19
            && bytes.get(4) == Some(&b'-')
            && bytes.get(7) == Some(&b'-')
            && matches!(bytes.get(10), Some(b'T' | b' '))
            && bytes.get(13) == Some(&b':')
            && bytes.get(16) == Some(&b':')
            && [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
                .iter()
                .all(|i| bytes.get(*i).is_some_and(u8::is_ascii_digit));
        return Err(if shape_ok {
            "missing_zone"
        } else {
            "not_iso8601"
        });
    }
    if bytes.len() < 20 {
        return Err("not_iso8601");
    }
    // `timestamptz` carries microseconds; reject finer fractional precision
    // before the `time` parser silently accepts nanoseconds.
    let body = &text[..text.len() - 1];
    if let Some((_, fraction)) = body.split_once('.') {
        if fraction.len() > 6 && fraction.bytes().all(|b| b.is_ascii_digit()) {
            return Err("too_many_fractional_digits");
        }
    }

    let parsed = OffsetDateTime::parse(text, &Rfc3339).map_err(|_| "not_iso8601")?;
    // The wire form is UTC (`Z`); normalise defensively and keep microseconds.
    let utc = parsed.to_offset(time::UtcOffset::UTC);
    let nanos = utc.unix_timestamp_nanos();
    if nanos % 1_000 != 0 {
        return Err("too_many_fractional_digits");
    }
    i64::try_from(nanos / 1_000).map_err(|_| "out_of_range")
}

fn time_case(case: &Value) -> CaseOutcome {
    let expect = case.get("expect").cloned().unwrap_or(Value::Null);
    let input = case.get("input").cloned().unwrap_or(Value::Null);

    let parsed = match &input {
        Value::String(text) => parse_instant(text),
        _ => Err("not_a_string"),
    };

    if let Some(expected_error) = expect.get("error").and_then(Value::as_str) {
        return match parsed {
            Err(actual) if actual == expected_error => CaseOutcome::Match,
            Err(actual) => CaseOutcome::Mismatch(format!(
                "expected refusal `{expected_error}`, got `{actual}`"
            )),
            Ok(value) => CaseOutcome::Mismatch(format!(
                "expected refusal `{expected_error}`, got epoch_micros {value}"
            )),
        };
    }

    let Some(want) = expect.get("epoch_micros").and_then(Value::as_i64) else {
        return CaseOutcome::Mismatch("case has neither epoch_micros nor error".to_string());
    };
    match parsed {
        Ok(actual) if actual == want => CaseOutcome::Match,
        Ok(actual) => CaseOutcome::Mismatch(format!("epoch_micros expected {want}, got {actual}")),
        Err(actual) => CaseOutcome::Mismatch(format!(
            "expected epoch_micros {want}, got the refusal `{actual}`"
        )),
    }
}

// ---------------------------------------------------------------------------
// bigint (i64; JSON string transport; SAD v3.2 §6.5)
// ---------------------------------------------------------------------------

fn bigint_case(case: &Value) -> CaseOutcome {
    let expect = case.get("expect").cloned().unwrap_or(Value::Null);
    let input = case.get("input").cloned().unwrap_or(Value::Null);

    let parsed = parse_bigint(&input);

    if let Some(expected_error) = expect.get("error").and_then(Value::as_str) {
        return match parsed {
            Err(actual) if actual == expected_error => CaseOutcome::Match,
            Err(actual) => CaseOutcome::Mismatch(format!(
                "expected refusal `{expected_error}`, got `{actual}`"
            )),
            Ok(value) => {
                CaseOutcome::Mismatch(format!("expected refusal `{expected_error}`, got {value}"))
            }
        };
    }

    let want_i64 = expect.get("i64").and_then(Value::as_str).unwrap_or("");
    let want_js_safe = expect
        .get("js_safe")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    match parsed {
        Err(actual) => {
            CaseOutcome::Mismatch(format!("expected {want_i64}, got the refusal `{actual}`"))
        }
        Ok(value) => {
            let actual_i64 = value.to_string();
            let actual_js_safe = (-(1i64 << 53)..(1i64 << 53)).contains(&value);
            if actual_i64 == want_i64 && actual_js_safe == want_js_safe {
                CaseOutcome::Match
            } else {
                CaseOutcome::Mismatch(format!(
                    "i64 expected {want_i64:?} got {actual_i64:?}; js_safe expected \
                     {want_js_safe} got {actual_js_safe}"
                ))
            }
        }
    }
}

fn parse_bigint(raw: &Value) -> Result<i64, &'static str> {
    let Value::String(text) = raw else {
        return Err("not_a_string");
    };
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err("not_a_string");
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return Err("not_canonical");
    }
    if text == "-0" {
        return Err("not_canonical");
    }
    let magnitude: u64 = digits.parse().map_err(|_| "out_of_range")?;
    if negative {
        if magnitude > i64::MAX as u64 + 1 {
            return Err("out_of_range");
        }
        if magnitude == i64::MAX as u64 + 1 {
            return Ok(i64::MIN);
        }
        return i64::try_from(magnitude)
            .map(|v| -v)
            .map_err(|_| "out_of_range");
    }
    i64::try_from(magnitude).map_err(|_| "out_of_range")
}

// ---------------------------------------------------------------------------
// public-id (ums-public-id; SAD v3.2 §12.3 rule 3 / AC-039, §15.10 / TD-07)
// ---------------------------------------------------------------------------

fn public_id_case(case: &Value) -> Result<CaseOutcome, String> {
    let key_bytes =
        hex_decode(required_str(case, "/key_hex")?).map_err(|err| format!("key_hex: {err}"))?;
    let codec = PublicIdCodec::new(Secret::new(key_bytes));
    let code = required_str(case, "/tenant/code")?;
    let tenant_id = parse_uuid(required_str(case, "/tenant/id")?)?;
    let tenant = TenantRef::new(code, tenant_id)
        .map_err(|err| format!("tenant rejected: {}", err.code()))?;

    if let Some(entity_text) = case.get("uuid").and_then(Value::as_str) {
        let entity = parse_uuid(entity_text)?;
        let want_id = required_str(case, "/expect/public_id")?;
        let want_b32 = required_str(case, "/expect/base32")?;
        let actual = codec.encode(&tenant, entity);
        let actual_str = actual.as_str();
        let segment = actual_str.get(2..28).unwrap_or("");
        return Ok(if actual_str == want_id && segment == want_b32 {
            CaseOutcome::Match
        } else {
            CaseOutcome::Mismatch(format!(
                "public_id expected {want_id:?} (base32 {want_b32:?}), got {actual_str:?} \
                 (base32 {segment:?})"
            ))
        });
    }

    if let Some(text) = case.get("decode").and_then(Value::as_str) {
        let expected_error = case.pointer("/expect/error").and_then(Value::as_str);
        let expected_uuid = case.pointer("/expect/uuid").and_then(Value::as_str);
        let outcome = match codec.decode(&tenant, text) {
            Ok(actual) => match (expected_uuid, expected_error) {
                (Some(want), _) => {
                    let want_uuid = parse_uuid(want)?;
                    if actual == want_uuid {
                        CaseOutcome::Match
                    } else {
                        CaseOutcome::Mismatch(format!("uuid expected {want_uuid}, got {actual}"))
                    }
                }
                (None, Some(want_error)) => CaseOutcome::Mismatch(format!(
                    "expected error `{want_error}`, decoded to {actual}"
                )),
                (None, None) => {
                    CaseOutcome::Mismatch("case lacks uuid/error expectation".to_string())
                }
            },
            Err(err) => match (expected_uuid, expected_error) {
                (_, Some(want_error)) => {
                    if err.code() == want_error {
                        CaseOutcome::Match
                    } else {
                        CaseOutcome::Mismatch(format!(
                            "expected error `{want_error}`, got `{}`",
                            err.code()
                        ))
                    }
                }
                (Some(want), None) => CaseOutcome::Mismatch(format!(
                    "expected uuid {want}, got error `{}`",
                    err.code()
                )),
                (None, None) => {
                    CaseOutcome::Mismatch("case lacks uuid/error expectation".to_string())
                }
            },
        };
        return Ok(outcome);
    }

    Err("case has neither uuid nor decode".to_string())
}

// ---------------------------------------------------------------------------
// cbor-deterministic (ums-crypto; RFC 8949 §4.2.1; CRY-01/CRY-02)
// ---------------------------------------------------------------------------

fn cbor_case(case: &Value) -> Result<CaseOutcome, String> {
    let input = hex_decode(required_str(case, "/input_cbor_hex")?)
        .map_err(|err| format!("input_cbor_hex: {err}"))?;
    let want = required_str(case, "/expect/cbor_hex")?;
    match cbor_deterministic_reencode(&input) {
        Ok(actual) => {
            let got = hex_encode(&actual);
            Ok(if got == want {
                CaseOutcome::Match
            } else {
                CaseOutcome::Mismatch(format!("cbor_hex expected {want}, got {got}"))
            })
        }
        Err(err) => Ok(CaseOutcome::Mismatch(format!(
            "expected {want}, got error `{}`",
            err.code()
        ))),
    }
}

// ---------------------------------------------------------------------------
// cose-sign1 (ums-crypto; RFC 9052 ES256 `COSE_Sign1`; CRY-03)
// ---------------------------------------------------------------------------

fn cose_case(case: &Value) -> Result<CaseOutcome, String> {
    let message = hex_decode(required_str(case, "/message_hex")?)
        .map_err(|err| format!("message_hex: {err}"))?;
    let x = hex_decode(required_str(case, "/public_key/x_hex")?)
        .map_err(|err| format!("public_key.x_hex: {err}"))?;
    let y = hex_decode(required_str(case, "/public_key/y_hex")?)
        .map_err(|err| format!("public_key.y_hex: {err}"))?;
    let expected_kid = required_str(case, "/expected_kid")?;
    let key = P256PublicKey::from_xy(&x, &y)
        .map_err(|err| format!("public key rejected: {}", err.code()))?;
    let result = cose_sign1_verify(&message, &key, expected_kid.as_bytes());
    let expected_error = case.pointer("/expect/error").and_then(Value::as_str);
    let expected_payload = case.pointer("/expect/payload_hex").and_then(Value::as_str);

    match result {
        Ok(payload) => {
            let got = hex_encode(payload.as_bytes());
            if let Some(want_error) = expected_error {
                Ok(CaseOutcome::Mismatch(format!(
                    "expected error `{want_error}`, verified payload {got}"
                )))
            } else if let Some(want) = expected_payload {
                Ok(if got == want {
                    CaseOutcome::Match
                } else {
                    CaseOutcome::Mismatch(format!("payload expected {want}, got {got}"))
                })
            } else {
                Err("case has neither payload_hex nor error".to_string())
            }
        }
        Err(err) => {
            if let Some(want_error) = expected_error {
                Ok(if err.code() == want_error {
                    CaseOutcome::Match
                } else {
                    CaseOutcome::Mismatch(format!(
                        "expected error `{want_error}`, got `{}`",
                        err.code()
                    ))
                })
            } else if let Some(want) = expected_payload {
                Ok(CaseOutcome::Mismatch(format!(
                    "expected payload {want}, got error `{}`",
                    err.code()
                )))
            } else {
                Err("case has neither payload_hex nor error".to_string())
            }
        }
    }
}

/// Render the run as the report the CLI prints.
#[must_use]
pub fn render(report: &VectorReport) -> String {
    let mut out = String::new();
    for family in &report.families {
        if family.implemented {
            out.push_str(&format!(
                "vectors: {:<20} IMPLEMENTED  {} passed, {} failed\n",
                family.family, family.passed, family.failed
            ));
            for failure in &family.failures {
                out.push_str(&format!("    FAIL {failure}\n"));
            }
        } else {
            out.push_str(&format!(
                "vectors: {:<20} NOT IMPLEMENTED (blocked by {})\n",
                family.family,
                if family.blocked_by.is_empty() {
                    "the sources"
                } else {
                    &family.blocked_by
                }
            ));
        }
    }
    out.push_str(&format!(
        "vectors: {} implemented, {} declared not implemented, {} case(s) executed\n",
        report.implemented_count(),
        report.declared_count(),
        report.total_cases()
    ));
    if report.all_implemented_passed() {
        out.push_str("vectors: PASS (every implemented case matched exactly)\n");
    } else {
        out.push_str("vectors: FAIL (see the FAIL lines; a declared family is not a failure)\n");
    }
    out
}

/// The report as JSON, for a CI log or the execution log's evidence table.
#[must_use]
pub fn report_json(report: &VectorReport) -> Value {
    json!({
        "implemented": report.implemented_count(),
        "declared_not_implemented": report.declared_count(),
        "cases_executed": report.total_cases(),
        "passed": report.all_implemented_passed(),
        "families": report.families.iter().map(|f| json!({
            "family": f.family,
            "implemented": f.implemented,
            "blocked_by": f.blocked_by,
            "passed": f.passed,
            "failed": f.failed,
            "failures": f.failures,
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    // Test bodies assert with `expect`/`unwrap` so that a wrong value aborts that test
    // with its message. The workspace `deny` for these lints guards production paths;
    // this allowance is scoped to this module only and changes no workspace policy.
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{
        money_compute, parse_bigint, parse_instant, parse_money_value, public_id_case, CaseOutcome,
        FamilyReport, VectorReport,
    };
    use serde_json::json;

    #[test]
    fn money_010_plus_020_is_exact() {
        let case = json!({"op": "add", "a": "0.1", "b": "0.2"});
        assert_eq!(
            money_compute(&case),
            Ok(("0.3".to_string(), "0.30".to_string()))
        );
    }

    #[test]
    fn money_half_up_away_from_zero() {
        for (input, expected) in [("1.005", "1.01"), ("2.675", "2.68"), ("-1.005", "-1.01")] {
            let case = json!({"op": "round", "a": input, "b": null});
            let (raw, display) = money_compute(&case).expect("round result");
            assert_eq!(raw, input);
            assert_eq!(display, expected);
        }
    }

    #[test]
    fn money_refuses_a_json_number_and_an_exponent() {
        assert_eq!(parse_money_value(&json!(0.1)), Err("not_a_string"));
        assert_eq!(
            parse_money_value(&json!("1e5")),
            Err("not_a_decimal_string")
        );
        assert_eq!(
            parse_money_value(&json!("NaN")),
            Err("not_a_decimal_string")
        );
    }

    #[test]
    fn money_division_is_exact_or_refused() {
        let exact = json!({"op": "div", "a": "10.00", "b": "4"});
        assert_eq!(
            money_compute(&exact),
            Ok(("2.5".to_string(), "2.50".to_string()))
        );
        let inexact = json!({"op": "div", "a": "10.00", "b": "3"});
        assert_eq!(money_compute(&inexact), Err("inexact_division"));
        let zero = json!({"op": "div", "a": "10.00", "b": "0"});
        assert_eq!(money_compute(&zero), Err("division_by_zero"));
    }

    #[test]
    fn time_parses_and_refuses() {
        assert_eq!(
            parse_instant("2026-12-06T09:15:42.123456Z"),
            Ok(1_796_548_542_123_456)
        );
        assert_eq!(parse_instant("1970-01-01T00:00:00Z"), Ok(0));
        assert_eq!(parse_instant("2026-12-06T09:15:42"), Err("missing_zone"));
        assert_eq!(
            parse_instant("2026-12-06T11:15:42+02:00"),
            Err("non_utc_offset")
        );
        assert_eq!(
            parse_instant("2026-12-06T09:15:42.123456789Z"),
            Err("too_many_fractional_digits")
        );
        assert_eq!(parse_instant("yesterday"), Err("not_iso8601"));
    }

    #[test]
    fn bigint_boundaries() {
        assert_eq!(parse_bigint(&json!("9223372036854775807")), Ok(i64::MAX));
        assert_eq!(parse_bigint(&json!("-9223372036854775808")), Ok(i64::MIN));
        assert_eq!(
            parse_bigint(&json!("9223372036854775808")),
            Err("out_of_range")
        );
        assert_eq!(parse_bigint(&json!("007")), Err("not_canonical"));
        assert_eq!(
            parse_bigint(&json!(9007199254740993i64)),
            Err("not_a_string")
        );
    }

    #[test]
    fn public_id_is_evaluated_by_ums_public_id() {
        let case = json!({
            "key_hex": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
            "tenant": {
                "code": "SD",
                "id": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"
            },
            "uuid": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104",
            "expect": {
                "base32": "AGNG6C34GF6S5G2BH4WIUXLBAQ",
                "public_id": "SDAGNG6C34GF6S5G2BH4WIUXLBAQ2MYH5KWB3VVWO"
            }
        });
        assert_eq!(
            public_id_case(&case).expect("well-formed case"),
            CaseOutcome::Match
        );
        let decode = json!({
            "key_hex": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
            "tenant": {
                "code": "SD",
                "id": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"
            },
            "decode": "SDAGNG6C34GF6S5G2BH4WIUXLBAQ2MYH5KWB3VVWO",
            "expect": {"uuid": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"}
        });
        assert_eq!(
            public_id_case(&decode).expect("well-formed case"),
            CaseOutcome::Match
        );
    }

    #[test]
    fn a_declared_family_never_counts_as_a_pass() {
        let report = VectorReport {
            families: vec![FamilyReport {
                family: "cose-sign1".to_string(),
                implemented: false,
                blocked_by: "SP-03".to_string(),
                passed: 0,
                failed: 0,
                failures: Vec::new(),
            }],
        };
        assert!(
            !report.all_implemented_passed(),
            "no implemented family means no pass"
        );
        assert_eq!(report.declared_count(), 1);
    }

    #[test]
    fn a_failed_case_breaks_the_run() {
        let report = VectorReport {
            families: vec![
                FamilyReport {
                    family: "money".to_string(),
                    implemented: true,
                    blocked_by: String::new(),
                    passed: 3,
                    failed: 1,
                    failures: vec!["money/x: mismatch".to_string()],
                },
                FamilyReport {
                    family: "close-code".to_string(),
                    implemented: false,
                    blocked_by: "—".to_string(),
                    passed: 0,
                    failed: 0,
                    failures: Vec::new(),
                },
            ],
        };
        assert!(!report.all_implemented_passed());
    }

    #[test]
    fn outcomes_are_distinguishable() {
        assert_ne!(CaseOutcome::Match, CaseOutcome::UnexpectedSuccess);
    }
}
