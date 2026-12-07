//! `cargo xtask vectors` — run every cross-language vector family (CON-03).
//!
//! The runner is the executable half of `contracts/test-vectors/`. It asserts the
//! four families whose rules the sources fully determine, and it *declares* the
//! five whose rules they do not. A declared family is reported as
//! `NOT IMPLEMENTED` and is never counted as a pass — the plan forbids inventing
//! the values (CON-03).
//!
//! Implementations here are deliberately minimal and dependency-free: money uses
//! exact integer arithmetic on a scaled `i128`, because `rust_decimal` is not in
//! the offline crate set, and a float would make the vectors vacuous (that is the
//! whole point of `0.1+0.2` and `2.675`). When `ums-money` lands in Phase 1 this
//! module is replaced by a call into it; the vectors do not change.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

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
        "public-id" => Ok(public_id_case(case)),
        other => Err(format!("no evaluator for family `{other}`")),
    }
}

// ---------------------------------------------------------------------------
// money
// ---------------------------------------------------------------------------

/// A decimal amount held as `value * 10^-scale`, exactly. Parsing refuses a
/// JSON number, exponent notation, and anything that is not a plain decimal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Amount {
    value: i128,
    scale: u32,
}

impl Amount {
    fn parse(raw: &Value) -> Result<Self, &'static str> {
        let Value::String(text) = raw else {
            return Err("not_a_string");
        };
        let text = text.trim();
        // Plain decimal only: no exponent, no NaN/Infinity, no leading '+'.
        if text.is_empty() {
            return Err("not_a_decimal_string");
        }
        if text.contains(['e', 'E'])
            || text.eq_ignore_ascii_case("nan")
            || text.eq_ignore_ascii_case("inf")
            || text.eq_ignore_ascii_case("-inf")
        {
            return Err("not_a_decimal_string");
        }
        let (negative, body) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (integer, fraction) = match body.split_once('.') {
            Some((i, f)) => (i, f),
            None => (body, ""),
        };
        if integer.is_empty() && fraction.is_empty() {
            return Err("not_a_decimal_string");
        }
        if !integer.chars().all(|c| c.is_ascii_digit())
            || !fraction.chars().all(|c| c.is_ascii_digit())
        {
            return Err("not_a_decimal_string");
        }
        let digits = format!("{integer}{fraction}");
        let trimmed = digits.trim_start_matches('0');
        let unscaled: i128 = if trimmed.is_empty() {
            0
        } else {
            trimmed.parse().map_err(|_| "out_of_range")?
        };
        Ok(Self {
            value: if negative { -unscaled } else { unscaled },
            scale: fraction.len() as u32,
        })
    }

    fn rescale(self, scale: u32) -> Option<i128> {
        if scale >= self.scale {
            let factor = 10i128.checked_pow(scale - self.scale)?;
            self.value.checked_mul(factor)
        } else {
            // Exact only when the dropped digits are zero; the vectors never
            // require a lossy rescale, so refuse rather than round implicitly.
            let factor = 10i128.checked_pow(self.scale - scale)?;
            (self.value % factor == 0).then(|| self.value / factor)
        }
    }

    fn add(self, other: Self) -> Option<Self> {
        let scale = self.scale.max(other.scale);
        Some(Self {
            value: self.rescale(scale)?.checked_add(other.rescale(scale)?)?,
            scale,
        })
    }

    fn sub(self, other: Self) -> Option<Self> {
        let scale = self.scale.max(other.scale);
        Some(Self {
            value: self.rescale(scale)?.checked_sub(other.rescale(scale)?)?,
            scale,
        })
    }

    fn mul(self, other: Self) -> Option<Self> {
        Some(Self {
            value: self.value.checked_mul(other.value)?,
            scale: self.scale.checked_add(other.scale)?,
        })
    }

    fn div(self, other: Self) -> Option<Self> {
        if other.value == 0 {
            return None;
        }
        // Exact division only: multiply the numerator by the scale difference so
        // the quotient is an integer, then require it to divide evenly.
        let target_scale = self.scale.max(other.scale);
        let numerator = self.rescale(target_scale)?;
        let denominator = other.rescale(other.scale)?;
        let shifted = numerator.checked_mul(10i128.checked_pow(other.scale)?)?;
        if shifted % denominator != 0 {
            return None;
        }
        Some(Self {
            value: shifted / denominator,
            scale: target_scale,
        })
    }

    /// Exact value with trailing zeros removed (`1.50` -> `1.5`, `20.00` -> `20`).
    fn raw_string(self) -> String {
        let negative = self.value < 0;
        let mut digits = self.value.unsigned_abs().to_string();
        let scale = self.scale as usize;
        while digits.len() <= scale {
            digits.insert(0, '0');
        }
        let split = digits.len() - scale;
        let (integer, fraction) = digits.split_at(split);
        let fraction = fraction.trim_end_matches('0');
        let sign = if negative && (self.value != 0) {
            "-"
        } else {
            ""
        };
        if fraction.is_empty() {
            format!("{sign}{integer}")
        } else {
            format!("{sign}{integer}.{fraction}")
        }
    }

    /// Half-up (away from zero) to exactly `scale` decimals.
    fn display_string(self, scale: u32) -> Option<String> {
        let value = if scale >= self.scale {
            let factor = 10i128.checked_pow(scale - self.scale)?;
            self.value.checked_mul(factor)?
        } else {
            let factor = 10i128.checked_pow(self.scale - scale)?;
            // Truncate toward zero, then round the magnitude half-up. Using the
            // magnitude keeps the rule symmetric about zero (`-1.005` -> `-1.01`);
            // a floored quotient would have to bump in the opposite direction
            // for negatives, which is easy to get wrong (it was).
            let quotient = self.value / factor;
            let remainder = (self.value % factor).abs();
            let bump = i128::from(remainder * 2 >= factor);
            quotient.checked_add(if self.value < 0 { -bump } else { bump })?
        };
        let negative = value < 0;
        let digits = value.unsigned_abs().to_string();
        let mut digits = digits;
        let scale_usize = scale as usize;
        while digits.len() <= scale_usize {
            digits.insert(0, '0');
        }
        let split = digits.len() - scale_usize;
        let (integer, fraction) = digits.split_at(split);
        let sign = if negative { "-" } else { "" };
        if scale == 0 {
            Some(format!("{sign}{integer}"))
        } else {
            Some(format!("{sign}{integer}.{fraction}"))
        }
    }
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
    let a = Amount::parse(case.get("a").unwrap_or(&Value::Null))?;
    let b_raw = case.get("b").cloned().unwrap_or(Value::Null);

    let result = match op {
        "add" => a.add(Amount::parse(&b_raw)?),
        "sub" => a.sub(Amount::parse(&b_raw)?),
        "mul" => a.mul(Amount::parse(&b_raw)?),
        "div" => {
            let divisor = Amount::parse(&b_raw)?;
            if divisor.value == 0 {
                return Err("division_by_zero");
            }
            Some(a.div(divisor).ok_or("inexact_division")?)
        }
        "round" => Some(a),
        other => {
            return Err(if other.is_empty() {
                "missing op"
            } else {
                "unknown_op"
            })
        }
    };

    let Some(result) = result else {
        return Err("out_of_range");
    };
    let raw = result.raw_string();
    let display = result.display_string(2).ok_or("out_of_range")?;
    Ok((raw, display))
}

