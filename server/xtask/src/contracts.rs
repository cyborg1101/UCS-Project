//! Contract validation and generation (`cargo xtask check-contracts`, `gen`).
//!
//! CON-02 (contracts tree), CON-04 (generation and snapshot comparison) of the
//! Migration Remediation Plan, SAD v3.2 §11.6.
//!
//! Two jobs live here:
//!
//! * `validate` — every example under `contracts/` is checked against the schema
//!   that owns it, and every cross-file rule the sources state is asserted
//!   (envelope field set, producer/event_type agreement, error-code format and
//!   uniqueness, one home per contract). This is EC-18's evidence.
//! * `generate` — the OpenAPI snapshots and the Rust artefacts are produced from
//!   the contracts, then compared with what is on disk. A hand edit of a
//!   snapshot, or a schema change that was not regenerated, is a violation. This
//!   is EC-20's snapshot half.
//!
//! Neither function panics on bad input: a missing or unreadable file is a
//! violation with its own rule id.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::gate::Violation;
use crate::json_schema;

/// The eight envelope fields, in the order SAD v3.2 §17.3 lists them.
pub const ENVELOPE_FIELDS: [&str; 8] = [
    "event_id",
    "event_type",
    "schema_version",
    "tenant_id",
    "occurred_at",
    "correlation_id",
    "producer",
    "payload",
];

/// The two optional envelope fields added by `CF-PF-11` (resolved 2026-12-18):
/// nullable `aggregate_id` and `aggregate_seq` in the new envelope schema
/// version. They stay optional so old eight-field envelopes remain valid
/// (`MSG-T06`).
pub const ENVELOPE_OPTIONAL_FIELDS: [&str; 2] = ["aggregate_id", "aggregate_seq"];

/// The sixteen module schema names of SAD v3.2 §6.1 (the envelope's `producer`
/// enum and the error-code prefix table are both derived from this list).
pub const MODULE_SCHEMAS: [&str; 16] = [
    "identity",
    "tenancy",
    "academic",
    "cohort",
    "facilities",
    "attendance",
    "qbank",
    "exam",
    "aigrading",
    "integrity",
    "payment",
    "conversation",
    "files",
    "notification",
    "reporting",
    "kernel",
];

/// Vector families CON-03 requires, and whether they are implemented. The six
/// `true` entries are implemented and run by `cargo xtask vectors`; the settled
/// `public-id` wire format (`DEC-08` hmac8, owner decision 2026-12-23) and the
/// independent Python reference (`DEC-PF-01`/ADR-39) for `cbor-deterministic`
/// and `cose-sign1` are reflected in each family's `cases.json`. The three
/// remaining `false` entries are declared, never invented: `ble-rotating-token`
/// and `kek-off` are blocked by `SP-04` device provisioning, and `close-code`
/// has no payload structure in SAD (declare-not-invent).
pub const VECTOR_FAMILIES: [(&str, bool); 9] = [
    ("money", true),
    ("time", true),
    ("bigint", true),
    ("public-id", true),
    ("cbor-deterministic", true),
    ("cose-sign1", true),
    ("ble-rotating-token", false),
    ("kek-off", false),
    ("close-code", false),
];

fn read_json(rule: &'static str, path: &Path) -> Result<Value, Violation> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| Violation::new(rule, format!("cannot read {}: {err}", path.display())))?;
    serde_json::from_str(&text)
        .map_err(|err| Violation::new(rule, format!("{} is not JSON: {err}", path.display())))
}

/// Every `*.schema.json` under `dir`, recursively, sorted.
fn schema_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".schema.json"))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Every example paired with the schema that owns it, by naming convention:
/// `x.schema.json` owns `x.example.json`, and `x.v{n}.schema.json` owns
/// `x.v{n}.example.json`.
fn example_for(schema_path: &Path) -> PathBuf {
    let name = schema_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string();
    let example_name = name.replace(".schema.json", ".example.json");
    schema_path.with_file_name(example_name)
}

/// Validate the whole `contracts/` tree.
pub fn validate(root: &Path) -> Vec<Violation> {
    let contracts = root.join("contracts");
    let mut violations = Vec::new();

    for required in [
        "README.md",
        "events/envelope.schema.json",
        "errors/error-codes.json",
        "realtime/ws-messages.schema.json",
        "sync/sync-item.cddl",
        "sync/receipt.cddl",
    ] {
        if !contracts.join(required).exists() {
            violations.push(Violation::new(
                "CONTRACT-MISSING",
                format!("contracts/{required} is required by SAD §10.2"),
            ));
        }
    }

    violations.extend(validate_envelope(&contracts));
    violations.extend(validate_events(&contracts));
    violations.extend(validate_realtime(&contracts));
    violations.extend(validate_errors(&contracts));
    violations.extend(validate_vectors_declared(&contracts));
    violations.extend(validate_single_home(&contracts));

    violations
}

