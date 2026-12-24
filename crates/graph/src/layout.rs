//! The key spaces, and how a record, a link, an index entry and a list of changes become keys (choice G1).
//!
//! | Key space | Key | Value |
//! |---|---|---|
//! | `meta` | a fixed name | the design's id and name, the schema version, each follower's confirmed number |
//! | `records` | type code, id | the record's stamps and properties |
//! | `id_types` | id hash, id, type code | nothing |
//! | `links` | link type code, from id, a zero byte, to id | the link's properties |
//! | `links_out` | from id hash, from id, a zero byte, link type code, to id | nothing |
//! | `links_in` | to id hash, to id, a zero byte, link type code, from id | nothing |
//! | `index` | type code, property name, a zero byte, the value written so its order is kept, id | nothing |
//! | `changes` | commit number, 8 bytes, high byte first | the list of changes |
//!
//! An id is any text without a zero byte (interface 3, rule 12), so a zero byte ends an id wherever another part
//! follows it. Where an id is last in a key, it runs to the end. Every key looked up by an id begins with the id's
//! 8-byte hash, and the id follows in full, so two ids with one hash are still two keys.

use schema::Schema;
use store::{KeySpace, ReadBy};

use crate::{GraphError, Value};

/// The length of an id's hash, and of a type's code, in a key.
pub(crate) const HASH_LEN: usize = 8;
pub(crate) const CODE_LEN: usize = schema::TypeCode::LEN;

/// The one key of `meta`.
pub(crate) const META_KEY: &[u8] = b"design";

/// The eight key spaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Space {
    Meta,
    Records,
    IdTypes,
    Links,
    LinksOut,
    LinksIn,
    Index,
    Changes,
}

impl Space {
    pub(crate) const ALL: [Space; 8] = [
        Space::Meta,
        Space::Records,
        Space::IdTypes,
        Space::Links,
        Space::LinksOut,
        Space::LinksIn,
        Space::Index,
        Space::Changes,
    ];

    /// The key space's name in the store.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Space::Meta => "meta",
            Space::Records => "records",
            Space::IdTypes => "id_types",
            Space::Links => "links",
            Space::LinksOut => "links_out",
            Space::LinksIn => "links_in",
            Space::Index => "index",
            Space::Changes => "changes",
        }
    }

    /// How the key space is read (`store`'s choice C5).
    fn read_by(self) -> ReadBy {
        match self {
            Space::Meta => ReadBy::WholeKey,
            Space::Records | Space::IdTypes | Space::Links | Space::LinksOut | Space::LinksIn => {
                ReadBy::FixedPrefix(HASH_LEN)
            }
            Space::Index | Space::Changes => ReadBy::KeyOrder,
        }
    }
}

/// The eight key spaces a design's store is opened with, and how each is read. Whoever opens the store for a
/// design opens it with these.
pub fn key_spaces() -> Vec<KeySpace> {
    Space::ALL
        .iter()
        .map(|space| KeySpace::new(space.name(), space.read_by()))
        .collect()
}

/// The hash an id's keys begin with. A function, so a test can force two ids onto one hash.
pub(crate) type IdHasher = fn(&str) -> [u8; HASH_LEN];

/// Whether a type is a record type or a link type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Record,
    Link,
}

/// A stored key that does not read back.
pub(crate) fn unreadable(what: &str) -> GraphError {
    GraphError::Storage(format!("a stored key does not read: {what}"))
}

fn text(bytes: &[u8]) -> Result<&str, GraphError> {
    std::str::from_utf8(bytes).map_err(|_| unreadable("an id that is not UTF-8"))
}

/// How keys are built for one design: the eight layouts above, with the id hash they use.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Layout {
    hash: IdHasher,
    /// The schema the design was opened with (interface 3): every type name and code a key holds is read from it.
    schema: &'static Schema,
}

impl Layout {
    /// The layout every design uses: the id hash is the first 8 bytes of its SHA-256.
    pub(crate) fn standard(schema: &'static Schema) -> Self {
        Layout {
            hash: crate::hash::id_hash,
            schema,
        }
    }

