//! Event Envelope types generated from `contracts/events/envelope.schema.json`
//! (`CON-04`, `PF-T12`; SAD v3.2 §17.3; `CF-PF-11`; `D-04`).
//!
//! The generated file is included as a module so `cargo xtask gen` remains the
//! single writer; the generated module imports its own `Uuid`/`Timestamp`.

#[rustfmt::skip]
#[path = "../../../../../contracts/generated/rust/envelope.rs"]
mod generated;

pub use generated::{Envelope, Producer, Timestamp, ENVELOPE_FIELDS, ENVELOPE_OPTIONAL_FIELDS};

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use chrono::{TimeZone, Utc};
    use serde_json::{json, Value};
    use uuid::Uuid;

    use super::{Envelope, ENVELOPE_FIELDS, ENVELOPE_OPTIONAL_FIELDS};

    const ENVELOPE_SCHEMA: &str =
        include_str!("../../../../../contracts/events/envelope.schema.json");

    fn sample_envelope(aggregate: Option<(Uuid, i64)>) -> Envelope {
        Envelope {
            event_id: Uuid::parse_str("0193e4f0-0000-7000-8000-000000000001").expect("event id"),
            event_type: "kernel.job_due".to_string(),
            schema_version: 1,
            tenant_id: Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("tenant id"),
            occurred_at: Utc
                .with_ymd_and_hms(2026, 12, 25, 12, 0, 0)
                .single()
                .expect("instant"),
            correlation_id: "01JGZ0000000000000000000AB".to_string(),
            producer: "kernel".to_string(),
            payload: json!({"jobId": "0193e4f0-0000-7000-8000-000000000002"}),
            aggregate_id: aggregate.map(|(id, _)| id),
            aggregate_seq: aggregate.map(|(_, seq)| seq),
        }
    }

    // trace: PF-T12, MSG-T02, CF-PF-11, SAD-17.3
    #[test]
    fn envelope_schema_has_the_eight_required_and_two_optional_fields() {
        let schema: Value = serde_json::from_str(ENVELOPE_SCHEMA).expect("schema json");
        let required: Vec<&str> = schema
            .get("required")
            .and_then(Value::as_array)
            .expect("required array")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(required, ENVELOPE_FIELDS.to_vec());
        let props = schema
            .get("properties")
            .and_then(Value::as_object)
            .expect("properties object");
        let mut declared: Vec<&str> = props.keys().map(String::as_str).collect();
        declared.sort_unstable();
        let mut expected: Vec<&str> = ENVELOPE_FIELDS
            .iter()
            .chain(ENVELOPE_OPTIONAL_FIELDS.iter())
            .copied()
            .collect();
        expected.sort_unstable();
        assert_eq!(declared, expected);
        assert_eq!(
            schema.get("additionalProperties").and_then(Value::as_bool),
            Some(false)
        );
    }

    // trace: PF-T12, MSG-T02, CF-PF-11, SAD-17.3
    #[test]
    fn written_envelope_serializes_to_the_schema_shape() {
        let value = serde_json::to_value(sample_envelope(None)).expect("serialize");
        let obj = value.as_object().expect("object");
        for field in ENVELOPE_FIELDS {
            assert!(obj.contains_key(field), "missing required field {field}");
        }
        for field in ENVELOPE_OPTIONAL_FIELDS {
            assert!(obj.contains_key(field), "optional field {field} is emitted");
        }
        assert_eq!(obj.get("aggregate_id"), Some(&Value::Null));
        assert_eq!(obj.get("aggregate_seq"), Some(&Value::Null));
        assert!(obj.get("event_id").and_then(Value::as_str).is_some());
        assert!(obj.get("occurred_at").and_then(Value::as_str).is_some());
        assert!(obj.get("payload").and_then(Value::as_object).is_some());
    }

    // trace: PF-T12, MSG-T06, SAD-11.6, CF-PF-11
    #[test]
    fn old_eight_field_envelope_still_deserializes() {
        let old = json!({
            "event_id": "0193e4f0-0000-7000-8000-000000000001",
            "event_type": "kernel.job_due",
            "schema_version": 1,
            "tenant_id": "11111111-1111-4111-8111-111111111111",
            "occurred_at": "2026-12-25T12:00:00Z",
            "correlation_id": "01JGZ0000000000000000000AB",
            "producer": "kernel",
            "payload": {"jobId": "0193e4f0-0000-7000-8000-000000000002"}
        });
        let envelope: Envelope = serde_json::from_value(old).expect("old envelope");
        assert!(envelope.aggregate_id.is_none());
        assert!(envelope.aggregate_seq.is_none());
        assert_eq!(envelope.schema_version, 1);
    }

    // trace: PF-T12, MSG-T06, CF-PF-11, SAD-11.6
    #[test]
    fn new_envelope_with_aggregate_fields_round_trips() {
        let aggregate_id = Uuid::parse_str("0193e4f0-0000-7000-8000-0000000000aa").expect("agg");
        let envelope = sample_envelope(Some((aggregate_id, 7)));
        let value = serde_json::to_value(&envelope).expect("serialize");
        assert_eq!(
            value.get("aggregate_id").and_then(Value::as_str),
            Some("0193e4f0-0000-7000-8000-0000000000aa")
        );
        assert_eq!(value.get("aggregate_seq").and_then(Value::as_i64), Some(7));
        let back: Envelope = serde_json::from_value(value).expect("deserialize");
        assert_eq!(back, envelope);
    }
}