/// §17.3 fixes the envelope's required field set; CF-PF-11 adds two nullable
/// optional aggregate-ordering fields in the new envelope schema version.
fn validate_envelope(contracts: &Path) -> Vec<Violation> {
    let path = contracts.join("events/envelope.schema.json");
    let mut violations = Vec::new();
    let doc = match read_json("CONTRACT-JSON", &path) {
        Ok(doc) => doc,
        Err(v) => return vec![v],
    };

    let declared: Vec<String> = doc
        .get("properties")
        .and_then(Value::as_object)
        .map(|props| props.keys().cloned().collect())
        .unwrap_or_default();
    let mut expected: Vec<String> = ENVELOPE_FIELDS
        .iter()
        .chain(ENVELOPE_OPTIONAL_FIELDS.iter())
        .map(|s| (*s).to_string())
        .collect();
    let mut actual = declared.clone();
    expected.sort();
    actual.sort();
    if expected != actual {
        violations.push(Violation::new(
            "CONTRACT-ENVELOPE-FIELDS",
            format!(
                "envelope fields are {actual:?}; SAD §17.3 plus CF-PF-11 fix exactly {expected:?}"
            ),
        ));
    }

    let required: Vec<String> = doc
        .get("required")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let mut required_sorted = required.clone();
    required_sorted.sort();
    let mut expected_required: Vec<String> =
        ENVELOPE_FIELDS.iter().map(|s| (*s).to_string()).collect();
    expected_required.sort();
    if required_sorted != expected_required {
        violations.push(Violation::new(
            "CONTRACT-ENVELOPE-REQUIRED",
            format!("the eight §17.3 envelope fields are mandatory; required is {required:?}"),
        ));
    }

    // CF-PF-11: the aggregate-ordering fields are optional and nullable.
    for field in ENVELOPE_OPTIONAL_FIELDS {
        let prop = doc.get("properties").and_then(|p| p.get(field));
        let nullable = prop
            .and_then(|p| p.get("type"))
            .and_then(Value::as_array)
            .is_some_and(|types| types.iter().any(|t| t.as_str() == Some("null")));
        if !nullable {
            violations.push(Violation::new(
                "CONTRACT-ENVELOPE-NULLABLE",
                format!("CF-PF-11 requires envelope field `{field}` to be nullable"),
            ));
        }
        if required_sorted.iter().any(|r| r == field) {
            violations.push(Violation::new(
                "CONTRACT-ENVELOPE-OPTIONAL",
                format!("CF-PF-11 requires envelope field `{field}` to stay optional"),
            ));
        }
    }

    let producer_values: Vec<String> = doc
        .get("properties")
        .and_then(|p| p.get("producer"))
        .and_then(|p| p.get("enum"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let modules: Vec<String> = MODULE_SCHEMAS.iter().map(|s| (*s).to_string()).collect();
    if producer_values != modules {
        violations.push(Violation::new(
            "CONTRACT-ENVELOPE-PRODUCER",
            format!("producer enum must be the sixteen §6.1 schemas, found {producer_values:?}"),
        ));
    }

    violations
}

/// Every event schema has an example, the example validates against both the
/// payload schema and the envelope, and `producer` agrees with the `event_type`
/// prefix.
fn validate_events(contracts: &Path) -> Vec<Violation> {
    let events = contracts.join("events");
    let mut violations = Vec::new();

    let envelope_path = events.join("envelope.schema.json");
    let envelope = match read_json("CONTRACT-JSON", &envelope_path) {
        Ok(doc) => doc,
        Err(v) => return vec![v],
    };

    let schemas = schema_files(&events);
    if schemas.is_empty() {
        violations.push(Violation::new(
            "CONTRACT-NO-EVENTS",
            "contracts/events holds no event schema; §17.4 requires the catalogue to live here",
        ));
        return violations;
    }

    for schema_path in schemas {
        if schema_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n == "envelope.schema.json")
        {
            continue;
        }
        let schema = match read_json("CONTRACT-JSON", &schema_path) {
            Ok(doc) => doc,
            Err(v) => {
                violations.push(v);
                continue;
            }
        };

        let event_type = schema
            .get("x-event-type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if event_type.is_empty() {
            violations.push(Violation::new(
                "CONTRACT-EVENT-TYPE",
                format!("{} has no x-event-type", schema_path.display()),
            ));
            continue;
        }
        let (module, _) = event_type.split_once('.').unwrap_or((&event_type, ""));
        if !MODULE_SCHEMAS.contains(&module) {
            violations.push(Violation::new(
                "CONTRACT-EVENT-MODULE",
                format!("{event_type}: `{module}` is not one of the sixteen §6.1 schemas"),
            ));
        }
        if schema_path
            .parent()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
            .is_some_and(|dir| dir != module)
        {
            violations.push(Violation::new(
                "CONTRACT-EVENT-DIR",
                format!(
                    "{} lives under the wrong module directory for {event_type}",
                    schema_path.display()
                ),
            ));
        }

        let example_path = example_for(&schema_path);
        if !example_path.exists() {
            violations.push(Violation::new(
                "CONTRACT-NO-EXAMPLE",
                format!(
                    "{} has no sibling {}; EC-18 is proven by validating examples",
                    schema_path.display(),
                    example_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("example")
                ),
            ));
            continue;
        }
        let example = match read_json("CONTRACT-JSON", &example_path) {
            Ok(doc) => doc,
            Err(v) => {
                violations.push(v);
                continue;
            }
        };

        if let Err(message) = json_schema::validate(&envelope, &example, &envelope, "$") {
            violations.push(Violation::new(
                "CONTRACT-ENVELOPE-INVALID",
                format!("{}: {message}", example_path.display()),
            ));
            continue;
        }
        let payload = example.get("payload").cloned().unwrap_or(Value::Null);
        if let Err(message) = json_schema::validate(&schema, &payload, &schema, "$.payload") {
            violations.push(Violation::new(
                "CONTRACT-PAYLOAD-INVALID",
                format!("{}: {message}", example_path.display()),
            ));
        }
        if example.get("event_type").and_then(Value::as_str) != Some(event_type.as_str()) {
            violations.push(Violation::new(
                "CONTRACT-EVENT-TYPE",
                format!(
                    "{}: event_type does not match the schema's x-event-type {event_type}",
                    example_path.display()
                ),
            ));
        }
        if example.get("producer").and_then(Value::as_str) != Some(module) {
            violations.push(Violation::new(
                "CONTRACT-PRODUCER",
                format!(
                    "{}: producer must be `{module}` (the event_type prefix)",
                    example_path.display()
                ),
            ));
        }
        let declared_version = schema.get("x-schema-version").and_then(Value::as_u64);
        if declared_version != example.get("schema_version").and_then(Value::as_u64) {
            violations.push(Violation::new(
                "CONTRACT-SCHEMA-VERSION",
                format!(
                    "{}: schema_version must equal the schema's x-schema-version",
                    example_path.display()
                ),
            ));
        }
    }

    violations
}

/// The realtime contract: the root schema validates the server frame, and each
/// `$defs` entry is validated by its own example.
fn validate_realtime(contracts: &Path) -> Vec<Violation> {
    let dir = contracts.join("realtime");
    let schema_path = dir.join("ws-messages.schema.json");
    let mut violations = Vec::new();
    let doc = match read_json("CONTRACT-JSON", &schema_path) {
        Ok(doc) => doc,
        Err(v) => return vec![v],
    };

    let pairs = [
        (None, "server-event.example.json"),
        (Some("#/$defs/clientFrame"), "client-subscribe.example.json"),
        (Some("#/$defs/ticket"), "ticket.example.json"),
        (Some("#/$defs/closeCodes"), "close-codes.example.json"),
    ];
    for (pointer, example_name) in pairs {
        let example_path = dir.join(example_name);
        if !example_path.exists() {
            violations.push(Violation::new(
                "CONTRACT-NO-EXAMPLE",
                format!("{} is missing", example_path.display()),
            ));
            continue;
        }
        let example = match read_json("CONTRACT-JSON", &example_path) {
            Ok(doc) => doc,
            Err(v) => {
                violations.push(v);
                continue;
            }
        };
        let outcome = match pointer {
            None => json_schema::validate(&doc, &example, &doc, "$"),
            Some(p) => json_schema::validate_at(&doc, p, &example),
        };
        if let Err(message) = outcome {
            violations.push(Violation::new(
                "CONTRACT-REALTIME-INVALID",
                format!("{}: {message}", example_path.display()),
            ));
        }
    }

    // §15.3 names exactly two application close codes and gives 4001 a 15-minute
    // lifetime; both must be present, and no invented code may appear.
    let close_codes = doc
        .get("$defs")
        .and_then(|d| d.get("closeCodes"))
        .and_then(|c| c.get("properties"))
        .and_then(Value::as_object)
        .map(|props| props.keys().cloned().collect::<BTreeSet<_>>())
        .unwrap_or_default();
    let expected: BTreeSet<String> = ["4001", "4003"].iter().map(|s| (*s).to_string()).collect();
    if close_codes != expected {
        violations.push(Violation::new(
            "CONTRACT-CLOSE-CODES",
            format!(
                "close codes are {close_codes:?}; §15.3 names exactly {expected:?} and \
                 a third code would need a source"
            ),
        ));
    }

    violations
}

/// The error registry: format, uniqueness, module prefixes, and the message rule
/// for every code that claims a meaning.
fn validate_errors(contracts: &Path) -> Vec<Violation> {
    let path = contracts.join("errors/error-codes.json");
    let doc = match read_json("CONTRACT-JSON", &path) {
        Ok(doc) => doc,
        Err(v) => return vec![v],
    };
    let mut violations = Vec::new();

    let modules: BTreeMap<String, String> = doc
        .get("format")
        .and_then(|f| f.get("modules"))
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default();
    let schema_modules: BTreeSet<String> =
        MODULE_SCHEMAS.iter().map(|s| (*s).to_string()).collect();
    let declared_modules: BTreeSet<String> = modules.values().cloned().collect();
    if schema_modules != declared_modules {
        violations.push(Violation::new(
            "CONTRACT-ERROR-MODULES",
            format!(
                "error-code modules {declared_modules:?} must be the sixteen §6.1 \
                 schemas {schema_modules:?}"
            ),
        ));
    }

    let mut seen: BTreeSet<String> = BTreeSet::new();
    let Some(codes) = doc.get("codes").and_then(Value::as_array) else {
        violations.push(Violation::new(
            "CONTRACT-ERROR-CODES",
            "error-codes.json has no `codes` array",
        ));
        return violations;
    };
    for entry in codes {
        let code = entry
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if let Err(why) = json_schema::check_format("error-code", code) {
            violations.push(Violation::new("CONTRACT-ERROR-FORMAT", why));
            continue;
        }
        if !seen.insert(code.to_string()) {
            violations.push(Violation::new(
                "CONTRACT-ERROR-DUPLICATE",
                format!("{code} is defined twice"),
            ));
        }
        let prefix = code.rsplit_once('-').map_or("", |(p, _)| p);
        if !modules.contains_key(prefix) {
            violations.push(Violation::new(
                "CONTRACT-ERROR-PREFIX",
                format!("{code}: `{prefix}` is not a declared module prefix"),
            ));
        }
        let binding = entry.get("binding").and_then(Value::as_str).unwrap_or("");
        if binding == "assigned" {
            let has_status = entry
                .get("http_status")
                .and_then(Value::as_u64)
                .is_some_and(|s| (100..=599).contains(&s));
            let has_arabic = entry
                .get("title_ar")
                .and_then(Value::as_str)
                .is_some_and(|t| !t.trim().is_empty());
            if !has_status || !has_arabic {
                violations.push(Violation::new(
                    "CONTRACT-ERROR-INCOMPLETE",
                    format!(
                        "{code} is marked assigned but lacks http_status or title_ar \
                         (SAD §11.1, NFR-USE-005)"
                    ),
                ));
            }
        }
    }

    for retired in doc
        .get("retired_codes")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(Value::as_str))
        .into_iter()
        .flatten()
    {
        if seen.contains(retired) {
            violations.push(Violation::new(
                "CONTRACT-ERROR-REUSED",
                format!("{retired} is both retired and active; §11.6 forbids reuse"),
            ));
        }
    }

    violations
}