// ---------------------------------------------------------------------------
// time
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
    let digits = |start: usize, len: usize| -> Option<i64> {
        let slice = bytes.get(start..start + len)?;
        let mut value = 0i64;
        for byte in slice {
            if !byte.is_ascii_digit() {
                return None;
            }
            value = value * 10 + i64::from(byte - b'0');
        }
        Some(value)
    };
    let year = digits(0, 4).ok_or("not_iso8601")?;
    if bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
        return Err("not_iso8601");
    }
    let month = digits(5, 2).ok_or("not_iso8601")?;
    let day = digits(8, 2).ok_or("not_iso8601")?;
    if bytes.get(10) != Some(&b'T') || bytes.get(13) != Some(&b':') || bytes.get(16) != Some(&b':')
    {
        return Err("not_iso8601");
    }
    let hour = digits(11, 2).ok_or("not_iso8601")?;
    let minute = digits(14, 2).ok_or("not_iso8601")?;
    let second = digits(17, 2).ok_or("not_iso8601")?;
    if month == 0 || month > 12 || day == 0 || day > 31 || hour > 23 || minute > 59 || second > 60 {
        return Err("not_iso8601");
    }

    let mut micros_fraction = 0i64;
    let rest = &text[19..text.len() - 1];
    if !rest.is_empty() {
        let Some(fraction) = rest.strip_prefix('.') else {
            return Err("not_iso8601");
        };
        if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return Err("not_iso8601");
        }
        if fraction.len() > 6 {
            return Err("too_many_fractional_digits");
        }
        let padded = format!("{fraction:0<6}");
        micros_fraction = padded.parse().map_err(|_| "not_iso8601")?;
    }

    let days = days_from_civil(year, month, day);
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    seconds
        .checked_mul(1_000_000)
        .and_then(|micros| micros.checked_add(micros_fraction))
        .ok_or("out_of_range")
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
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
// bigint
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
// public-id (base32 segment only; the MAC is DEC-08, see NOTES.md)
// ---------------------------------------------------------------------------

