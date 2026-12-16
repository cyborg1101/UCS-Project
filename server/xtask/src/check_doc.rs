//! `cargo xtask check-doc` — document consistency (SAD v3.2 §30.6, plan DOC-03).
//!
//! §30.6 fails on: an undefined identifier, an identifier defined twice, an issue or
//! gate absent from §0.6, a difference between §0.6 and §28, or a version-number
//! mismatch between the file name and the body.
//!
//! The SAD itself does not currently pass this check (SD-02): SP-01/02/07/08 and a
//! number of ADR ids are cited in §22/§26/§28 but absent from the §0.6 table. DEC-15
//! was approved on 2026-12-09 for the plan's second option: a **recorded** allowlist
//! at `server/xtask/doc-allowlist.txt`. While the allowlist is empty the gate reports
//! every inconsistency and refuses; the Phase 0 exit criterion EC-24 stays "not
//! verified" until the SAD is consistent or the owner records the specific waivers.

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
        let sad = root.join("docs/what_to_build/SAD/SAD_v3.2.md");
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

        // Same lookup order as `check-sql`: the gate files live next to this
        // crate (`server/xtask/`), and `<root>/xtask/` is accepted so fixtures
        // can carry their own allowlist.
        let allow_path = [
            root.join("server/xtask/doc-allowlist.txt"),
            root.join("xtask/doc-allowlist.txt"),
        ]
        .into_iter()
        .find(|p| p.exists())
        .unwrap_or_else(|| root.join("server/xtask/doc-allowlist.txt"));
        let (allow, mut violations) = Allowlist::load(&allow_path);

        violations.extend(check_version_name(&text));
        let (defined, missing) = check_identifier_tables(&text);
        violations.extend(missing);
        violations.extend(check_duplicate_definitions(&defined));
        violations.extend(check_zero_six_vs_twenty_eight(&text));

        // Split into what still fails and what is a recorded exception. The
        // exceptions are returned, not dropped: `render` prints them as
        // `[WAIVED …]` so the report cannot be mistaken for "the SAD is clean".
        let mut used = vec![false; allow.len()];
        let mut waived = Vec::new();
        let mut failing = Vec::new();
        for violation in violations {
            match allow.matching(&violation) {
                Some(idx) => {
                    used[idx] = true;
                    let reason = allow.justification(idx).to_string();
                    waived.push(Violation::new(
                        violation.rule,
                        format!("{msg} [recorded: {reason}]", msg = violation.message),
                    ));
                }
                None => failing.push(violation),
            }
        }
        failing.extend(allow.stale(&used));

        Verdict::with_waived(self.name(), failing, waived)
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

/// Split a markdown table row into trimmed cells, or `None` if the line is not a
/// data row (not a pipe line, or the `|---|` separator).
fn table_cells(line: &str) -> Option<Vec<String>> {
    let trimmed = line.trim();
    if !trimmed.starts_with('|') || !trimmed.ends_with('|') || trimmed.len() < 2 {
        return None;
    }
    let cells: Vec<String> = trimmed[1..trimmed.len() - 1]
        .split('|')
        .map(|c| c.trim().to_string())
        .collect();
    if cells.is_empty() {
        return None;
    }
    let is_separator = cells
        .iter()
        .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'));
    if is_separator {
        return None;
    }
    Some(cells)
}

/// True for the leading row-number column of the real §0.6 table (`10`, `12a`, `14a`).
///
/// The fixtures and a hypothetical appendix-style table carry the identifier
/// itself in the first column, so the column is only dropped when it really is a
/// row number. Dropping the wrong column would hide `ADR-05` in row 10 and
/// report it as undefined — which is exactly the class of defect this gate had.
fn is_row_number(cell: &str) -> bool {
    let bytes = cell.as_bytes();
    if bytes.is_empty() || bytes.len() > 3 {
        return false;
    }
    let mut chars = cell.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_digit() {
        return false;
    }
    chars.all(|c| c.is_ascii_digit() || matches!(c, 'a'..='c'))
}