/// CON-03's declaration rule: every required vector family exists, and a family
/// whose dependencies are unresolved says so in its manifest instead of carrying
/// invented values.
fn validate_vectors_declared(contracts: &Path) -> Vec<Violation> {
    let root = contracts.join("test-vectors");
    let mut violations = Vec::new();
    if !root.is_dir() {
        violations.push(Violation::new(
            "CONTRACT-NO-VECTORS",
            "contracts/test-vectors is required by §10.2 and CON-03",
        ));
        return violations;
    }
    if !root.join("README.md").exists() {
        violations.push(Violation::new(
            "CONTRACT-VECTOR-README",
            "contracts/test-vectors/README.md must describe the format and how to run it",
        ));
    }

    for (family, implemented) in VECTOR_FAMILIES {
        let dir = root.join(family);
        let manifest = dir.join("cases.json");
        if !manifest.exists() {
            violations.push(Violation::new(
                "CONTRACT-VECTOR-MISSING",
                format!("contracts/test-vectors/{family}/cases.json is missing"),
            ));
            continue;
        }
        let doc = match read_json("CONTRACT-JSON", &manifest) {
            Ok(doc) => doc,
            Err(v) => {
                violations.push(v);
                continue;
            }
        };
        let declared = doc
            .get("implemented")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if declared != implemented {
            violations.push(Violation::new(
                "CONTRACT-VECTOR-DECLARED",
                format!(
                    "{family}/cases.json says implemented={declared}, but CON-03 \
                     requires implemented={implemented}"
                ),
            ));
        }
        let cases = doc
            .get("cases")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        if !implemented && cases > 0 {
            violations.push(Violation::new(
                "CONTRACT-VECTOR-INVENTED",
                format!(
                    "{family}/cases.json declares implemented=false yet carries {cases} \
                     case(s); CON-03 forbids inventing values for a family whose \
                     remaining blockers (SP-04 device provisioning; close-code has no \
                     payload structure in SAD) are unresolved"
                ),
            ));
        }
        if implemented && cases == 0 {
            violations.push(Violation::new(
                "CONTRACT-VECTOR-EMPTY",
                format!("{family}/cases.json is implemented but has no case"),
            ));
        }
        if !implemented {
            let reason = doc.get("blocked_by").and_then(Value::as_str).unwrap_or("");
            if reason.trim().is_empty() {
                violations.push(Violation::new(
                    "CONTRACT-VECTOR-BLOCKER",
                    format!(
                        "{family}/cases.json must record blocked_by so the gap is \
                         attributable, not silent"
                    ),
                ));
            }
        }
    }

    violations
}

