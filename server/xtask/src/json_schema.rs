//! A dependency-free JSON Schema (draft 2020-12) subset validator, and the
//! mini-regex engine its `pattern` keyword needs.
//!
//! Why hand-written: the sandbox has no network for `cargo add`, and the only
//! crates available are the ones already in `Cargo.lock`. Adding a crate would
//! also make the contract check depend on a build the CI stage-2 gate must not
//! need. The subset below is exactly the vocabulary the contract files in
//! `contracts/` use; a schema keyword outside it is a *violation*, never a silent
//! pass, so a future contract that needs more of JSON Schema fails loudly.

use serde_json::Value;

/// Keywords this validator understands. Annotations (title/description/default/
/// `x-*`) are accepted and ignored; everything else must be understood or the
/// schema is refused.
const KNOWN_KEYWORDS: [&str; 26] = [
    "$schema",
    "$id",
    "$comment",
    "$defs",
    "$ref",
    "title",
    "description",
    "default",
    "type",
    "required",
    "properties",
    "additionalProperties",
    "enum",
    "const",
    "pattern",
    "format",
    "items",
    "minItems",
    "maxItems",
    "minLength",
    "minProperties",
    "minimum",
    "maximum",
    "allOf",
    "if",
    "then",
];

/// Validate `instance` against `schema`, resolving local `$ref`s against `root`.
///
/// `path` is the instance location used in messages, e.g. `$.payload.jobId`.
pub fn validate(schema: &Value, instance: &Value, root: &Value, path: &str) -> Result<(), String> {
    // A boolean schema: `true` accepts, `false` rejects.
    if let Value::Bool(flag) = schema {
        return if *flag {
            Ok(())
        } else {
            Err(format!("{path}: rejected by a `false` schema"))
        };
    }

    let Some(obj) = schema.as_object() else {
        return Err(format!("{path}: schema node is not an object or boolean"));
    };

    if let Some(pointer) = obj.get("$ref").and_then(Value::as_str) {
        let target = resolve_pointer(root, pointer)
            .ok_or_else(|| format!("{path}: unresolvable $ref {pointer}"))?;
        return validate(target, instance, root, path);
    }

    for key in obj.keys() {
        if !KNOWN_KEYWORDS.contains(&key.as_str()) && !key.starts_with("x-") {
            return Err(format!(
                "{path}: schema uses the unsupported keyword `{key}`; extend the \
                 validator rather than leaving it unchecked"
            ));
        }
    }

    if let Some(expected) = obj.get("type") {
        let types: Vec<&str> = match expected {
            Value::String(s) => vec![s.as_str()],
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            _ => {
                return Err(format!(
                    "{path}: `type` must be a string or an array of strings"
                ))
            }
        };
        if !types.iter().any(|t| matches_type(instance, t)) {
            return Err(format!(
                "{path}: expected type {:?}, found {}",
                types,
                json_type_name(instance)
            ));
        }
    }

    if let Some(expected) = obj.get("const") {
        if instance != expected {
            return Err(format!(
                "{path}: expected the constant {}, found {}",
                compact(expected),
                compact(instance)
            ));
        }
    }

    if let Some(Value::Array(options)) = obj.get("enum") {
        if !options.contains(instance) {
            return Err(format!(
                "{path}: {} is not one of {}",
                compact(instance),
                compact(&Value::Array(options.clone()))
            ));
        }
    }

    if let Some(Value::String(pattern)) = obj.get("pattern") {
        let Some(text) = instance.as_str() else {
            return Err(format!("{path}: `pattern` needs a string instance"));
        };
        if !full_match(pattern, text) {
            return Err(format!("{path}: \"{text}\" does not match /{pattern}/"));
        }
    }

    if let Some(Value::String(format)) = obj.get("format") {
        if let Some(text) = instance.as_str() {
            check_format(format, text).map_err(|why| format!("{path}: {why}"))?;
        }
    }

    if let Value::String(text) = instance {
        if let Some(min) = obj.get("minLength").and_then(Value::as_u64) {
            if (text.chars().count() as u64) < min {
                return Err(format!("{path}: shorter than minLength {min}"));
            }
        }
    }

    if let Some(number) = instance.as_f64() {
        if let Some(min) = obj.get("minimum").and_then(Value::as_f64) {
            if number < min {
                return Err(format!("{path}: {number} is below minimum {min}"));
            }
        }
        if let Some(max) = obj.get("maximum").and_then(Value::as_f64) {
            if number > max {
                return Err(format!("{path}: {number} is above maximum {max}"));
            }
        }
    }

    if let Value::Array(items) = instance {
        if let Some(min) = obj.get("minItems").and_then(Value::as_u64) {
            if (items.len() as u64) < min {
                return Err(format!(
                    "{path}: {n} item(s) is below minItems {min}",
                    n = items.len()
                ));
            }
        }
        if let Some(max) = obj.get("maxItems").and_then(Value::as_u64) {
            if (items.len() as u64) > max {
                return Err(format!(
                    "{path}: {n} item(s) is above maxItems {max}",
                    n = items.len()
                ));
            }
        }
        if let Some(item_schema) = obj.get("items") {
            for (index, item) in items.iter().enumerate() {
                validate(item_schema, item, root, &format!("{path}[{index}]"))?;
            }
        }
    }

    if let Value::Object(map) = instance {
        if let Some(Value::Array(required)) = obj.get("required") {
            for key in required.iter().filter_map(Value::as_str) {
                if !map.contains_key(key) {
                    return Err(format!("{path}: missing required property `{key}`"));
                }
            }
        }
        if let Some(min) = obj.get("minProperties").and_then(Value::as_u64) {
            if (map.len() as u64) < min {
                return Err(format!("{path}: fewer than minProperties {min}"));
            }
        }
        let properties = obj.get("properties").and_then(Value::as_object);
        if let Some(props) = properties {
            for (key, sub_schema) in props {
                if let Some(value) = map.get(key) {
                    validate(sub_schema, value, root, &format!("{path}.{key}"))?;
                }
            }
        }
        match obj.get("additionalProperties") {
            Some(Value::Bool(false)) => {
                for key in map.keys() {
                    let declared = properties.is_some_and(|p| p.contains_key(key));
                    if !declared {
                        return Err(format!("{path}: property `{key}` is not allowed here"));
                    }
                }
            }
            Some(extra @ Value::Object(_)) => {
                for (key, value) in map {
                    let declared = properties.is_some_and(|p| p.contains_key(key));
                    if !declared {
                        validate(extra, value, root, &format!("{path}.{key}"))?;
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(Value::Array(branches)) = obj.get("allOf") {
        for branch in branches {
            validate(branch, instance, root, path)?;
        }
    }

    if let (Some(condition), Some(then_branch)) = (obj.get("if"), obj.get("then")) {
        if validate(condition, instance, root, path).is_ok() {
            validate(then_branch, instance, root, path)?;
        }
    }

    Ok(())
}

/// Validate against the schema stored at a local pointer in `root`, e.g.
/// `#/$defs/ticket`. Used for the sub-schemas of a multi-schema file.
pub fn validate_at(root: &Value, pointer: &str, instance: &Value) -> Result<(), String> {
    let target = resolve_pointer(root, pointer)
        .ok_or_else(|| format!("{pointer}: no such schema in the document"))?;
    validate(target, instance, root, "$")
}

fn matches_type(instance: &Value, expected: &str) -> bool {
    match expected {
        "object" => instance.is_object(),
        "array" => instance.is_array(),
        "string" => instance.is_string(),
        "boolean" => instance.is_boolean(),
        "null" => instance.is_null(),
        "integer" => instance.as_f64().is_some_and(|n| n.fract() == 0.0),
        "number" => instance.is_number(),
        _ => false,
    }
}

fn json_type_name(instance: &Value) -> &'static str {
    match instance {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn compact(value: &Value) -> String {
    let text = value.to_string();
    if text.len() > 80 {
        let mut cut = 80;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        format!("{}…", &text[..cut])
    } else {
        text
    }
}

/// Resolve a local JSON pointer (`#/$defs/x`, `#/properties/y`).
pub fn resolve_pointer<'a>(root: &'a Value, pointer: &str) -> Option<&'a Value> {
    let path = pointer.strip_prefix('#')?;
    if path.is_empty() {
        return Some(root);
    }
    let mut node = root;
    for raw in path.trim_start_matches('/').split('/') {
        let token = raw.replace("~1", "/").replace("~0", "~");
        node = node.get(&token)?;
    }
    Some(node)
}

/// The `format` assertions the contracts use. An unknown format is a violation,
/// never a pass: silent acceptance is how contract checks rot.
pub fn check_format(format: &str, text: &str) -> Result<(), String> {
    match format {
        "uuid" => {
            if is_uuid(text) {
                Ok(())
            } else {
                Err(format!("\"{text}\" is not a UUID"))
            }
        }
        "date-time" | "date-time-utc" => {
            if is_utc_instant(text) {
                Ok(())
            } else {
                Err(format!("\"{text}\" is not a UTC ISO-8601 instant"))
            }
        }
        "ulid" => {
            if is_ulid(text) {
                Ok(())
            } else {
                Err(format!("\"{text}\" is not a ULID"))
            }
        }
        "event-type" => {
            if is_event_type(text) {
                Ok(())
            } else {
                Err(format!(
                    "\"{text}\" is not a {{module}}.{{entity}}_{{past_verb}} name"
                ))
            }
        }
        "error-code" => {
            if is_error_code(text) {
                Ok(())
            } else {
                Err(format!("\"{text}\" is not a {{MODULE}}-{{nnn}} code"))
            }
        }
        "channel" => {
            if is_channel(text) {
                Ok(())
            } else {
                Err(format!("\"{text}\" is not a subscription channel"))
            }
        }
        other => Err(format!("unsupported format `{other}`")),
    }
}

fn is_uuid(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) {
            *byte == b'-'
        } else {
            byte.is_ascii_hexdigit()
        }
    })
}

/// UTC instant, ISO-8601, mandatory `Z`, at most microsecond precision (SAD §6.5).
fn is_utc_instant(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() < 20 || !text.ends_with('Z') {
        return false;
    }
    let digits = |start: usize, len: usize| {
        bytes
            .get(start..start + len)
            .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
    };
    if !(digits(0, 4)
        && digits(5, 2)
        && digits(8, 2)
        && digits(11, 2)
        && digits(14, 2)
        && digits(17, 2))
    {
        return false;
    }
    if bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || bytes.get(10) != Some(&b'T')
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
    {
        return false;
    }
    let rest = &text[19..text.len() - 1];
    if rest.is_empty() {
        return true;
    }
    let Some(fraction) = rest.strip_prefix('.') else {
        return false;
    };
    (1..=6).contains(&fraction.len()) && fraction.bytes().all(|b| b.is_ascii_digit())
}

/// Crockford base32 ULID: 26 characters, first `0`-`7`, and no I/L/O/U (SAD §12.4).
fn is_ulid(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 26 || !(b'0'..=b'7').contains(&bytes[0]) {
        return false;
    }
    bytes[1..].iter().all(|b| {
        b.is_ascii_digit()
            || ((*b).is_ascii_uppercase() && !matches!(*b, b'I' | b'L' | b'O' | b'U'))
    })
}

fn is_event_type(text: &str) -> bool {
    let Some((module, rest)) = text.split_once('.') else {
        return false;
    };
    let starts_lower = |s: &str| s.as_bytes().first().is_some_and(u8::is_ascii_lowercase);
    let module_ok = !module.is_empty()
        && starts_lower(module)
        && module
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    let entity_ok = !rest.is_empty()
        && starts_lower(rest)
        && rest
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    module_ok && entity_ok
}

fn is_error_code(text: &str) -> bool {
    let Some((module, number)) = text.rsplit_once('-') else {
        return false;
    };
    let module_ok = (3..=16).contains(&module.len())
        && module
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_uppercase)
        && module
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    let number_ok = number.len() == 3 && number.bytes().all(|b| b.is_ascii_digit());
    module_ok && number_ok
}