const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn encode_base32(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in bytes {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            let index = ((buffer >> (bits - 5)) & 0x1f) as usize;
            out.push(char::from(BASE32[index]));
            bits -= 5;
        }
    }
    if bits > 0 {
        let index = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(char::from(BASE32[index]));
    }
    out
}

fn decode_base32(text: &str) -> Result<Vec<u8>, &'static str> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err("bad_length");
    }
    if (bytes.len() * 5) % 8 >= 5 {
        return Err("bad_length");
    }
    let mut out = Vec::with_capacity(bytes.len() * 5 / 8);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in bytes {
        let index = BASE32
            .iter()
            .position(|c| c == byte)
            .ok_or("bad_base32_char")?;
        buffer = (buffer << 5) | index as u32;
        bits += 5;
        if bits >= 8 {
            out.push(((buffer >> (bits - 8)) & 0xff) as u8);
            bits -= 8;
        }
    }
    // Unused tail bits must be zero, or the same bytes have a second spelling.
    if bits > 0 && (buffer & ((1 << bits) - 1)) != 0 {
        return Err("non_canonical_padding");
    }
    Ok(out)
}

fn uuid_to_bytes(text: &str) -> Result<[u8; 16], &'static str> {
    let compact: String = text.chars().filter(|c| *c != '-').collect();
    if compact.len() != 32 || !compact.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("bad_uuid");
    }
    let mut out = [0u8; 16];
    for (index, slot) in out.iter_mut().enumerate() {
        let slice = &compact[index * 2..index * 2 + 2];
        *slot = u8::from_str_radix(slice, 16).map_err(|_| "bad_uuid")?;
    }
    Ok(out)
}

fn bytes_to_uuid(bytes: &[u8]) -> Result<String, &'static str> {
    if bytes.len() != 16 {
        return Err("bad_length");
    }
    let mut text = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        text.push_str(&format!("{byte:02x}"));
    }
    Ok(text)
}