/// "No contract in two places" (M5 DoD), and the destination CON-02 fixes for
/// each of the three existing events.
///
/// CON-02 states the rule verbatim: the three current events are *migrated or
/// replaced* according to what remains of `sample`, and it settles that question
/// in the same sentence — "`sample` is not a SAD module and stays in legacy".
/// So `kernel.job_due` moves to `contracts/events/kernel/` and must match its
/// legacy oracle structurally, while `sample.item_created` and
/// `sample.item_renamed` are **not** carried into `contracts/`: their home stays
/// `legacy/`, and copying them here would create the second home the DoD forbids.
/// DEC-10 (the fate of `sample`'s extra roles) is a separate question and stays
/// PENDING-CONFIRM; this function does not decide it.
fn validate_single_home(contracts: &Path) -> Vec<Violation> {
    let mut violations = Vec::new();
    let legacy = contracts
        .parent()
        .map(|root| root.join("legacy/ts-kernel/db/schemas-contract"));

    let Some(legacy) = legacy else {
        return violations;
    };
    if !legacy.is_dir() {
        return violations;
    }

    // (event_type, expected contract path if it is carried, carries_into_contracts)
    let events: [(&str, &str, bool); 3] = [
        ("kernel.job_due", "kernel/job_due.v1.schema.json", true),
        (
            "sample.item_created",
            "sample/item_created.v1.schema.json",
            false,
        ),
        (
            "sample.item_renamed",
            "sample/item_renamed.v1.schema.json",
            false,
        ),
    ];

    for (event_type, relative, carried) in events {
        let contract_path = contracts.join("events").join(relative);
        let legacy_name = format!("{event_type}.v1.json");
        let legacy_path = legacy.join(&legacy_name);

        if !carried {
            // Stays in legacy. The oracle must still exist — it is the record of
            // the contract, and losing it would lose the only definition.
            if !legacy_path.exists() {
                violations.push(Violation::new(
                    "CONTRACT-EVENT-LOST",
                    format!(
                        "{event_type} stays in legacy by CON-02 but legacy/{legacy_name} \
                         is missing"
                    ),
                ));
            }
            if contract_path.exists() {
                violations.push(Violation::new(
                    "CONTRACT-DOUBLE-HOME",
                    format!(
                        "{event_type} is not a SAD module and stays in legacy (CON-02), \
                         yet {} exists; one contract, one home",
                        contract_path.display()
                    ),
                ));
            }
            continue;
        }

        match (contract_path.exists(), legacy_path.exists()) {
            (true, true) => {
                let contract = match read_json("CONTRACT-JSON", &contract_path) {
                    Ok(doc) => doc,
                    Err(v) => {
                        violations.push(v);
                        continue;
                    }
                };
                let oracle = match read_json("CONTRACT-JSON", &legacy_path) {
                    Ok(doc) => doc,
                    Err(v) => {
                        violations.push(v);
                        continue;
                    }
                };
                if let Some(diff) = first_divergence(&contract, &oracle) {
                    violations.push(Violation::new(
                        "CONTRACT-ORACLE-DRIFT",
                        format!(
                            "{event_type}: {relative} diverges from legacy/{legacy_name} at \
                             {diff}; a faithful move must not change the contract"
                        ),
                    ));
                }
            }
            (false, true) => violations.push(Violation::new(
                "CONTRACT-NOT-MIGRATED",
                format!(
                    "{event_type} is a SAD module event and must move to \
                     contracts/events/{relative} (it still exists only in \
                     legacy/{legacy_name})"
                ),
            )),
            (false, false) => violations.push(Violation::new(
                "CONTRACT-EVENT-LOST",
                format!("{event_type} is in neither contracts/events nor legacy/"),
            )),
            (true, false) => violations.push(Violation::new(
                "CONTRACT-ORACLE-MISSING",
                format!(
                    "{relative} has no legacy oracle to compare against ({legacy_name}); \
                     a move without the oracle cannot be proven faithful"
                ),
            )),
        }
    }

    violations
}