    /// The schema the design was opened with.
    pub(crate) fn schema(&self) -> &'static Schema {
        self.schema
    }

    /// The name of the type with this code: a key holds the code, a reader wants the name.
    pub(crate) fn type_name(&self, code: &[u8], kind: Kind) -> Result<&'static str, GraphError> {
        let code: [u8; CODE_LEN] = code.try_into().map_err(|_| unreadable("a type code"))?;
        let schema = self.schema;
        let name = match kind {
            Kind::Record => schema.record_type_coded(code),
            Kind::Link => schema.link_type_coded(code),
        };
        name.ok_or_else(|| unreadable("a type code this schema does not know"))
    }

    /// The code of a record type, or "type not known".
    pub(crate) fn record_code(&self, record_type: &str) -> Result<[u8; CODE_LEN], GraphError> {
        match (
            self.schema.record_type(record_type),
            self.schema.type_code(record_type),
        ) {
            (Some(_), Some(code)) => Ok(code.bytes()),
            _ => Err(GraphError::RecordTypeNotKnown(record_type.to_string())),
        }
    }

    /// The code of a link type, or "type not known".
    pub(crate) fn link_code(&self, link_type: &str) -> Result<[u8; CODE_LEN], GraphError> {
        match (
            self.schema.link_type(link_type),
            self.schema.type_code(link_type),
        ) {
            (Some(_), Some(code)) => Ok(code.bytes()),
            _ => Err(GraphError::LinkTypeNotKnown(link_type.to_string())),
        }
    }

    /// A layout with another id hash: for tests that force two ids onto one hash.
    #[cfg(test)]
    pub(crate) fn with_hasher(hash: IdHasher, schema: &'static Schema) -> Self {
        Layout { hash, schema }
    }

    fn hashed(&self, id: &str) -> Vec<u8> {
        let mut key = Vec::with_capacity(HASH_LEN + id.len() + 1 + CODE_LEN + 16);
        key.extend_from_slice(&(self.hash)(id));
        key.extend_from_slice(id.as_bytes());
        key
    }

    // ---- records -------------------------------------------------------------------------------------------

    pub(crate) fn record_key(&self, code: [u8; CODE_LEN], id: &str) -> Vec<u8> {
        let mut key = Vec::with_capacity(CODE_LEN + id.len());
        key.extend_from_slice(&code);
        key.extend_from_slice(id.as_bytes());
        key
    }

    pub(crate) fn records_prefix(&self, code: [u8; CODE_LEN]) -> Vec<u8> {
        code.to_vec()
    }

    /// A `records` key back to its type code and id.
    pub(crate) fn parse_record_key<'k>(
        &self,
        key: &'k [u8],
    ) -> Result<([u8; CODE_LEN], &'k str), GraphError> {
        if key.len() < CODE_LEN {
            return Err(unreadable("a record key shorter than a type code"));
        }
        let (code, id) = key.split_at(CODE_LEN);
        Ok((code.try_into().unwrap_or_default(), text(id)?))
    }

    // ---- which type has this id ----------------------------------------------------------------------------

    pub(crate) fn id_types_key(&self, id: &str, code: [u8; CODE_LEN]) -> Vec<u8> {
        let mut key = self.hashed(id);
        key.extend_from_slice(&code);
        key
    }

    /// Every `id_types` key of this id starts with this. So may another id's that shares the hash and begins with
    /// this id: [`Layout::parse_id_types_key`] tells them apart.
    pub(crate) fn id_types_prefix(&self, id: &str) -> Vec<u8> {
        self.hashed(id)
    }

    /// The type code of an `id_types` key found under [`Layout::id_types_prefix`]`(id)`, or `None` when the key is
    /// another id's: only this id's keys hold exactly one type code after the prefix.
    pub(crate) fn parse_id_types_key(&self, key: &[u8], id: &str) -> Option<[u8; CODE_LEN]> {
        let rest = key.get(HASH_LEN + id.len()..)?;
        rest.try_into().ok()
    }

    // ---- links ---------------------------------------------------------------------------------------------

    pub(crate) fn link_key(&self, code: [u8; CODE_LEN], from: &str, to: &str) -> Vec<u8> {
        let mut key = Vec::with_capacity(CODE_LEN + from.len() + 1 + to.len());
        key.extend_from_slice(&code);
        key.extend_from_slice(from.as_bytes());
        key.push(0);
        key.extend_from_slice(to.as_bytes());
        key
    }

    pub(crate) fn links_prefix(&self, code: [u8; CODE_LEN]) -> Vec<u8> {
        code.to_vec()
    }

    /// A `links` key back to its type code and both ends.
    pub(crate) fn parse_link_key<'k>(
        &self,
        key: &'k [u8],
    ) -> Result<([u8; CODE_LEN], &'k str, &'k str), GraphError> {
        if key.len() < CODE_LEN {
            return Err(unreadable("a link key shorter than a type code"));
        }
        let (code, ends) = key.split_at(CODE_LEN);
        let zero = ends
            .iter()
            .position(|b| *b == 0)
            .ok_or_else(|| unreadable("a link key with no zero byte"))?;
        Ok((
            code.try_into().unwrap_or_default(),
            text(&ends[..zero])?,
            text(&ends[zero + 1..])?,
        ))
    }

    /// A key of `links_out` (`end` is the from id, `other` the to id) or of `links_in` (`end` is the to id,
    /// `other` the from id).
    pub(crate) fn end_key(&self, end: &str, code: [u8; CODE_LEN], other: &str) -> Vec<u8> {
        let mut key = self.hashed(end);
        key.push(0);
        key.extend_from_slice(&code);
        key.extend_from_slice(other.as_bytes());
        key
    }

    /// Every `links_out` or `links_in` key of this end, narrowed to one link type when one is given: the type is
    /// narrowed by the key (interface 3).
    pub(crate) fn end_prefix(&self, end: &str, code: Option<[u8; CODE_LEN]>) -> Vec<u8> {
        let mut key = self.hashed(end);
        key.push(0);
        if let Some(code) = code {
            key.extend_from_slice(&code);
        }
        key
    }

    /// A `links_out` or `links_in` key found under [`Layout::end_prefix`]`(end, _)`, back to its link type code
    /// and the other end.
    pub(crate) fn parse_end_key<'k>(
        &self,
        key: &'k [u8],
        end: &str,
    ) -> Result<([u8; CODE_LEN], &'k str), GraphError> {
        let rest = key
            .get(HASH_LEN + end.len() + 1..)
            .filter(|rest| rest.len() >= CODE_LEN)
            .ok_or_else(|| unreadable("a link-end key too short for its end"))?;
        let (code, other) = rest.split_at(CODE_LEN);
        Ok((code.try_into().unwrap_or_default(), text(other)?))
    }

    // ---- the index -----------------------------------------------------------------------------------------

    /// Every `index` key of one type, property and value starts with this; the id follows. `None` when the
    /// value is of a kind that is not indexed.
    pub(crate) fn index_prefix(
        &self,
        code: [u8; CODE_LEN],
        property: &str,
        value: &Value,
    ) -> Option<Vec<u8>> {
        let encoded = encode_index_value(value)?;
        let mut key = Vec::with_capacity(CODE_LEN + property.len() + 1 + encoded.len());
        key.extend_from_slice(&code);
        key.extend_from_slice(property.as_bytes());
        key.push(0);
        key.extend_from_slice(&encoded);
        Some(key)
    }

    /// Where the records of a type whose property holds `value` are found, or why they cannot be asked for: a
    /// property the schema does not declare indexed, or a value of a kind the index does not hold.
    pub(crate) fn asked_index(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Vec<u8>, GraphError> {
        let code = self.record_code(record_type)?;
        let not_indexed = |why: &str| GraphError::NotIndexed {
            record_type: record_type.to_string(),
            property: property.to_string(),
            why: why.to_string(),
        };
        let declared = self.schema.indexed_properties(record_type);
        if !declared.is_some_and(|names| names.iter().any(|n| n == property)) {
            return Err(not_indexed("the schema does not declare it indexed"));
        }
        self.index_prefix(code, property, value).ok_or_else(|| {
            not_indexed("only text, whole-number and true-or-false values are indexed")
        })
    }

    pub(crate) fn index_key(
        &self,
        code: [u8; CODE_LEN],
        property: &str,
        value: &Value,
        id: &str,
    ) -> Option<Vec<u8>> {
        let mut key = self.index_prefix(code, property, value)?;
        key.extend_from_slice(id.as_bytes());
        Some(key)
    }

    /// The id of an `index` key found under a prefix of `prefix_len` bytes.
    pub(crate) fn parse_index_id<'k>(
        &self,
        key: &'k [u8],
        prefix_len: usize,
    ) -> Result<&'k str, GraphError> {
        text(
            key.get(prefix_len..)
                .ok_or_else(|| unreadable("an index key shorter than its prefix"))?,
        )
    }

    // ---- lists of changes ----------------------------------------------------------------------------------

    pub(crate) fn change_key(&self, commit: u64) -> [u8; 8] {
        commit.to_be_bytes()
    }

    pub(crate) fn parse_change_key(&self, key: &[u8]) -> Result<u64, GraphError> {
        let bytes: [u8; 8] = key
            .try_into()
            .map_err(|_| unreadable("a list of changes' key that is not 8 bytes"))?;
        Ok(u64::from_be_bytes(bytes))
    }
}