fn public_id_case(case: &Value) -> CaseOutcome {
    let expect = case.get("expect").cloned().unwrap_or(Value::Null);

    if let Some(uuid) = case.get("uuid").and_then(Value::as_str) {
        let computed = uuid_to_bytes(uuid).map(|bytes| encode_base32(&bytes));
        let want = expect.get("base32").and_then(Value::as_str).unwrap_or("");
        return match computed {
            Ok(actual) if actual == want => CaseOutcome::Match,
            Ok(actual) => {
                CaseOutcome::Mismatch(format!("base32 expected {want:?}, got {actual:?}"))
            }
            Err(actual) => CaseOutcome::Mismatch(format!("uuid rejected: {actual}")),
        };
    }

    if let Some(text) = case.get("decode").and_then(Value::as_str) {
        let computed = decode_base32(text).and_then(|bytes| bytes_to_uuid(&bytes));
        if let Some(expected_error) = expect.get("error").and_then(Value::as_str) {
            return match computed {
                Err(actual) if actual == expected_error => CaseOutcome::Match,
                Err(actual) => CaseOutcome::Mismatch(format!(
                    "expected refusal `{expected_error}`, got `{actual}`"
                )),
                Ok(value) => CaseOutcome::Mismatch(format!(
                    "expected refusal `{expected_error}`, decoded to {value}"
                )),
            };
        }
        let want = expect.get("uuid").and_then(Value::as_str).unwrap_or("");
        return match computed {
            Ok(actual) if actual == want => CaseOutcome::Match,
            Ok(actual) => CaseOutcome::Mismatch(format!("expected {want:?}, decoded {actual:?}")),
            Err(actual) => {
                CaseOutcome::Mismatch(format!("expected {want:?}, got refusal {actual}"))
            }
        };
    }

    CaseOutcome::Mismatch("case has neither uuid nor decode".to_string())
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
        decode_base32, encode_base32, parse_bigint, parse_instant, Amount, CaseOutcome,
        FamilyReport, VectorReport,
    };
    use serde_json::json;

    #[test]
    fn money_010_plus_020_is_exact() {
        let a = Amount::parse(&json!("0.1")).expect("a");
        let b = Amount::parse(&json!("0.2")).expect("b");
        let sum = a.add(b).expect("sum");
        assert_eq!(sum.raw_string(), "0.3");
        assert_eq!(sum.display_string(2).expect("display"), "0.30");
    }

    #[test]
    fn money_half_up_away_from_zero() {
        let one = Amount::parse(&json!("1.005")).expect("a");
        assert_eq!(one.display_string(2).expect("d"), "1.01");
        let two = Amount::parse(&json!("2.675")).expect("b");
        assert_eq!(two.display_string(2).expect("d"), "2.68");
        let neg = Amount::parse(&json!("-1.005")).expect("c");
        assert_eq!(neg.display_string(2).expect("d"), "-1.01");
    }

    #[test]
    fn money_refuses_a_json_number_and_an_exponent() {
        assert!(Amount::parse(&json!(0.1)).is_err());
        assert!(Amount::parse(&json!("1e5")).is_err());
        assert!(Amount::parse(&json!("NaN")).is_err());
    }

    #[test]
    fn money_division_is_exact_or_refused() {
        let ten = Amount::parse(&json!("10.00")).expect("a");
        let four = Amount::parse(&json!("4")).expect("b");
        assert_eq!(
            ten.div(four).expect("exact").display_string(2).expect("d"),
            "2.50"
        );
        let three = Amount::parse(&json!("3")).expect("b");
        assert!(ten.div(three).is_none(), "1/3 has no finite decimal form");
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
    fn base32_round_trip_and_canonicality() {
        let bytes = [
            0x01, 0x9a, 0x6f, 0x0b, 0x7c, 0x31, 0x7d, 0x2e, 0x9b, 0x41, 0x3f, 0x2c, 0x8a, 0x5d,
            0x61, 0x04,
        ];
        assert_eq!(encode_base32(&bytes), "AGNG6C34GF6S5G2BH4WIUXLBAQ");
        assert_eq!(
            decode_base32("AGNG6C34GF6S5G2BH4WIUXLBAQ"),
            Ok(bytes.to_vec())
        );
        assert_eq!(
            decode_base32("AAAAAAAAABYABAAAAAAAAAAAAB"),
            Err("non_canonical_padding")
        );
        assert_eq!(
            decode_base32("agng6c34gf6s5g2bh4wiuxlbaq"),
            Err("bad_base32_char")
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