/// Every identifier cell of every data row in `section`.
///
/// Citations are taken from the rows of a register table, not from prose. A
/// number named in a paragraph that declares it unused, closed, cancelled or
/// consumed is a *statement about* the number, not a register entry — the same
/// distinction the legacy gate draws between a dependency edge and a citation.
fn row_tokens(section: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in section.lines() {
        if let Some(cells) = table_cells(line) {
            for cell in &cells {
                out.extend(identifier_tokens(cell));
            }
        }
    }
    out
}

/// Identifiers **defined** by a decision table: the decision column only.
///
/// In §0.6 the identifiers live in the second column ("Decision or issue"); the
/// other columns merely reference them ("(ADR-20)", "SAD-OI-04"). Counting every
/// cell made a single row appear to define the same id several times, producing
/// duplicate-id reports for rows that are perfectly well-formed.
fn definition_tokens(section: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in section.lines() {
        let Some(cells) = table_cells(line) else {
            continue;
        };
        let decision = if cells.first().is_some_and(|c| is_row_number(c)) {
            cells.get(1)
        } else {
            cells.first()
        };
        if let Some(cell) = decision {
            out.extend(identifier_tokens(cell));
        }
    }
    out
}

/// Collect identifiers defined by §0.6 and check that everything cited by the
/// §22.4 spike table, §26 ADR table and §28 issue/CR register is defined there.
fn check_identifier_tables(text: &str) -> (Vec<String>, Vec<Violation>) {
    let mut out = Vec::new();

    let zero_six = extract_section(text, "0.6");
    let defined = definition_tokens(zero_six);
    // §0.6 requires that a cited id "exists in this table" — existence is any
    // cell, because the table's own Resolver column is allowed to carry the id
    // (row 21 resolves through SP-03/04/05). "Defined exactly once" is the
    // stricter decision-column rule used for the duplicate check. Conflating the
    // two reported SP-03/04/05/06 as undefined although the table names them.
    let exists_set: BTreeSet<String> = row_tokens(zero_six).into_iter().collect();

    let citation_sections = [
        ("22.4", extract_section(text, "22.4")),
        ("26", extract_section(text, "Section 26")),
        ("28", extract_section(text, "Section 28")),
    ];

    let mut cited: BTreeMap<String, &str> = BTreeMap::new();
    for (name, body) in &citation_sections {
        for id in row_tokens(body) {
            cited.entry(id).or_insert(name);
        }
    }
    for (id, where_cited) in &cited {
        if !exists_set.contains(id.as_str()) {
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
    let zero_six = definition_tokens(extract_section(text, "0.6"));
    let twenty_eight = row_tokens(extract_section(text, "Section 28"));

    // §28 is the detail register for open issues and change requests only; §26
    // owns ADRs and §22.4 owns spikes, so comparing those families against §28
    // reported every ADR as "missing from §28" and said nothing about the
    // document. The comparison is confined to the families §28 is the register
    // for: an ADR is required by §26, and §26 is already checked above.
    let section_family = |id: &str| id.starts_with("SAD-OI-") || id.starts_with("CR-");
    let a: BTreeSet<String> = zero_six
        .into_iter()
        .filter(|id| section_family(id))
        .collect();
    let b: BTreeSet<String> = twenty_eight
        .into_iter()
        .filter(|id| section_family(id))
        .collect();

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

/// Recognise a heading line and return `(level, canonical token)`.
///
/// SAD v3.2 writes headings in two shapes, and the parser must know both:
///
/// * `Section 22: Testing` — a top-level section. Level 1.
/// * `0.6 Unified Decision Status Table` — a numbered subsection. Level equals its
///   depth: `0.6` and `22.4` are level 2, `7.4.1` is level 3.
///
/// Since the SAD was reformatted as Markdown (commit e9fd30d) every heading is
/// written with a leading `#` run — `# Section 26: …`, `## 0.6 …`, `### 7.4.1 …`.
/// That run is stripped first and, when present, is the heading's level
/// (`#` = 1, `##` = 2, …). A hash-less heading keeps the depth derived from its
/// shape, so both spellings parse to the same `(level, token)`.
///
/// A third shape is *not* a heading and must not be mistaken for one: an ordered
/// list item such as `1. The signed annex (ANX).` (SAD line 51). It ends in a dot,
/// so its final component is empty and it is rejected — which is why the number of
/// dots cannot be counted naively.
///
/// Matching the canonical token (not a raw prefix) is what keeps `Section 2` from
/// matching `Section 22`, and keeps a mid-line `30.6` cross-reference from being
/// read as the `0.6` heading.
fn heading_level(line: &str) -> Option<(u8, String)> {
    let mut rest = line.trim();

    // Markdown heading marker: a run of `#` that is followed by whitespace (or ends
    // the line). `#hashtag` is prose, not a heading.
    let mut hashes = 0u8;
    while let Some(stripped) = rest.strip_prefix('#') {
        hashes = hashes.saturating_add(1);
        rest = stripped;
    }
    let md_level = if hashes > 0 {
        if !(rest.is_empty() || rest.starts_with(char::is_whitespace)) {
            return None;
        }
        rest = rest.trim_start();
        Some(hashes.min(6))
    } else {
        None
    };

    if let Some(after_section) = rest.strip_prefix("Section ") {
        let digits: String = after_section
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if digits.is_empty() {
            return None;
        }
        let after = &after_section[digits.len()..];
        let is_boundary =
            after.is_empty() || after.starts_with(':') || after.starts_with(char::is_whitespace);
        return is_boundary.then(|| (md_level.unwrap_or(1), format!("Section {digits}")));
    }

    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    // A heading token is `d.d[.d…]`; a list marker `1.` ends with the dot.
    if !token.ends_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty()) {
        return None;
    }
    let after = &rest[token.len()..];
    let is_boundary =
        after.is_empty() || after.starts_with(':') || after.starts_with(char::is_whitespace);
    if !is_boundary {
        return None;
    }
    let depth = u8::try_from(parts.len()).ok()?;
    Some((md_level.unwrap_or(depth), token))
}

/// Slice the body of the section introduced by `start`.
///
/// The body runs to the next heading of the same or a shallower level, whatever
/// that heading happens to be. Deriving the end from the level is deliberate: an
/// explicit end-marker list is a guess about the document, and the guess failed —
/// it named `0.7` and `Section `, so in a document that goes straight from `0.6`
/// to `Section 22` the slice ran to the end of the file and swept the §22/§26/§28
/// tables into §0.6. Level boundaries hold for any well-formed document.
fn extract_section<'a>(text: &'a str, start: &str) -> &'a str {
    let mut offset = 0usize;
    let mut body_start: Option<usize> = None;
    let mut start_level = 0u8;

    for line in text.split_inclusive('\n') {
        let line_end = offset + line.len();
        if let Some((level, token)) = heading_level(line) {
            match body_start {
                None if token == start => {
                    body_start = Some(line_end);
                    start_level = level;
                }
                None => {}
                Some(begin) if level <= start_level => return &text[begin..offset],
                Some(_) => {}
            }
        }
        offset = line_end;
    }

    body_start.map_or("", |begin| &text[begin..])
}