/// The value of an indexed property, written so that byte order is the value's order (interface 3, section 7:
/// text, whole-number and true-or-false values are indexed). A tag byte first, so values of different kinds never
/// meet: true-or-false, then whole numbers, then text.
///
/// - true or false: one byte;
/// - a whole number: 8 bytes, high byte first, with the sign bit turned over, so a number below zero sorts before
///   one above it;
/// - text: its bytes with each zero byte written as `00 FF`, ended by `00 01`, so it ends where it says and a
///   shorter text sorts before a longer one that starts with it.
pub(crate) fn encode_index_value(value: &Value) -> Option<Vec<u8>> {
    match value {
        Value::Bool(b) => Some(vec![0x01, u8::from(*b)]),
        Value::Int(n) => {
            let mut out = Vec::with_capacity(9);
            out.push(0x02);
            out.extend_from_slice(&((*n as u64) ^ (1u64 << 63)).to_be_bytes());
            Some(out)
        }
        Value::String(s) => {
            let mut out = Vec::with_capacity(s.len() + 3);
            out.push(0x03);
            for b in s.as_bytes() {
                if *b == 0 {
                    out.extend_from_slice(&[0x00, 0xFF]);
                } else {
                    out.push(*b);
                }
            }
            out.extend_from_slice(&[0x00, 0x01]);
            Some(out)
        }
        _ => None,
    }
}

