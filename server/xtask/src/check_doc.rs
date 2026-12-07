//! `cargo xtask check-doc` — document consistency (SAD v3.2 §30.6, plan DOC-03).
//!
//! §30.6 fails on: an undefined identifier, an identifier defined twice, an issue or
//! gate absent from §0.6, a difference between §0.6 and §28, or a version-number
//! mismatch between the file name and the body.
//!
//! The SAD itself does not currently pass this check (SD-02): SP-01/02/07/08 and a
//! number of ADR ids are cited in §22/§26/§28 but absent from the §0.6 table. DEC-15
//! is therefore open, and `xtask check-doc` supports a recorded allowlist at
//! `xtask/doc-allowlist.txt`. While the allowlist is empty the gate reports every
//! inconsistency and refuses; the Phase 0 exit criterion EC-24 stays "not verified".

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::gate::{Gate, Verdict, Violation};

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckDoc;

impl Gate for CheckDoc {
    fn name(&self) -> &'static str {
        "check-doc"
    }

    fn exit_code(&self) -> u8 {
        45
    }

    fn run(&self, root: &Path) -> Verdict {
        let sad = root.join("docs/architecture/SAD_v3.2.md");
        let text = match std::fs::read_to_string(&sad) {
            Ok(text) => text,
            Err(err) => {
                return Verdict::with(
                    self.name(),
                    vec![Violation::new(
                        "DOC-READ",
                        format!("cannot read {}: {err}", sad.display()),
                    )],
                )
            }
        };

        let allow = Allowlist::load(&root.join("xtask/doc-allowlist.txt"));
        let mut violations = Vec::new();

        violations.extend(check_version_name(&text));
        let (defined, missing) = check_identifier_tables(&text);
        violations.extend(missing);
        violations.extend(check_duplicate_definitions(&defined));
        violations.extend(check_zero_six_vs_twenty_eight(&text));

        violations.retain(|v| !allow.permits(v));
        Verdict::with(self.name(), violations)
    }
}

fn check_version_name(text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    let has_version = text
        .lines()
        .any(|l| l.trim() == "Version 3.2, Draft for Approval");
    if !has_version {
        out.push(Violation::new(
            "DOC-VERSION",
            "SAD body does not declare 'Version 3.2, Draft for Approval'",
        ));
    }
    out
}

/// Collect identifiers from the §0.6 table and from the citation sections.
fn check_identifier_tables(text: &str) -> (Vec<String>, Vec<Violation>) {
    let mut out = Vec::new();
    let mut defined: Vec<String> = Vec::new();

    // §0.6 is the "Open issues / gates" table. Its rows carry ids in the first column.
    // The section ends at the next numbered subsection or the next top-level section.
    let zero_six = extract_section(text, "0.6", &["0.7", "Section "]);
    for id in identifier_tokens(zero_six) {
        defined.push(id);
    }

    // §22.4 spikes, §26 ADRs, §28 open issues/gates must be defined in §0.6.
    let zero_six_set: BTreeSet<&str> = defined.iter().map(String::as_str).collect();
    let citation_sections = [
        ("22.4", extract_section(text, "22.4", &["Section 23"])),
        ("26", extract_section(text, "Section 26", &["Section 27"])),
        ("28", extract_section(text, "Section 28", &["Section 29"])),
    ];

    let mut cited: BTreeMap<String, &str> = BTreeMap::new();
    for (name, body) in &citation_sections {
        for id in identifier_tokens(body) {
            cited.entry(id).or_insert(name);
        }
    }
    for (id, where_cited) in &cited {
        if !zero_six_set.contains(id.as_str()) {
            out.push(Violation::new(
                "DOC-UNDEFINED-ID",
                format!("{id} cited in §{where_cited} but absent from the §0.6 table"),
            ));
        }
    }

    (defined, out)
}

fn check_duplicate_definitions(defined: &[String]) -> Vec<Violation> {
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    for id in defined {
        *seen.entry(id.as_str()).or_default() += 1;
    }
    seen.into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(id, count)| {
            Violation::new(
                "DOC-DUPLICATE-ID",
                format!("{id} is defined {count} times in §0.6"),
            )
        })
        .collect()
}

fn check_zero_six_vs_twenty_eight(text: &str) -> Vec<Violation> {
    let zero_six = extract_section(text, "0.6", &["0.7", "Section 1"]);
    let twenty_eight = extract_section(text, "Section 28", &["Section 29"]);
    let a = identifier_set(zero_six);
    let b = identifier_set(twenty_eight);
    let mut out = Vec::new();
    for id in a.difference(&b) {
        out.push(Violation::new(
            "DOC-0.6-VS-28",
            format!("{id} appears in §0.6 but not in §28"),
        ));
    }
    for id in b.difference(&a) {
        out.push(Violation::new(
            "DOC-0.6-VS-28",
            format!("{id} appears in §28 but not in §0.6"),
        ));
    }
    out
}

fn identifier_set(section: &str) -> BTreeSet<String> {
    identifier_tokens(section).into_iter().collect()
}

/// Extract identifiable tokens: `SAD-OI-nn`, `SP-nn`, `ADR-nn`, `CR-nn`.
fn identifier_tokens(section: &str) -> Vec<String> {
    let mut out = Vec::new();
    for token in section.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
        let t = token.trim_matches('_');
        let is_id = (t.starts_with("SAD-OI-")
            || t.starts_with("SP-")
            || t.starts_with("ADR-")
            || t.starts_with("CR-"))
            && t.len() > 4
            && t.rsplit_once('-')
                .is_some_and(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if is_id {
            out.push(t.to_string());
        }
    }
    out
}

/// Slice from a heading marker up to (excluding) the first end marker found after it.
fn extract_section<'a>(text: &'a str, start: &str, ends: &[&str]) -> &'a str {
    let Some(start_pos) = text.find(start) else {
        return "";
    };
    let after = &text[start_pos..];
    let end_pos = ends
        .iter()
        .filter_map(|end| after.find(end))
        .min()
        .unwrap_or(after.len());
    &after[..end_pos]
}

/// The recorded allowlist for DEC-15.
#[derive(Debug, Default, Clone)]
pub struct Allowlist {
    rules: Vec<(&'static str, String)>,
}

impl Allowlist {
    fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut rules = Vec::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((rule, needle)) = line.split_once(':') {
                let rule: &'static str = Box::leak(rule.trim().to_string().into_boxed_str());
                rules.push((rule, needle.trim().to_string()));
            }
        }
        Self { rules }
    }

    fn permits(&self, violation: &Violation) -> bool {
        self.rules
            .iter()
            .any(|(rule, needle)| *rule == violation.rule && violation.message.contains(needle))
    }
}

#[cfg(test)]
mod tests {
    use super::{check_duplicate_definitions, identifier_tokens};

    #[test]
    fn extracts_ids() {
        let ids = identifier_tokens("| SAD-OI-13 | BRD | and SP-01, ADR-05, CR-02 |");
        assert!(ids.contains(&"SAD-OI-13".to_string()));
        assert!(ids.contains(&"SP-01".to_string()));
        assert!(ids.contains(&"ADR-05".to_string()));
    }

    #[test]
    fn flags_duplicates() {
        let defined = vec!["SP-01".to_string(), "SP-01".to_string()];
        let out = check_duplicate_definitions(&defined);
        assert_eq!(out[0].rule, "DOC-DUPLICATE-ID");
    }
}
