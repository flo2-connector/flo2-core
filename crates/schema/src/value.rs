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

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The properties of one record or link: each name and its value, in sorted
/// order of the names (choice S4). Stored by `graph` as one MessagePack map.
pub type Properties = BTreeMap<String, Value>;

/// The value of a property: nothing, true or false, a whole number, a number,
/// text, a list of values, or a map from names to values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