/// Split the encoded value off the front of `bytes`: the value's encoding and what follows it.
#[cfg(test)]
pub(crate) fn split_index_value(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let len = match bytes.first()? {
        0x01 => 2,
        0x02 => 9,
        0x03 => {
            let mut i = 1;
            loop {
                match (bytes.get(i)?, bytes.get(i + 1)) {
                    (0x00, Some(0x01)) => break i + 2,
                    (0x00, Some(0xFF)) => i += 2,
                    (0x00, _) => return None,
                    _ => i += 1,
                }
            }
        }
        _ => return None,
    };
    (bytes.len() >= len).then(|| bytes.split_at(len))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small random source for the tests, so no crate is needed for it.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        /// An id: zero-free text of any length from 0 to 40, mixing ASCII and wider characters.
        fn id(&mut self) -> String {
            let len = (self.next() % 41) as usize;
            (0..len)
                .map(|_| match self.next() % 6 {
                    0 => 'é',
                    1 => '中',
                    2 => '\u{1F600}',
                    3 => ':',
                    _ => char::from(b'a' + (self.next() % 26) as u8),
                })
                .collect()
        }
    }

    fn colliding(_: &str) -> [u8; HASH_LEN] {
        [7; HASH_LEN]
    }

    #[test]
    fn every_key_reads_back_to_what_built_it_for_random_ids_and_colliding_hashes() {
        let schema = schema::the_schema();
        let record_code = schema.type_code("Requirement").unwrap().bytes();
        let link_code = schema.type_code("SATISFIES").unwrap().bytes();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for layout in [
            Layout::standard(schema),
            Layout::with_hasher(colliding, schema),
        ] {
            for _ in 0..500 {
                let a = rng.id();
                let b = rng.id();

                let key = layout.record_key(record_code, &a);
                assert_eq!(
                    layout.parse_record_key(&key).unwrap(),
                    (record_code, a.as_str())
                );

                let key = layout.id_types_key(&a, record_code);
                assert!(key.starts_with(&layout.id_types_prefix(&a)));
                assert_eq!(layout.parse_id_types_key(&key, &a), Some(record_code));

                let key = layout.link_key(link_code, &a, &b);
                assert_eq!(
                    layout.parse_link_key(&key).unwrap(),
                    (link_code, a.as_str(), b.as_str())
                );

                let key = layout.end_key(&a, link_code, &b);
                assert!(key.starts_with(&layout.end_prefix(&a, None)));
                assert!(key.starts_with(&layout.end_prefix(&a, Some(link_code))));
                assert_eq!(
                    layout.parse_end_key(&key, &a).unwrap(),
                    (link_code, b.as_str())
                );

                let value = Value::String(rng.id());
                let prefix = layout.index_prefix(record_code, "status", &value).unwrap();
                let key = layout.index_key(record_code, "status", &value, &a).unwrap();
                assert_eq!(layout.parse_index_id(&key, prefix.len()).unwrap(), a);
                let after_name = &key[CODE_LEN + "status".len() + 1..];
                let (encoded, id) = split_index_value(after_name).unwrap();
                assert_eq!(encoded, encode_index_value(&value).unwrap().as_slice());
                assert_eq!(id, a.as_bytes());

                let n = rng.next();
                assert_eq!(layout.parse_change_key(&layout.change_key(n)).unwrap(), n);
            }
        }
    }

    #[test]
    fn with_one_hash_two_ids_that_start_alike_keep_apart() {
        let layout = Layout::with_hasher(colliding, schema::the_schema());
        let code = schema::the_schema()
            .type_code("Requirement")
            .unwrap()
            .bytes();
        // "ab" + 8 bytes would be "ab"'s key; "abc..." is another id's, under the same prefix.
        let short = layout.id_types_key("ab", code);
        let long = layout.id_types_key("abcdefghij", code);
        assert!(long.starts_with(&layout.id_types_prefix("ab")));
        assert_eq!(layout.parse_id_types_key(&short, "ab"), Some(code));
        assert_eq!(layout.parse_id_types_key(&long, "ab"), None);
        // A link end is ended by a zero byte, so "ab"'s links are never "abc"'s.
        let other = layout.end_key("abc", code, "x");
        assert!(!other.starts_with(&layout.end_prefix("ab", None)));
    }

    #[test]
    fn the_order_of_index_keys_follows_the_order_of_the_values() {
        let numbers = [
            i64::MIN,
            -1_000_000,
            -2,
            -1,
            0,
            1,
            2,
            255,
            256,
            1_000_000,
            i64::MAX,
        ];
        let encoded: Vec<Vec<u8>> = numbers
            .iter()
            .map(|n| encode_index_value(&Value::Int(*n)).unwrap())
            .collect();
        assert!(encoded.windows(2).all(|w| w[0] < w[1]));

        let texts = ["", "a", "a\u{0}", "a\u{0}b", "ab", "b", "é"];
        let encoded: Vec<Vec<u8>> = texts
            .iter()
            .map(|t| encode_index_value(&Value::from(*t)).unwrap())
            .collect();
        assert!(encoded.windows(2).all(|w| w[0] < w[1]));

        assert!(
            encode_index_value(&Value::Bool(false)).unwrap()
                < encode_index_value(&Value::Bool(true)).unwrap()
        );
        assert_eq!(encode_index_value(&Value::Float(1.0)), None);
        assert_eq!(encode_index_value(&Value::Null), None);
        assert_eq!(encode_index_value(&Value::List(vec![])), None);
    }

    #[test]
    fn the_key_spaces_are_the_eight_of_the_design() {
        let names: Vec<String> = key_spaces()
            .iter()
            .map(|space| space.name().to_string())
            .collect();
        assert_eq!(
            names,
            [
                "meta",
                "records",
                "id_types",
                "links",
                "links_out",
                "links_in",
                "index",
                "changes"
            ]
        );
    }
}