fn is_channel(text: &str) -> bool {
    let Some((scope, id)) = text.split_once(':') else {
        return false;
    };
    let scope_ok = matches!(scope, "tenant" | "user" | "exam" | "paper" | "proctor");
    let id_ok = (1..=96).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'-'));
    scope_ok && id_ok
}

// ---------------------------------------------------------------------------
// Mini-regex: the subset of ECMA-262 the contract `pattern`s use.
//   literals, escapes (\d \w \s and escaped punctuation), classes [a-z0-9_] and
//   negated [^...], `.`, groups `( )` with `|`, quantifiers ? * + {n} {n,m},
//   anchors ^ and $. Matching is full-string: every contract pattern is anchored
//   and a partial match would accept a string the contract rejects.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum ClassItem {
    Range(char, char),
    One(char),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Class {
    negated: bool,
    items: Vec<ClassItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Char(char),
    Digit,
    Word,
    Space,
    Any,
    Class(Class),
    /// Alternatives, each a sequence of nodes.
    Group(Vec<Vec<Node>>),
    /// `node` repeated `min..=max` times (`None` = unbounded).
    Repeat(Box<Node>, u32, Option<u32>),
}

/// Does `pattern` match the whole of `text`?
pub fn full_match(pattern: &str, text: &str) -> bool {
    let mut chars: Vec<char> = pattern.chars().collect();
    if chars.first() == Some(&'^') {
        chars.remove(0);
    }
    if chars.last() == Some(&'$') {
        chars.pop();
    }
    let mut parser = Parser { chars, pos: 0 };
    let Ok(alternatives) = parser.parse_alternatives() else {
        return false;
    };
    if parser.pos != parser.chars.len() {
        return false;
    }
    let haystack: Vec<char> = text.chars().collect();
    alternatives
        .iter()
        .any(|sequence| match_nodes(sequence, &haystack, 0, haystack.len()))
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos += 1;
        }
        ch
    }

    fn parse_alternatives(&mut self) -> Result<Vec<Vec<Node>>, String> {
        let mut alternatives = vec![self.parse_sequence()?];
        while self.peek() == Some('|') {
            self.pos += 1;
            alternatives.push(self.parse_sequence()?);
        }
        Ok(alternatives)
    }

    fn parse_sequence(&mut self) -> Result<Vec<Node>, String> {
        let mut out = Vec::new();
        while let Some(ch) = self.peek() {
            if ch == '|' || ch == ')' {
                break;
            }
            let atom = self.parse_atom()?;
            let (min, max) = self.parse_quantifier()?;
            if min == 1 && max == Some(1) {
                out.push(atom);
            } else {
                out.push(Node::Repeat(Box::new(atom), min, max));
            }
        }
        Ok(out)
    }

    fn parse_atom(&mut self) -> Result<Node, String> {
        let Some(ch) = self.bump() else {
            return Err("unexpected end of pattern".to_string());
        };
        match ch {
            '(' => {
                let alternatives = self.parse_alternatives()?;
                if self.bump() != Some(')') {
                    return Err("unbalanced (".to_string());
                }
                Ok(Node::Group(alternatives))
            }
            '[' => self.parse_class(),
            '.' => Ok(Node::Any),
            '\\' => match self.bump() {
                Some('d') => Ok(Node::Digit),
                Some('w') => Ok(Node::Word),
                Some('s') => Ok(Node::Space),
                Some(other) => Ok(Node::Char(other)),
                None => Err("dangling escape".to_string()),
            },
            other => Ok(Node::Char(other)),
        }
    }

    fn parse_class(&mut self) -> Result<Node, String> {
        let negated = self.peek() == Some('^');
        if negated {
            self.pos += 1;
        }
        let mut items = Vec::new();
        loop {
            let Some(ch) = self.bump() else {
                return Err("unterminated [".to_string());
            };
            let start = if ch == '\\' {
                match self.bump() {
                    Some('d') => {
                        items.push(ClassItem::Range('0', '9'));
                        continue;
                    }
                    Some('w') => {
                        items.push(ClassItem::Range('0', '9'));
                        items.push(ClassItem::Range('A', 'Z'));
                        items.push(ClassItem::Range('a', 'z'));
                        items.push(ClassItem::One('_'));
                        continue;
                    }
                    Some(other) => other,
                    None => return Err("dangling escape in class".to_string()),
                }
            } else if ch == ']' {
                break;
            } else {
                ch
            };
            if self.peek() == Some('-') && self.chars.get(self.pos + 1) != Some(&']') {
                self.pos += 1;
                let Some(end) = self.bump() else {
                    return Err("unterminated range".to_string());
                };
                items.push(ClassItem::Range(start, end));
            } else {
                items.push(ClassItem::One(start));
            }
        }
        Ok(Node::Class(Class { negated, items }))
    }

    fn parse_quantifier(&mut self) -> Result<(u32, Option<u32>), String> {
        match self.peek() {
            Some('?') => {
                self.pos += 1;
                Ok((0, Some(1)))
            }
            Some('*') => {
                self.pos += 1;
                Ok((0, None))
            }
            Some('+') => {
                self.pos += 1;
                Ok((1, None))
            }
            Some('{') => {
                let start = self.pos;
                self.pos += 1;
                let mut first = String::new();
                while let Some(ch) = self.peek() {
                    if ch.is_ascii_digit() {
                        first.push(ch);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                if first.is_empty() {
                    self.pos = start;
                    return Ok((1, Some(1)));
                }
                let min: u32 = first.parse().unwrap_or(1);
                match self.peek() {
                    Some('}') => {
                        self.pos += 1;
                        Ok((min, Some(min)))
                    }
                    Some(',') => {
                        self.pos += 1;
                        let mut second = String::new();
                        while let Some(ch) = self.peek() {
                            if ch.is_ascii_digit() {
                                second.push(ch);
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                        if self.peek() != Some('}') {
                            return Err("unterminated {n,m}".to_string());
                        }
                        self.pos += 1;
                        if second.is_empty() {
                            Ok((min, None))
                        } else {
                            Ok((min, Some(second.parse().unwrap_or(min))))
                        }
                    }
                    _ => Err("malformed {n}".to_string()),
                }
            }
            _ => Ok((1, Some(1))),
        }
    }
}

/// Match the whole of `nodes` against `text[pos..end]`.
fn match_nodes(nodes: &[Node], text: &[char], pos: usize, end: usize) -> bool {
    let Some((first, rest)) = nodes.split_first() else {
        return pos == end;
    };
    match first {
        Node::Repeat(inner, min, max) => repeat(
            &Repeat {
                inner,
                min: *min,
                max: *max,
                done: 0,
            },
            rest,
            text,
            pos,
            end,
        ),
        Node::Group(alternatives) => alternatives.iter().any(|alt| {
            // A group may consume any prefix of the remaining range; try them all.
            (pos..=end).any(|split| {
                match_nodes(alt, text, pos, split) && match_nodes(rest, text, split, end)
            })
        }),
        simple => match consume(simple, text, pos) {
            Some(next) => match_nodes(rest, text, next, end),
            None => false,
        },
    }
}

/// The state of one `Node::Repeat` under evaluation: the node, its bounds, and how many
/// repetitions have already been consumed. Grouping them keeps `repeat` within the
/// argument-count limit without suppressing the lint (clippy::too_many_arguments).
struct Repeat<'a> {
    inner: &'a Node,
    min: u32,
    max: Option<u32>,
    done: u32,
}

impl Repeat<'_> {
    fn advanced(&self) -> Self {
        Self {
            inner: self.inner,
            min: self.min,
            max: self.max,
            done: self.done + 1,
        }
    }
}

fn repeat(state: &Repeat<'_>, rest: &[Node], text: &[char], pos: usize, end: usize) -> bool {
    if state.done >= state.min && match_nodes(rest, text, pos, end) {
        return true;
    }
    if let Some(limit) = state.max {
        if state.done >= limit {
            return false;
        }
    }
    match state.inner {
        Node::Group(alternatives) => alternatives.iter().any(|alt| {
            // At least one character per repetition: none of the contract
            // patterns repeat a nullable group, so this cannot skip a match.
            ((pos + 1)..=end).any(|split| {
                match_nodes(alt, text, pos, split)
                    && repeat(&state.advanced(), rest, text, split, end)
            })
        }),
        simple => match consume(simple, text, pos) {
            Some(next) => repeat(&state.advanced(), rest, text, next, end),
            None => false,
        },
    }
}

fn consume(node: &Node, text: &[char], pos: usize) -> Option<usize> {
    match node {
        Node::Char(expected) => (*text.get(pos)? == *expected).then_some(pos + 1),
        Node::Digit => text.get(pos)?.is_ascii_digit().then_some(pos + 1),
        Node::Word => {
            let ch = *text.get(pos)?;
            (ch.is_ascii_alphanumeric() || ch == '_').then_some(pos + 1)
        }
        Node::Space => text.get(pos)?.is_whitespace().then_some(pos + 1),
        Node::Any => text.get(pos).map(|_| pos + 1),
        Node::Class(class) => {
            let ch = *text.get(pos)?;
            let hit = class.items.iter().any(|item| match item {
                ClassItem::Range(from, to) => (*from..=*to).contains(&ch),
                ClassItem::One(one) => *one == ch,
            });
            (hit != class.negated).then_some(pos + 1)
        }
        Node::Group(_) | Node::Repeat(_, _, _) => None,
    }
}

#[cfg(test)]
mod tests {
    // See vectors.rs: test-only `expect`/`unwrap` allowance, scoped to this module.
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{full_match, is_ulid, validate, validate_at};
    use serde_json::json;

    #[test]
    fn match_handles_class_and_quantifier() {
        assert!(full_match("^[a-z][a-z0-9_]*$", "job_due"));
        assert!(!full_match("^[a-z][a-z0-9_]*$", "Job_due"));
        assert!(!full_match("^[a-z][a-z0-9_]*$", "job-due"));
    }

    #[test]
    fn match_handles_group_and_optional() {
        assert!(full_match("^a(bc)?d$", "ad"));
        assert!(full_match("^a(bc)?d$", "abcd"));
        assert!(!full_match("^a(bc)?d$", "abd"));
        assert!(full_match("^(x|y)+$", "xyxy"));
        assert!(!full_match("^(x|y)+$", "xyxz"));
    }

    #[test]
    fn match_handles_negated_class_and_ranges() {
        assert!(full_match("^[^0-9]+$", "abc"));
        assert!(!full_match("^[^0-9]+$", "ab1"));
        assert!(full_match("^[0-9A-HJKMNP-TV-Z]{3}$", "0AB"));
        assert!(!full_match("^[0-9A-HJKMNP-TV-Z]{3}$", "IIA"));
    }

    #[test]
    fn ulid_rules() {
        assert!(is_ulid("01JB7QK4M2XR9T3N8V5CDGFH0P"));
        assert!(
            !is_ulid("81JB7QK4M2XR9T3N8V5CDGFH0P"),
            "first char must be 0-7"
        );
        assert!(!is_ulid("01JB7QK4M2XR9T3N8V5CDGFH0"), "too short");
        assert!(!is_ulid("01JB7QK4M2XR9T3N8V5CDGFH0I"), "I is not Crockford");
    }

    #[test]
    fn format_and_pattern_are_both_enforced() {
        let schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["a"],
            "properties": { "a": { "type": "string", "format": "uuid" } }
        });
        assert!(validate(
            &schema,
            &json!({"a": "00000000-0000-7000-8000-0000000000aa"}),
            &schema,
            "$"
        )
        .is_ok());
        assert!(validate(&schema, &json!({"a": "nope"}), &schema, "$").is_err());
        assert!(validate(
            &schema,
            &json!({"a": "00000000-0000-7000-8000-0000000000aa", "b": 1}),
            &schema,
            "$"
        )
        .is_err());
    }

    #[test]
    fn unsupported_keyword_is_an_error_not_a_pass() {
        let schema = json!({ "type": "string", "oneOf": [] });
        let err = validate(&schema, &json!("x"), &schema, "$").unwrap_err();
        assert!(err.contains("unsupported keyword"), "{err}");
    }

    #[test]
    fn refs_and_defs_resolve() {
        let root = json!({
            "$defs": { "u": { "type": "string", "format": "ulid" } },
            "type": "object",
            "properties": { "id": { "$ref": "#/$defs/u" } }
        });
        assert!(validate(
            &root,
            &json!({"id": "01JB7QK4M2XR9T3N8V5CDGFH0P"}),
            &root,
            "$"
        )
        .is_ok());
        assert!(validate(&root, &json!({"id": "nope"}), &root, "$").is_err());
        assert!(validate_at(&root, "#/$defs/u", &json!("01JB7QK4M2XR9T3N8V5CDGFH0P")).is_ok());
    }

    #[test]
    fn if_then_is_conditional() {
        let root = json!({
            "type": "object",
            "properties": { "t": { "enum": ["a", "b"] } },
            "allOf": [{
                "if": { "properties": { "t": { "const": "a" } }, "required": ["t"] },
                "then": { "required": ["extra"] }
            }]
        });
        assert!(validate(&root, &json!({"t": "a", "extra": 1}), &root, "$").is_ok());
        assert!(validate(&root, &json!({"t": "a"}), &root, "$").is_err());
        assert!(validate(&root, &json!({"t": "b"}), &root, "$").is_ok());
    }
}