/// Return the first *structural* difference between two JSON documents, as a
/// readable path, or `None` when `a` is structurally equal to `b`.
///
/// Annotation keys are skipped on both sides (`x-*`, `title`, `description`,
/// `$id`, `$comment`, `$schema`). A migration may add provenance annotations such
/// as `x-owner-task` and `x-migrated-from`; that is documentation, not a change to
/// the contract. Every key that constrains an instance (`type`, `required`,
/// `properties`, `enum`, bounds, `additionalProperties`, `minLength`, …) is still
/// compared, so a rename, a tightening, or a dropped field fails.
fn first_divergence(a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Object(left), Value::Object(right)) => {
            let structural = |keys: Vec<&String>| -> BTreeSet<String> {
                keys.into_iter()
                    .filter(|key| !is_annotation(key))
                    .cloned()
                    .collect()
            };
            let left_keys = structural(left.keys().collect());
            let right_keys = structural(right.keys().collect());
            if let Some(missing) = right_keys.difference(&left_keys).next() {
                return Some(format!(
                    "a structural key present only in the oracle: `{missing}`"
                ));
            }
            if let Some(extra) = left_keys.difference(&right_keys).next() {
                return Some(format!(
                    "a structural key absent from the oracle: `{extra}`"
                ));
            }
            for key in &left_keys {
                if let Some(diff) = first_divergence(&left[key], &right[key]) {
                    return Some(format!("`{key}`: {diff}"));
                }
            }
            None
        }
        (Value::Array(left), Value::Array(right)) => {
            if left.len() != right.len() {
                return Some(format!("array length {} vs {}", left.len(), right.len()));
            }
            for (index, (l, r)) in left.iter().zip(right.iter()).enumerate() {
                if let Some(diff) = first_divergence(l, r) {
                    return Some(format!("[{index}]: {diff}"));
                }
            }
            None
        }
        _ => (a != b).then(|| format!("{} vs {}", a, b)),
    }
}

/// Keys that document a schema without constraining any instance.
fn is_annotation(key: &str) -> bool {
    key.starts_with("x-")
        || matches!(
            key,
            "title" | "description" | "$id" | "$comment" | "$schema"
        )
}

// ---------------------------------------------------------------------------
// Generation (CON-04)
// ---------------------------------------------------------------------------

/// One generated file: repository-relative path and its exact expected content.
#[derive(Debug, Clone)]
pub struct GeneratedFile {
    pub path: String,
    pub content: String,
}