/// The recorded exceptions for DEC-15 (SD-02).
///
/// DEC-15 was approved on 2026-12-09 for the plan's second option: a **recorded**
/// allowlist. The word "recorded" is load-bearing, so the format forces it —
///
/// ```text
/// RULE: needle | reference
/// ```
///
/// * every entry names the **rule** it applies to and a **needle** that must appear
///   in the violation message;
/// * every entry carries an explicit **reference** (the decision, the plan row, the
///   SAD section). An entry without one is itself a violation
///   (`DOC-WAIVER-UNJUSTIFIED`) — a naked suppression cannot be expressed here;
/// * an entry that matches nothing is reported (`DOC-WAIVER-STALE`), so the file
///   cannot silently accumulate dead waivers that look like coverage;
/// * only the SD-02 families can be waived at all. A wrong version string or a
///   duplicate definition is a defect with no "recorded exception" meaning, and
///   waiving it would hide it forever.
#[derive(Debug, Default, Clone)]
pub struct Allowlist {
    entries: Vec<Waiver>,
}

/// One recorded exception.
#[derive(Debug, Clone)]
struct Waiver {
    rule: String,
    needle: String,
    reference: String,
}

/// Rules a recorded exception may name — the two SD-02 identifier findings.
const WAIVABLE_RULES: [&str; 2] = ["DOC-UNDEFINED-ID", "DOC-0.6-VS-28"];

