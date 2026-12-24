// From reflow2 0.105.0 crates/reflow2-core/src/foundation/core/value.rs, with a map's names sorted (choice S4).
//! The value of a property.
//!
//! Every property of a record or a link is a [`Value`], checked against its
//! [`PropertyDef`](crate::PropertyDef) when it is written. `graph` hands values
//! on as part of a record, so a module that may use `graph` and not `schema`
//! still reads them (interface 2, section 3).
//!
//! **One change from reflow2 (choice S4):** a map value keeps its names in
//! sorted order, and so does the set of a record's properties
//! ([`Properties`]). reflow2 kept both in a hash map, so the order changed from
//! one write to the next; sorted, the same record always stores and exports as
//! the same bytes, which the export's content hash relies on.

use std::collections::{BTreeMap, btree_map};
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use serde::de::{self, MapAccess, SeqAccess, Unexpected, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The properties of one record or link: each name and its value, in sorted
/// order of the names (choice S4). Stored by `graph` as one MessagePack map.
///
/// It is read and changed as the `BTreeMap` it holds. A copy shares the map
/// and is as cheap as a number; the map is copied when one of the two is
/// changed. `graph` can so answer a record it holds in memory again and again
/// without copying its words (2026-12-23).
#[derive(Clone, Default)]
pub struct Properties(Option<Arc<BTreeMap<String, Value>>>);

/// What properties with no name in them are read as.
static NONE: BTreeMap<String, Value> = BTreeMap::new();

impl Properties {
    /// No properties.
    pub const fn new() -> Self {
        Properties(None)
    }
}

impl Deref for Properties {
    type Target = BTreeMap<String, Value>;

    fn deref(&self) -> &Self::Target {
        self.0.as_deref().unwrap_or(&NONE)
    }
}

impl DerefMut for Properties {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(self.0.get_or_insert_default())
    }
}

impl fmt::Debug for Properties {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

// By what they hold, never by whether they share it: a number that is not a
// number is not equal to itself, here as in the map.
impl PartialEq for Properties {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl From<BTreeMap<String, Value>> for Properties {
    fn from(map: BTreeMap<String, Value>) -> Self {
        Properties((!map.is_empty()).then(|| Arc::new(map)))
    }
}

impl From<Properties> for BTreeMap<String, Value> {
    fn from(properties: Properties) -> Self {
        properties.0.map(Arc::unwrap_or_clone).unwrap_or_default()
    }
}

impl FromIterator<(String, Value)> for Properties {
    fn from_iter<I: IntoIterator<Item = (String, Value)>>(named: I) -> Self {
        BTreeMap::from_iter(named).into()
    }
}

impl<const N: usize> From<[(String, Value); N]> for Properties {
    fn from(named: [(String, Value); N]) -> Self {
        BTreeMap::from(named).into()
    }
}

impl IntoIterator for Properties {
    type Item = (String, Value);
    type IntoIter = btree_map::IntoIter<String, Value>;

    fn into_iter(self) -> Self::IntoIter {
        BTreeMap::from(self).into_iter()
    }
}

impl<'a> IntoIterator for &'a Properties {
    type Item = (&'a String, &'a Value);
    type IntoIter = btree_map::Iter<'a, String, Value>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Serialize for Properties {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Properties {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        BTreeMap::deserialize(deserializer).map(Properties::from)
    }
}

/// The value of a property: nothing, true or false, a whole number, a number,
/// text, a list of values, or a map from names to values.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<Value>),
    /// Names to values, in sorted order of the names (choice S4).
    Map(BTreeMap<String, Value>),
}

