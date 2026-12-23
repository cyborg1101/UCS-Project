//! `CRY-02`: encoding the same map with different key insertion order gives
//! identical bytes.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use proptest::prelude::*;
use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;
use ums_crypto::cbor_deterministic_encode;

struct OrderedMap(Vec<(String, i64)>);

impl Serialize for OrderedMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

proptest! {
    // trace: PF-T04, CRY-02, SAD-6.5
    #[test]
    fn cry_02_insertion_order_does_not_change_encoding(
        entries in prop::collection::vec((any::<i16>(), any::<i64>()), 0..12)
    ) {
        let pairs: Vec<(String, i64)> = entries
            .iter()
            .enumerate()
            .map(|(index, (tag, value))| (format!("k{tag}_{index}"), *value))
            .collect();

        let forward = cbor_deterministic_encode(&OrderedMap(pairs.clone()))
            .expect("encode forward insertion order");

        let mut reversed_pairs = pairs.clone();
        reversed_pairs.reverse();
        let reversed = cbor_deterministic_encode(&OrderedMap(reversed_pairs))
            .expect("encode reversed insertion order");

        prop_assert_eq!(&forward, &reversed);

        let mut rotated_pairs = pairs;
        if !rotated_pairs.is_empty() {
            rotated_pairs.rotate_left(1);
        }
        let rotated = cbor_deterministic_encode(&OrderedMap(rotated_pairs))
            .expect("encode rotated insertion order");

        prop_assert_eq!(&forward, &rotated);
    }
}
