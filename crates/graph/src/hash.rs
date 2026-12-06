// From reflow2 0.105.0 crates/reflow2-core/src/graph.rs (`node_content_hash`): what it computes is unchanged (choice G8).
//! A record's content hash (choice G8), and the 8-byte hash of an id (choice G1).

use sha2::{Digest, Sha256};

use crate::Properties;

/// The canonical content hash of a record's properties: SHA-256 over the properties as compact JSON with their
/// names in sorted order, written `sha256:` and 64 lower-case hex digits. Stamps are never part of it: they are kept
/// outside the property map (choice G2).
///
/// It is reflow2's function, unchanged, so the same properties give the same hash as in reflow2 0.105.0. There is
/// one copy of it in the program: `kinds` compares it and `exchange` writes it, and both read it from here.
pub fn content_hash(properties: &Properties) -> String {
    // `Properties` is a sorted map, so the JSON has its names in order, as reflow2's `BTreeMap` copy had.
    let text = serde_json::to_string(properties).unwrap_or_default();
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(7 + 64);
    hex.push_str("sha256:");
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// The 8-byte hash an id's keys begin with: the first 8 bytes of the SHA-256 of the id as UTF-8 (choice G1).
pub(crate) fn id_hash(id: &str) -> [u8; 8] {
    let digest = Sha256::digest(id.as_bytes());
    let mut out = [0u8; 8];
    out.copy_from_slice(&digest[..8]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Value;

    #[test]
    fn the_hash_is_over_sorted_compact_json_and_ignores_the_order_given() {
        let mut a = Properties::new();
        a.insert("name".into(), Value::from("Auth"));
        a.insert("priority".into(), Value::from("high"));
        let mut b = Properties::new();
        b.insert("priority".into(), Value::from("high"));
        b.insert("name".into(), Value::from("Auth"));
        assert_eq!(content_hash(&a), content_hash(&b));
        // The text hashed is `{"name":"Auth","priority":"high"}`.
        let expected = {
            let digest = Sha256::digest(br#"{"name":"Auth","priority":"high"}"#);
            let mut s = String::from("sha256:");
            for byte in digest {
                s.push_str(&format!("{byte:02x}"));
            }
            s
        };
        assert_eq!(content_hash(&a), expected);
    }

    #[test]
    fn the_id_hash_is_the_first_eight_bytes_of_sha256() {
        let full = Sha256::digest(b"req:auth");
        assert_eq!(id_hash("req:auth").as_slice(), &full[..8]);
    }
}