// Read by hand, and not by serde's derived reading of an enum whose variants carry no tag (build 5, step 11). The
// derived reading keeps a copy of each value, tries the variants in turn and writes the words of an error for each
// one that does not fit, so a text value paid for two errors before it was read as text. Every property of every
// record and link a check reads comes through here: measured on a design of the everyday size, about half the
// time of `detect_gaps` and `loop_status` went on those errors. What is read is what the derived reading gave, input
// for input, which `tests/decoding_a_value.rs` holds beside the cost:
//
// - a whole number that fits is `Int`; an unsigned one too large for it is `Float`, as the derived reading gave by
//   falling through to the next variant;
// - bytes that are text are `String`, and other bytes are refused;
// - a map's names are text, and a name given twice keeps its last value. A name the input gives as a number is
//   refused, also where the input's own format would have turned it into text (YAML's does).
impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AnyValue;

        impl<'de> Visitor<'de> for AnyValue {
            type Value = Value;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "nothing, true or false, a number, text, a list, or a map with text for names",
                )
            }

            fn visit_unit<E>(self) -> Result<Value, E> {
                Ok(Value::Null)
            }

            fn visit_none<E>(self) -> Result<Value, E> {
                Ok(Value::Null)
            }

            fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
                Ok(Value::Bool(v))
            }

            fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
                Ok(Value::Int(v))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
                Ok(i64::try_from(v).map_or(Value::Float(v as f64), Value::Int))
            }

            fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
                Ok(Value::Float(v))
            }

            fn visit_char<E: de::Error>(self, v: char) -> Result<Value, E> {
                Err(E::invalid_type(Unexpected::Char(v), &self))
            }

            fn visit_str<E>(self, v: &str) -> Result<Value, E> {
                Ok(Value::String(v.to_string()))
            }

            fn visit_string<E>(self, v: String) -> Result<Value, E> {
                Ok(Value::String(v))
            }

            fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<Value, E> {
                match std::str::from_utf8(v) {
                    Ok(text) => Ok(Value::String(text.to_string())),
                    Err(_) => Err(E::invalid_value(Unexpected::Bytes(v), &self)),
                }
            }

            fn visit_byte_buf<E: de::Error>(self, v: Vec<u8>) -> Result<Value, E> {
                match String::from_utf8(v) {
                    Ok(text) => Ok(Value::String(text)),
                    Err(e) => Err(E::invalid_value(Unexpected::Bytes(e.as_bytes()), &self)),
                }
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
                // No more room is set aside than a small list needs, whatever length the input claims.
                let mut list = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(1024));
                while let Some(item) = seq.next_element()? {
                    list.push(item);
                }
                Ok(Value::List(list))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
                let mut named = BTreeMap::new();
                while let Some((Name(name), value)) = map.next_entry::<Name, Value>()? {
                    named.insert(name, value);
                }
                Ok(Value::Map(named))
            }
        }

        deserializer.deserialize_any(AnyValue)
    }
}

/// A name in a map value: text as the input gives it, and nothing the input gives as another kind of value.
struct Name(String);

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AnyName;

        impl Visitor<'_> for AnyName {
            type Value = Name;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("text for a name")
            }

            fn visit_char<E: de::Error>(self, v: char) -> Result<Name, E> {
                Err(E::invalid_type(Unexpected::Char(v), &self))
            }

            fn visit_str<E>(self, v: &str) -> Result<Name, E> {
                Ok(Name(v.to_string()))
            }

            fn visit_string<E>(self, v: String) -> Result<Name, E> {
                Ok(Name(v))
            }

            fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<Name, E> {
                match std::str::from_utf8(v) {
                    Ok(text) => Ok(Name(text.to_string())),
                    Err(_) => Err(E::invalid_value(Unexpected::Bytes(v), &self)),
                }
            }

            fn visit_byte_buf<E: de::Error>(self, v: Vec<u8>) -> Result<Name, E> {
                match String::from_utf8(v) {
                    Ok(text) => Ok(Name(text)),
                    Err(e) => Err(E::invalid_value(Unexpected::Bytes(e.as_bytes()), &self)),
                }
            }
        }

        deserializer.deserialize_any(AnyName)
    }
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Float(f) => Some(*f),
            Value::Int(n) => Some(*n as f64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// The name of the value's kind, as a refusal words it.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::String(_) => "string",
            Value::List(_) => "list",
            Value::Map(_) => "map",
        }
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(s)
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Value::Int(n)
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Value::Float(f)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}

/// Builds a [`Properties`] map: `props!{"name" => "Auth", "priority" => "high"}`.
#[macro_export]
macro_rules! props {
    ($($key:expr => $val:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut map = $crate::Properties::new();
        $(map.insert($key.to_string(), $crate::Value::from($val));)*
        map
    }};
}