/// Produce every generated artefact from the contracts, in memory.
///
/// Deterministic: the output depends only on the contract files, and every
/// collection is ordered, so the same input always yields the same bytes.
pub fn generate(root: &Path) -> Result<Vec<GeneratedFile>, Violation> {
    let contracts = root.join("contracts");
    // PRB-04: a registry that fails its own rules (duplicate code, retired code
    // reused, missing assigned status/title) must not generate constants.
    if let Some(violation) = validate_errors(&contracts).into_iter().next() {
        return Err(violation);
    }
    let events = contracts.join("events");
    let envelope = read_json("GEN-READ", &events.join("envelope.schema.json"))?;
    let errors = read_json("GEN-READ", &contracts.join("errors/error-codes.json"))?;

    let mut files = Vec::new();
    files.push(GeneratedFile {
        path: "contracts/generated/rust/envelope.rs".to_string(),
        content: render_envelope_rs(&envelope)?,
    });
    files.push(GeneratedFile {
        path: "contracts/generated/rust/error_codes.rs".to_string(),
        content: render_error_codes_rs(&errors),
    });

    // Event payload types, one module per event, from the payload schemas.
    let mut payload_modules = Vec::new();
    for schema_path in schema_files(&events) {
        if schema_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n == "envelope.schema.json")
        {
            continue;
        }
        let schema = read_json("GEN-READ", &schema_path)?;
        let Some(event_type) = schema.get("x-event-type").and_then(Value::as_str) else {
            continue;
        };
        let Some(version) = schema.get("x-schema-version").and_then(Value::as_u64) else {
            continue;
        };
        let type_name = pascal(event_type);
        let relative = format!(
            "contracts/generated/rust/{}.rs",
            event_type.replace('.', "_")
        );
        files.push(GeneratedFile {
            path: relative,
            content: render_payload_rs(event_type, version, &type_name, &schema)?,
        });
        payload_modules.push((event_type.to_string(), type_name, version));
    }
    payload_modules.sort();
    files.push(GeneratedFile {
        path: "contracts/generated/rust/mod.rs".to_string(),
        content: render_mod_rs(&payload_modules),
    });

    // OpenAPI snapshots. Phase 0 has no business endpoint (NI-02), so `paths` is
    // empty for every surface and the snapshot's job is the component set: it
    // must be regenerated whenever a contract changes.
    for surface in ["api", "bff", "sync"] {
        files.push(GeneratedFile {
            path: format!("contracts/openapi/{surface}-v1.json"),
            content: render_openapi(surface, &events, &contracts, &envelope)?,
        });
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// Compare the generated artefacts with the tree. Returns a violation per file
/// that is missing, stale, or hand-edited.
pub fn compare(root: &Path, generated: &[GeneratedFile]) -> Vec<Violation> {
    let mut violations = Vec::new();
    for file in generated {
        let path = root.join(&file.path);
        match std::fs::read_to_string(&path) {
            Ok(on_disk) if on_disk == file.content => {}
            Ok(_) => violations.push(Violation::new(
                "GEN-SNAPSHOT-DRIFT",
                format!(
                    "{} differs from what the contracts generate; run `cargo xtask gen \
                     --write` and commit the result (a hand edit fails this gate)",
                    file.path
                ),
            )),
            Err(_) => violations.push(Violation::new(
                "GEN-SNAPSHOT-MISSING",
                format!(
                    "{} has not been generated; run `cargo xtask gen --write`",
                    file.path
                ),
            )),
        }
    }
    violations
}

/// Write the generated artefacts. Returns the paths written.
pub fn write(root: &Path, generated: &[GeneratedFile]) -> Result<Vec<String>, Violation> {
    let mut written = Vec::new();
    for file in generated {
        let path = root.join(&file.path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                Violation::new(
                    "GEN-WRITE",
                    format!("cannot create {}: {err}", parent.display()),
                )
            })?;
        }
        std::fs::write(&path, &file.content).map_err(|err| {
            Violation::new(
                "GEN-WRITE",
                format!("cannot write {}: {err}", path.display()),
            )
        })?;
        written.push(file.path.clone());
    }
    Ok(written)
}