impl Allowlist {
    /// Read and parse the file. A missing/unreadable file is an empty list, not an
    /// error: the fixtures carry no allowlist and must still fail on their
    /// violations.
    fn load(path: &Path) -> (Self, Vec<Violation>) {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => (Self::default(), Vec::new()),
        }
    }

    /// Parse the recorded exceptions. Malformed lines become violations rather
    /// than being skipped, so a suppression attempt can never fail silently.
    fn parse(text: &str) -> (Self, Vec<Violation>) {
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        for (idx, line) in text.lines().map(str::trim).enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let lineno = idx + 1;
            let Some((rule, rest)) = line.split_once(':') else {
                errors.push(Violation::new(
                    "DOC-WAIVER-UNJUSTIFIED",
                    format!("line {lineno}: `{line}` is not `RULE: needle | reference`"),
                ));
                continue;
            };
            let rule = rule.trim();
            let Some((needle, reference)) = rest.split_once('|') else {
                errors.push(Violation::new(
                    "DOC-WAIVER-UNJUSTIFIED",
                    format!("line {lineno}: `{rule}` has no `| reference`"),
                ));
                continue;
            };
            let (needle, reference) = (needle.trim(), reference.trim());
            if !WAIVABLE_RULES.contains(&rule) {
                errors.push(Violation::new(
                    "DOC-WAIVER-UNJUSTIFIED",
                    format!("line {lineno}: rule `{rule}` is not waivable by DEC-15"),
                ));
                continue;
            }
            if needle.is_empty() || reference.is_empty() {
                errors.push(Violation::new(
                    "DOC-WAIVER-UNJUSTIFIED",
                    format!("line {lineno}: `{rule}` needs both a needle and a reference"),
                ));
                continue;
            }
            entries.push(Waiver {
                rule: rule.to_string(),
                needle: needle.to_string(),
                reference: reference.to_string(),
            });
        }
        (Self { entries }, errors)
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    /// Index of the entry that records this violation, if any.
    fn matching(&self, violation: &Violation) -> Option<usize> {
        self.entries
            .iter()
            .position(|w| w.rule == violation.rule && violation.message.contains(&w.needle))
    }

    /// The justification recorded for a matched entry, printed with the waiver so
    /// the report always shows *why* a finding was accepted.
    fn justification(&self, idx: usize) -> &str {
        self.entries.get(idx).map_or("", |w| w.reference.as_str())
    }

    /// Entries that matched no violation this run.
    fn stale(&self, used: &[bool]) -> Vec<Violation> {
        self.entries
            .iter()
            .zip(used)
            .filter(|(_, hit)| !**hit)
            .map(|(w, _)| {
                Violation::new(
                    "DOC-WAIVER-STALE",
                    format!(
                        "recorded exception `{}` ({needle}, {ref}) matched nothing; remove it",
                        w.rule,
                        needle = w.needle,
                        ref = w.reference,
                    ),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        check_duplicate_definitions, definition_tokens, extract_section, heading_level,
        identifier_tokens, row_tokens,
    };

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

    /// Both heading shapes in SAD v3.2 are recognised, with their depth.
    #[test]
    fn recognises_both_heading_shapes() {
        assert_eq!(
            heading_level("Section 22: Testing"),
            Some((1, "Section 22".into()))
        );
        assert_eq!(
            heading_level("0.6 Unified Decision Status Table"),
            Some((2, "0.6".into()))
        );
        assert_eq!(heading_level("22.4 Spikes"), Some((2, "22.4".into())));
        assert_eq!(heading_level("7.4.1 Components"), Some((3, "7.4.1".into())));
    }

    /// The Markdown spelling of the same headings parses to the same token and a
    /// level taken from the `#` run: `# Section 26` is level 1, `## 0.6` level 2,
    /// `## 22.4` level 2, `### 7.4.1` level 3 — and `#hashtag` is not a heading.
    #[test]
    fn recognises_markdown_headings() {
        assert_eq!(
            heading_level("# Section 26: Architecture Decision Record"),
            Some((1, "Section 26".into()))
        );
        assert_eq!(
            heading_level("## 0.6 Unified Decision Status Table"),
            Some((2, "0.6".into()))
        );
        assert_eq!(heading_level("## 22.4 Spikes"), Some((2, "22.4".into())));
        assert_eq!(
            heading_level("### 7.4.1 Components"),
            Some((3, "7.4.1".into()))
        );
        assert_eq!(heading_level("#hashtag is prose"), None);
    }

    /// A heading must not be recognised from inside a line: the `30.6`
    /// cross-reference on SAD line 18 is the defect that started this.
    #[test]
    fn cross_reference_is_not_a_heading() {
        assert_eq!(heading_level("(automated check in 30.6) |"), None);
        assert_eq!(
            heading_level("│           ├── check_doc.rs          # Document consistency (30.6)"),
            None
        );
    }

    /// `Section 2` must never be read as `Section 22`, and the reverse.
    #[test]
    fn section_two_is_not_twenty_two() {
        let two = heading_level("Section 2: Architectural Drivers").map(|(_, t)| t);
        let twenty_two = heading_level("Section 22: Testing").map(|(_, t)| t);
        assert_eq!(two.as_deref(), Some("Section 2"));
        assert_eq!(twenty_two.as_deref(), Some("Section 22"));
        assert_ne!(two, twenty_two);
    }

    /// An ordered list item (`1. The signed annex`) is prose, not a heading —
    /// although it starts with digits and a dot.
    #[test]
    fn ordered_list_item_is_not_a_heading() {
        assert_eq!(heading_level("1. The signed annex (ANX)."), None);
        assert_eq!(heading_level("4. This document."), None);
    }

    /// The §0.6 slice stops at the next heading of the same or shallower level,
    /// with no assumption that a specific `0.7` exists.
    #[test]
    fn section_stops_at_next_sibling_without_named_end() {
        let doc = "\
0.6 Table

| # | Decision |
|---|---|
| 1 | ADR-05 |

Section 22: Testing

| ID | Issue |
|---|---|
| SP-01 | x |
";
        let zero_six = extract_section(doc, "0.6");
        assert!(zero_six.contains("ADR-05"));
        assert!(
            !zero_six.contains("SP-01"),
            "§0.6 must stop before Section 22"
        );
    }

    /// A deeper subsection stays inside its parent.
    #[test]
    fn deeper_subsection_is_inside_parent() {
        let doc = "\
0.6 Table

| # | Decision |
|---|---|
| 1 | ADR-36 |

0.6.1 Note

still 0.6 content

0.7 Next

outside
";
        let zero_six = extract_section(doc, "0.6");
        assert!(zero_six.contains("ADR-36"));
        assert!(zero_six.contains("still 0.6 content"));
        assert!(!zero_six.contains("outside"));
    }

    /// The real SAD: ADR-05, ADR-36, ADR-37 and ADR-38 are found in the exact
    /// table locations that carry them - §0.6 rows and the §26 register - rather
    /// than being assumed present because they were absent from a report.
    #[test]
    fn real_sad_detects_required_adrs_in_place() {
        let sad = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/what_to_build/SAD/SAD_v3.2.md");
        let Ok(text) = std::fs::read_to_string(&sad) else {
            // The fixture-only run (cargo test in a stripped tree) has no SAD;
            // the parity proof lives in `prove_gates.py` instead.
            return;
        };

        let zero_six = extract_section(&text, "0.6");
        let adr26 = extract_section(&text, "Section 26");

        // §26 carries them as their own decision rows.
        let adr26_rows: Vec<String> = adr26
            .lines()
            .filter_map(super::table_cells)
            .filter_map(|cells| cells.first().cloned())
            .collect();
        for id in ["ADR-05", "ADR-36", "ADR-37", "ADR-38"] {
            assert!(
                adr26_rows.iter().any(|c| c.trim() == id),
                "{id} must be its own row in the §26 table, found: {adr26_rows:?}"
            );
        }

        // §0.6 defines ADR-05 in row 10's decision column, and names
        // ADR-36/37/38 in rows 35/36/37 (decision column and Resolver).
        let defined = definition_tokens(zero_six);
        let exists: std::collections::BTreeSet<String> = row_tokens(zero_six).into_iter().collect();
        assert!(defined.iter().any(|d| d == "ADR-05"));
        for id in ["ADR-36", "ADR-37", "ADR-38"] {
            assert!(exists.contains(id), "{id} must appear in the §0.6 table");
        }

        // ADR-36/37/38 are defined by their §0.6 row, so they must NOT be
        // reported as duplicates or undefined by the real run.
        assert_eq!(check_duplicate_definitions(&defined), vec![]);
    }

    /// §28 is the register for open issues and change requests only. The §0.6↔§28
    /// comparison must not pull ADR/SP families into a register that never lists them.
    #[test]
    fn real_sad_zero_six_vs_twenty_eight_is_clean() {
        let sad = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/what_to_build/SAD/SAD_v3.2.md");
        let Ok(text) = std::fs::read_to_string(&sad) else {
            return;
        };
        assert_eq!(super::check_zero_six_vs_twenty_eight(&text), vec![]);
    }

    // --- the DEC-15 waiver mechanism must not be able to hide anything ---------

    /// A suppression with no `| reference` is refused, not applied.
    #[test]
    fn waiver_without_reference_is_refused() {
        let (allow, errors) = super::Allowlist::parse("DOC-UNDEFINED-ID: ADR-01 cited |\n");
        assert_eq!(
            allow.len(),
            0,
            "an unreferenced waiver must not be recorded"
        );
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].rule, "DOC-WAIVER-UNJUSTIFIED");
    }

    /// A defect with no "recorded exception" meaning cannot be waived at all.
    #[test]
    fn non_waivable_rule_is_refused() {
        for line in [
            "DOC-VERSION: Version 3.2 | DEC-15\n",
            "DOC-DUPLICATE-ID: SAD-OI-13 | DEC-15\n",
            "ANYTHING-ELSE: x | DEC-15\n",
        ] {
            let (allow, errors) = super::Allowlist::parse(line);
            assert_eq!(allow.len(), 0, "`{line}` must not be waivable");
            assert_eq!(errors.len(), 1, "`{line}` must be reported");
            assert!(
                errors[0].message.contains("not waivable"),
                "{}",
                errors[0].message
            );
        }
    }

    /// An entry that matches nothing is reported, so dead waivers cannot pile up
    /// looking like coverage.
    #[test]
    fn stale_waiver_is_reported() {
        let (allow, errors) = super::Allowlist::parse("DOC-UNDEFINED-ID: ADR-99 cited | DEC-15\n");
        assert!(errors.is_empty());
        assert_eq!(allow.len(), 1);
        let violations = vec![super::Violation::new(
            "DOC-UNDEFINED-ID",
            "ADR-01 cited in §26 but absent from the §0.6 table",
        )];
        let mut used = vec![false; allow.len()];
        let mut waived = 0;
        for v in &violations {
            if let Some(idx) = allow.matching(v) {
                used[idx] = true;
                waived += 1;
            }
        }
        assert_eq!(waived, 0, "ADR-99 must not match ADR-01");
        let stale = allow.stale(&used);
        assert_eq!(stale.len(), 1);
        assert_eq!(stale[0].rule, "DOC-WAIVER-STALE");
    }

    /// A well-formed, matching entry waives exactly its own finding and nothing else.
    #[test]
    fn a_recorded_exception_waives_only_its_needle() {
        let (allow, errors) =
            super::Allowlist::parse("DOC-UNDEFINED-ID: ADR-15 cited | plan SD-02; DEC-15\n");
        assert!(errors.is_empty());
        let hit = super::Violation::new(
            "DOC-UNDEFINED-ID",
            "ADR-15 cited in §26 but absent from the §0.6 table",
        );
        let other = super::Violation::new(
            "DOC-UNDEFINED-ID",
            "ADR-21 cited in §26 but absent from the §0.6 table",
        );
        assert_eq!(allow.matching(&hit), Some(0));
        assert_eq!(allow.matching(&other), None);
    }

    /// The shipped allowlist must be exactly the 15 genuine SD-02 omissions and
    /// every one of them must carry a reference. This is the guard against the
    /// allowlist quietly growing.
    #[test]
    fn shipped_allowlist_is_the_expected_fifteen() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("doc-allowlist.txt");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let (allow, errors) = super::Allowlist::parse(&text);
        assert!(
            errors.is_empty(),
            "shipped allowlist has errors: {errors:?}"
        );
        assert_eq!(allow.len(), 15, "expected exactly 15 recorded exceptions");
        for w in &allow.entries {
            assert!(
                !w.reference.trim().is_empty(),
                "{} has no reference",
                w.needle
            );
        }
    }
}