fn pascal(event_type: &str) -> String {
    event_type
        .split(['.', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn header(source: &str) -> String {
    format!(
        "//! @generated by `cargo xtask gen` from {source}.\n\
         //!\n\
         //! Do not edit: `cargo xtask gen` compares this file byte-for-byte and fails\n\
         //! the check when it differs. Change the contract, then regenerate.\n\
         //! M5 / CON-04, SAD v3.2 §11.6.\n\
         #![allow(dead_code)]\n\n"
    )
}

fn render_envelope_rs(envelope: &Value) -> Result<String, Violation> {
    let mut out = header("contracts/events/envelope.schema.json");
    out.push_str("use serde::{Deserialize, Serialize};\nuse uuid::Uuid;\n\n");
    out.push_str("/// UTC timestamp type used by the generated envelope (SAD v3.2 §12.4).\n");
    out.push_str("pub type Timestamp = chrono::DateTime<chrono::Utc>;\n\n");
    out.push_str(
        "/// The event envelope (SAD v3.2 §17.3 plus the CF-PF-11 aggregate-ordering fields).\n",
    );
    out.push_str(
        "/// The eight §17.3 fields are mandatory; aggregate_id/aggregate_seq are optional and nullable.\n",
    );
    out.push_str("#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n");
    out.push_str("pub struct Envelope {\n");
    for field in ENVELOPE_FIELDS {
        let Some(prop) = envelope.get("properties").and_then(|p| p.get(field)) else {
            return Err(Violation::new(
                "GEN-ENVELOPE",
                format!("envelope schema has no `{field}` property"),
            ));
        };
        let ty = rust_type_for(prop, true);
        out.push_str(&format!(
            "    /// {}\n    pub {field}: {ty},\n",
            doc_line(
                prop.get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            )
        ));
    }
    for field in ENVELOPE_OPTIONAL_FIELDS {
        let Some(prop) = envelope.get("properties").and_then(|p| p.get(field)) else {
            return Err(Violation::new(
                "GEN-ENVELOPE",
                format!("envelope schema has no `{field}` property"),
            ));
        };
        let ty = rust_type_for(prop, false);
        out.push_str(&format!(
            "    /// {}\n    pub {field}: {ty},\n",
            doc_line(
                prop.get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            )
        ));
    }
    out.push_str("}\n\n");
    out.push_str("/// The producer enum: the sixteen module schemas of SAD v3.2 §6.1.\n");
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]\n");
    out.push_str("#[serde(rename_all = \"snake_case\")]\n");
    out.push_str("pub enum Producer {\n");
    for module in MODULE_SCHEMAS {
        out.push_str(&format!("    {},\n", pascal_single(module)));
    }
    out.push_str("}\n\n");
    out.push_str("/// The envelope field names, in the order §17.3 lists them.\n");
    out.push_str("pub const ENVELOPE_FIELDS: [&str; 8] = [\n");
    for field in ENVELOPE_FIELDS {
        out.push_str(&format!("    \"{field}\",\n"));
    }
    out.push_str("];\n\n");
    out.push_str("/// The optional aggregate-ordering envelope fields of CF-PF-11.\n");
    out.push_str("pub const ENVELOPE_OPTIONAL_FIELDS: [&str; 2] = [\n");
    for field in ENVELOPE_OPTIONAL_FIELDS {
        out.push_str(&format!("    \"{field}\",\n"));
    }
    out.push_str("];\n");
    Ok(out)
}

fn pascal_single(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn doc_line(text: &str) -> String {
    if text.is_empty() {
        "(no description in the contract)".to_string()
    } else {
        text.replace('\n', " ")
    }
}

fn rust_type_for(property: &Value, required: bool) -> String {
    let kind = match property.get("type") {
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .find(|t| *t != "null"),
        _ => None,
    };
    let base = match kind {
        Some("string") => match property.get("format").and_then(Value::as_str) {
            Some("uuid") => "Uuid".to_string(),
            Some("date-time") | Some("date-time-utc") => "Timestamp".to_string(),
            Some("ulid") => "Ulid".to_string(),
            _ => "String".to_string(),
        },
        Some("integer") => "i64".to_string(),
        Some("number") => "Decimal".to_string(),
        Some("boolean") => "bool".to_string(),
        Some("object") => "serde_json::Value".to_string(),
        Some("array") => "Vec<serde_json::Value>".to_string(),
        _ => "serde_json::Value".to_string(),
    };
    if required {
        base
    } else {
        format!("Option<{base}>")
    }
}

/// Render the generated `error_codes.rs` from the registry.
///
/// The registry's per-code `http_status` and `title_ar` travel with each
/// constant so `ums-problem` can build a `problem+json` body without reading
/// the JSON at runtime (plan PF-T03 §5.1, PRB-05).
fn render_error_codes_rs(errors: &Value) -> String {
    let mut out = header("contracts/errors/error-codes.json");
    out.push_str("/// One code from the registry. `code` is the {MODULE}-{nnn} string.\n");
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n");
    out.push_str(
        "pub struct ErrorCode {\n    pub code: &'static str,\n    pub module: &'static str,\n    pub http_status: Option<u16>,\n    pub title_ar: Option<&'static str>,\n}\n\n",
    );
    out.push_str("/// Every code currently defined. A removed code is never reused (SAD §11.6).\n");
    // PF-T03: the generated file is included by `ums-problem` as a module, so
    // `cargo fmt --all` would reformat it and break the byte-for-byte snapshot
    // compare in `xtask gen`. `rustfmt::skip` keeps the generator the only writer.
    out.push_str("#[rustfmt::skip]\n");
    out.push_str("pub const CODES: &[ErrorCode] = &[\n");
    if let Some(codes) = errors.get("codes").and_then(Value::as_array) {
        for entry in codes {
            let code = entry
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let module = entry
                .get("module")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let http_status = entry
                .get("http_status")
                .and_then(Value::as_u64)
                .filter(|status| (100..=599).contains(status))
                .map_or_else(|| "None".to_string(), |status| format!("Some({status})"));
            let title_ar = entry.get("title_ar").and_then(Value::as_str).map_or_else(
                || "None".to_string(),
                |title| format!("Some({})", rust_str(title)),
            );
            out.push_str(&format!(
                "    ErrorCode {{ code: {}, module: {}, http_status: {}, title_ar: {} }},\n",
                rust_str(code),
                rust_str(module),
                http_status,
                title_ar
            ));
        }
    }
    out.push_str("];\n\n");
    out.push_str(
        "/// The registry's own format pattern, so callers can validate an untrusted code.\n",
    );
    let pattern = errors
        .get("format")
        .and_then(|f| f.get("pattern"))
        .and_then(Value::as_str)
        .unwrap_or("^[A-Z][A-Z0-9]{2,15}-[0-9]{3}$");
    out.push_str(&format!("pub const CODE_PATTERN: &str = \"{pattern}\";\n"));
    out
}

/// A Rust string literal for `value`, escaping what a literal cannot carry raw.
fn rust_str(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn render_payload_rs(
    event_type: &str,
    version: u64,
    type_name: &str,
    schema: &Value,
) -> Result<String, Violation> {
    let source = format!("the {} v{version} payload schema", event_type);
    let mut out = header(&source);
    out.push_str("use serde::{Deserialize, Serialize};\n\n");
    out.push_str(&format!("/// The `{event_type}` event type name.\n"));
    out.push_str(&format!(
        "pub const EVENT_TYPE: &str = \"{event_type}\";\n\n"
    ));
    out.push_str("/// The payload schema version.\n");
    out.push_str(&format!("pub const SCHEMA_VERSION: i64 = {version};\n\n"));
    out.push_str(&format!(
        "/// Payload of `{event_type}` v{version} (SAD v3.2 §17.3).\n"
    ));
    out.push_str("#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n");
    out.push_str(&format!("pub struct {type_name} {{\n"));
    let properties = schema
        .get("properties")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            Violation::new(
                "GEN-PAYLOAD",
                format!("{event_type} payload schema has no properties"),
            )
        })?;
    let required: BTreeSet<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    for (name, property) in properties {
        let ty = rust_type_for(property, required.contains(name.as_str()));
        // A wire name that is not snake_case is not an error, but it must never
        // be renamed silently: the generator records the mapping with an
        // explicit `#[serde(rename)]`, so the wire name in the JSON contract and
        // the Rust identifier stay visibly linked in the checked-in output.
        let rust_name = snake(name);
        if name != &rust_name {
            out.push_str(&format!("    #[serde(rename = \"{name}\")]\n"));
        }
        out.push_str(&format!(
            "    /// {}\n    pub {rust_name}: {ty},\n",
            doc_line(
                property
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            ),
        ));
    }
    out.push_str("}\n");
    Ok(out)
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (index, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn render_mod_rs(payload_modules: &[(String, String, u64)]) -> String {
    let mut out = header("contracts/events/*/*.v{n}.schema.json");
    out.push_str("pub mod envelope;\npub mod error_codes;\n");
    for (event_type, _, _) in payload_modules {
        out.push_str(&format!("pub mod {};\n", event_type.replace('.', "_")));
    }
    out.push('\n');
    out.push_str("/// Every generated event payload module, by event type.\n");
    out.push_str("pub const EVENT_TYPES: &[&str] = &[\n");
    for (event_type, _, _) in payload_modules {
        out.push_str(&format!("    \"{event_type}\",\n"));
    }
    out.push_str("];\n");
    out
}

fn render_openapi(
    surface: &str,
    events: &Path,
    contracts: &Path,
    envelope: &Value,
) -> Result<String, Violation> {
    let mut schemas = serde_json::Map::new();
    schemas.insert("Envelope".to_string(), envelope.clone());

    for schema_path in schema_files(events) {
        if schema_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n == "envelope.schema.json")
        {
            continue;
        }
        let schema = read_json("GEN-READ", &schema_path)?;
        let Some(event_type) = schema.get("x-event-type").and_then(Value::as_str) else {
            continue;
        };
        let version = schema
            .get("x-schema-version")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        schemas.insert(format!("{}V{version}", pascal(event_type)), schema);
    }

    // `Problem` is derived from the error registry so a code that is added there
    // shows up in the snapshot without a second edit.
    let errors = read_json("GEN-READ", &contracts.join("errors/error-codes.json"))?;
    let codes: Vec<Value> = errors
        .get("codes")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.get("code").cloned())
                .collect()
        })
        .unwrap_or_default();
    if let Some(fields) = errors
        .get("problem_json")
        .and_then(|p| p.get("fields"))
        .and_then(Value::as_object)
    {
        let mut props = serde_json::Map::new();
        for key in fields.keys() {
            let prop = if key == "code" {
                json!({ "type": "string", "examples": codes })
            } else {
                json!({ "type": "string" })
            };
            props.insert(key.clone(), prop);
        }
        schemas.insert(
            "Problem".to_string(),
            json!({
                "type": "object",
                "description": "RFC 9457 application/problem+json (SAD v3.2 §11.1).",
                "required": fields.keys().cloned().collect::<Vec<_>>(),
                "properties": props
            }),
        );
    }

    let titles = [
        (
            "api",
            "UCS /api/v1",
            "SAD v3.2 §11.1: REST/JSON for the web client and the portal.",
        ),
        (
            "bff",
            "UCS /bff/v1",
            "SAD v3.2 §7.4.1: the mobile BFF, one hop per module.",
        ),
        (
            "sync",
            "UCS /sync/v1",
            "SAD v3.2 §16.1: the offline sync gateway; bodies are COSE over CBOR.",
        ),
    ];
    let (_, title, description) = titles
        .iter()
        .find(|(name, _, _)| *name == surface)
        .copied()
        .ok_or_else(|| Violation::new("GEN-SURFACE", format!("unknown surface {surface}")))?;

    let doc = json!({
        "openapi": "3.1.0",
        "info": {
            "title": title,
            "version": "0.0.0",
            "description": description
        },
        "x-generated-by": "cargo xtask gen (contracts/events, contracts/errors)",
        "x-phase0-note": "no business endpoint exists in Phase 0 (NI-02), so `paths` is \
                          empty by construction and not by omission; the snapshot's purpose \
                          at M5 is the component set and the comparison gate",
        "paths": {},
        "components": { "schemas": schemas }
    });

    let mut text = serde_json::to_string_pretty(&doc)
        .map_err(|err| Violation::new("GEN-OPENAPI", format!("cannot serialise: {err}")))?;
    text.push('\n');
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::{
        pascal, snake, ENVELOPE_FIELDS, ENVELOPE_OPTIONAL_FIELDS, MODULE_SCHEMAS, VECTOR_FAMILIES,
    };
    use serde_json::json;

    #[test]
    fn envelope_is_the_eight_sad_fields_in_order() {
        assert_eq!(
            ENVELOPE_FIELDS,
            [
                "event_id",
                "event_type",
                "schema_version",
                "tenant_id",
                "occurred_at",
                "correlation_id",
                "producer",
                "payload"
            ]
        );
    }

    // trace: PF-T12, MSG-T02, MSG-T06, CF-PF-11, SAD-17.3
    #[test]
    fn envelope_optional_aggregate_fields_are_the_cf_pf_11_pair() {
        assert_eq!(ENVELOPE_OPTIONAL_FIELDS, ["aggregate_id", "aggregate_seq"]);
    }

    #[test]
    fn sixteen_modules() {
        assert_eq!(MODULE_SCHEMAS.len(), 16);
    }

    #[test]
    fn six_implemented_vector_families_and_three_declared() {
        let implemented = VECTOR_FAMILIES.iter().filter(|(_, ok)| *ok).count();
        assert_eq!(implemented, 6);
        assert_eq!(VECTOR_FAMILIES.len() - implemented, 3);
    }

    #[test]
    fn naming_helpers() {
        assert_eq!(pascal("kernel.job_due"), "KernelJobDue");
        assert_eq!(snake("jobId"), "job_id");
        assert_eq!(snake("seq"), "seq");
    }

    #[test]
    fn divergence_reports_the_first_difference() {
        let left = json!({"a": 1, "b": {"c": 2}});
        let right = json!({"a": 1, "b": {"c": 3}});
        let diff = super::first_divergence(&left, &right);
        assert!(diff.is_some(), "different documents must diverge");
        assert!(
            diff.unwrap_or_default().contains('c'),
            "the path must name the differing key"
        );
        assert_eq!(super::first_divergence(&left, &left), None);
    }
}
