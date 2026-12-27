// From reflow2 0.105.0 crates/reflow2-core/src/foundation/core/schema.rs (the types) and src/schema.rs (read once per process).
//! `schema`: the record types and link types, and the check of one record or
//! link against them.
//!
//! It keeps [interface 2](../../../docs/interfaces/02-schema.md) as detailed
//! design 2 says. It says what the 28 record types and 71 link types are,
//! checks one record or link against them, and does the work for
//! `describe_schema`. It also holds the value of a property ([`Value`]) and the
//! calendar arithmetic beside it ([`dates`]), which `graph` hands on as part of
//! a record. It reads no design and uses no module.
//!
//! The 11 schema files are built into the program and read once, the first
//! time [`the_schema`] (or [`try_the_schema`]) is called, which `host` does
//! before anything else. Every later call gets the same copy, with no lock: the
//! schema never changes while the program runs.

mod check;
pub mod dates;
mod describe;
mod fnv;
pub mod hints;
mod load;
pub mod names;
mod said_otherwise;
mod value;

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

pub use describe::{
    EndMatch, LinkQuery, LinkTypeMatch, LinkTypeSpec, NotKnown, PropertySpec, RecordTypeDetail,
    RecordTypeSpec, TermHome, Vocabulary,
};
pub use fnv::fnv1a;
pub use said_otherwise::reflow2s_words;
pub use value::{Properties, Value};

// =============================================================================
// The one schema of the program
// =============================================================================

/// The schema, read from the built-in files the first time it is asked for.
///
/// The `Result` is kept rather than only the schema, so a broken file fails
/// the same way on the first call and on every call after it.
static THE_SCHEMA: LazyLock<Result<Schema, LoadError>> =
    LazyLock::new(|| load::newest(load::VERSIONS, TypeCode::of_name));

/// The one schema of the program.
///
/// # Panics
///
/// If the built-in files do not read, or disagree with each other, or two
/// types' codes collide: the program does not start (interface 2, section 5).
/// `host` calls [`try_the_schema`] first to say why, so this panic is reached
/// only by a program that ignored that answer.
pub fn the_schema() -> &'static Schema {
    match try_the_schema() {
        Ok(schema) => schema,
        Err(fault) => panic!("the built-in schema files do not make a schema: {fault}"),
    }
}

/// The one schema of the program, or why the built-in files do not make one.
/// `host` calls this before anything else and does not start on an `Err`.
pub fn try_the_schema() -> Result<&'static Schema, &'static LoadError> {
    THE_SCHEMA.as_ref()
}

/// Why the built-in schema files do not make a schema. Either is a fault in
/// the build, never in a design, and the program does not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// A file does not read as a schema, or the files disagree with each other
    /// (a link type names a record type that does not exist).
    Files {
        /// The file, as `core.yaml`.
        file: String,
        /// What is wrong, in words.
        what: String,
    },
    /// Two types' codes collide (choice S3).
    CodesCollide { first: String, second: String },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Files { file, what } => write!(f, "{file}: {what}"),
            LoadError::CodesCollide { first, second } => write!(
                f,
                "the types {first} and {second} have the same 8-byte code; \
                 the program cannot tell them apart in a key"
            ),
        }
    }
}

impl std::error::Error for LoadError {}

// =============================================================================
// The schema and its types
// =============================================================================

/// The whole schema: its name and version, every record type and link type,
/// and the lookup tables made when it was read. Built once, never changed.
#[derive(Debug, Clone)]
pub struct Schema {
    name: String,
    version: u32,
    /// Every version of the schema the program knows, oldest first; this one is the last.
    versions_known: Vec<u32>,
    record_types: BTreeMap<String, RecordType>,
    link_types: BTreeMap<String, LinkType>,
    /// The extraction settings the files carry: kept as data, offered by no
    /// ask (choice S6).
    #[allow(dead_code)]
    extraction_modes: BTreeMap<String, ExtractionMode>,
    paired: Vec<PairedLink>,
    fulltext_mark: String,
    codes: BTreeMap<String, TypeCode>,
    /// Each code back to its type's name, and whether that type is a record type: made once, when the schema is read.
    coded: HashMap<[u8; TypeCode::LEN], (String, bool)>,
}

impl Schema {
    /// The schema's name, read from the files.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The schema's version number, read from the files.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Every version of the schema the program knows, oldest first: this one is the last. A design is opened only
    /// when the version it says it is written under is among them.
    pub fn versions_known(&self) -> &[u32] {
        &self.versions_known
    }

    /// The record types' names, sorted.
    pub fn record_types(&self) -> impl ExactSizeIterator<Item = &str> + '_ {
        self.record_types.keys().map(String::as_str)
    }

    /// The link types' names, sorted.
    pub fn link_types(&self) -> impl ExactSizeIterator<Item = &str> + '_ {
        self.link_types.keys().map(String::as_str)
    }

    /// One record type's definition, or `None`: not known (rule 5).
    pub fn record_type(&self, name: &str) -> Option<&RecordType> {
        self.record_types.get(name)
    }

    /// One link type's definition, or `None`: not known (rule 5).
    pub fn link_type(&self, name: &str) -> Option<&LinkType> {
        self.link_types.get(name)
    }

    /// The names of a record type's indexed properties, sorted; `None` when
    /// the type is not known.
    pub fn indexed_properties(&self, record_type: &str) -> Option<&[String]> {
        self.record_type(record_type)
            .map(|t| t.tables.indexed.as_slice())
    }

    /// The names of a record type's full-text properties, sorted; `None` when
    /// the type is not known.
    pub fn fulltext_properties(&self, record_type: &str) -> Option<&[String]> {
        self.record_type(record_type)
            .map(|t| t.tables.fulltext.as_slice())
    }

    /// A short text that changes whenever any full-text property is added or
    /// dropped: `sha256:` and the hash of every `Type.property` search reads,
    /// as reflow2 0.105.0 makes it. An index built under another mark is out of
    /// date.
    pub fn fulltext_mark(&self) -> &str {
        &self.fulltext_mark
    }

    /// Every case where a property and a link are two copies of one relation,
    /// sorted by record type and then property. The property always rules; the
    /// link is its copy.
    pub fn paired_links(&self) -> &[PairedLink] {
        &self.paired
    }

    /// The 8-byte code of a record or link type, or `None`: not known.
    /// Made from the name alone, so it is the same in every design and every
    /// build (rule 6).
    pub fn type_code(&self, name: &str) -> Option<TypeCode> {
        self.codes.get(name).copied()
    }

    /// The record type with this code, or `None`: no record type has it. [`Schema::type_code`] the other way
    /// round, so a module that reads a code out of a key gets the name back without a table of its own.
    pub fn record_type_coded(&self, code: [u8; TypeCode::LEN]) -> Option<&str> {
        match self.coded.get(&code) {
            Some((name, true)) => Some(name),
            _ => None,
        }
    }

    /// The link type with this code, or `None`: no link type has it.
    pub fn link_type_coded(&self, code: [u8; TypeCode::LEN]) -> Option<&str> {
        match self.coded.get(&code) {
            Some((name, false)) => Some(name),
            _ => None,
        }
    }
}

/// A short fixed-length code for each record and link type (choice S3): the
/// first 8 bytes of the SHA-256 of the type's name, as UTF-8.
///
/// It is made from the name alone, so it is the same in every design and
/// every build, needs no table kept in a design, and does not change when a
/// later schema adds a type. The program does not start if two types' codes
/// collide. Whether and how `graph` puts it in a key is `graph`'s design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeCode([u8; 8]);

impl TypeCode {
    /// The code's length in bytes.
    pub const LEN: usize = 8;

    /// The code's bytes.
    pub fn bytes(self) -> [u8; 8] {
        self.0
    }

    /// The code of a name. Private: only a declared type has a code, through
    /// [`Schema::type_code`].
    fn of_name(name: &str) -> TypeCode {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(name.as_bytes());
        let mut code = [0u8; 8];
        code.copy_from_slice(&digest[..8]);
        TypeCode(code)
    }
}

impl fmt::Display for TypeCode {
    /// The code as 16 lowercase hex digits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for b in self.0 {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

/// One record type's definition.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordType {
    /// Its properties, by name.
    pub properties: BTreeMap<String, PropertyDef>,
    /// What the type is, in words: when to use it. (The files call it
    /// `extraction_hint`.)
    #[serde(default, rename = "extraction_hint")]
    pub hint: Option<String>,
    /// The notes that tell this type from the ones it is confused with.
    #[serde(default)]
    pub discrimination: Option<Discrimination>,
    /// The names other fields use for this type.
    #[serde(default)]
    pub also_called: AlsoCalled,
    /// Kept as data, offered by no ask (choice S6).
    #[serde(default)]
    #[allow(dead_code)]
    embedding_field: Option<String>,
    /// Kept as data, offered by no ask (choice S6).
    #[serde(default)]
    #[allow(dead_code)]
    resolution: Option<ResolutionConfig>,
    #[serde(skip)]
    tables: TypeTables,
}

/// One link type's definition.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkType {
    /// The record types allowed at the start of the link; `*` is any.
    pub from: Ends,
    /// The record types allowed at the end of the link; `*` is any.
    pub to: Ends,
    /// Its properties, by name.
    #[serde(default)]
    pub properties: BTreeMap<String, PropertyDef>,
    /// What the link asserts, in words. (The files call it `extraction_hint`.)
    #[serde(default, rename = "extraction_hint")]
    pub hint: Option<String>,
    /// The family of reasoning the link belongs to (`causal`, `risk`, …), when
    /// it is one.
    #[serde(default)]
    pub inference_category: Option<String>,
    /// Kept as data, offered by no ask (choice S6).
    #[serde(default)]
    #[allow(dead_code)]
    pass_1_extractable: bool,
    /// The relation cannot hold from a record to itself: such a link is
    /// refused.
    #[serde(default)]
    pub irreflexive: bool,
    /// Where an end is `*` on purpose, the pairs the link is meant for.
    /// Advisory: it never changes what the link accepts.
    #[serde(default)]
    pub deliberately_open: Option<DeliberateOpenness>,
    /// How the link is read, in primitive terms. Advisory: it never changes
    /// what the link accepts.
    #[serde(default)]
    pub reading: Option<LinkReading>,
    /// The names other fields use for this relation.
    #[serde(default)]
    pub also_called: AlsoCalled,
    #[serde(skip)]
    tables: TypeTables,
}

/// The lookups made for one type when the schema is read, so no check or ask
/// walks the definition.
#[derive(Debug, Clone, Default)]
struct TypeTables {
    /// The required properties, sorted.
    required: Vec<String>,
    /// The properties that declare a default, with it, sorted by name.
    defaults: Vec<(String, Value)>,
    /// The indexed properties, sorted.
    indexed: Vec<String>,
    /// The full-text properties, sorted.
    fulltext: Vec<String>,
}

/// One property of a record type or link type.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropertyDef {
    /// The kind of value it holds. (The files call it `type`.)
    #[serde(rename = "type")]
    pub kind: ValueKind,
    #[serde(default)]
    pub required: bool,
    /// Kept in the exact-match index.
    #[serde(default)]
    pub indexed: bool,
    /// Its text is kept in the full-text index. Only text properties may be.
    #[serde(default)]
    pub fulltext: bool,
    /// Allowed to be empty (null) even when required.
    #[serde(default)]
    pub nullable: bool,
    /// The value it takes when a write leaves it out.
    #[serde(default)]
    pub default: Option<Value>,
    /// For a fixed list: the values allowed.
    #[serde(default)]
    pub values: Option<Vec<String>>,
    /// For a number: `[min, max]`.
    #[serde(default)]
    pub range: Option<(f64, f64)>,
    #[serde(default)]
    pub description: Option<String>,
    /// Its value is the id of another record, which must exist. Declared here;
    /// kept by `graph`, which can look a record up.
    #[serde(default)]
    pub node_ref: bool,
    /// The property and a link are two copies of one relation, and this
    /// property rules.
    #[serde(default)]
    pub twin_of: Option<TwinOf>,
}

/// The kind of value a property holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ValueKind {
    /// Text.
    #[default]
    String,
    /// A whole number.
    Int,
    /// A number.
    Float,
    /// True or false.
    Bool,
    /// A date and time, held as text.
    Datetime,
    /// One of a fixed list of text values.
    Enum,
    /// A list of text.
    #[serde(rename = "list:string")]
    ListString,
}

impl ValueKind {
    /// The kind's name as reflow2's refusals word it (`String`, `ListString`).
    pub fn name(self) -> &'static str {
        match self {
            ValueKind::String => "String",
            ValueKind::Int => "Int",
            ValueKind::Float => "Float",
            ValueKind::Bool => "Bool",
            ValueKind::Datetime => "Datetime",
            ValueKind::Enum => "Enum",
            ValueKind::ListString => "ListString",
        }
    }
}

/// The record types allowed at one end of a link: one, a list, or `*` (any).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Ends {
    Single(String),
    Multiple(Vec<String>),
}

impl Ends {
    /// The mark for "any record type".
    pub const WILDCARD: &str = "*";

    /// Whether a record of this type may stand at this end.
    pub fn accepts(&self, record_type: &str) -> bool {
        match self {
            Ends::Single(t) => t == Self::WILDCARD || t == record_type,
            Ends::Multiple(types) => types
                .iter()
                .any(|t| t == Self::WILDCARD || t == record_type),
        }
    }

    /// The names written at this end, as the files write them.
    pub fn names(&self) -> &[String] {
        match self {
            Ends::Single(t) => std::slice::from_ref(t),
            Ends::Multiple(ts) => ts,
        }
    }
}

impl Default for Ends {
    fn default() -> Self {
        Ends::Single(Self::WILDCARD.to_string())
    }
}

/// The link a [`PropertyDef::twin_of`] property is the authority for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwinOf {
    /// The link type that is the property's copy.
    pub edge: String,
    /// Which end of that link the property names.
    pub names: TwinEnd,
    /// The sibling property holding the named record's type, where the record
    /// carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_property: Option<String>,
    /// The property may go on naming a record that no longer exists.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outlives_target: bool,
    /// What a link of this type becomes when it joins this record to anything
    /// other than the record the property names; when unset, a stray link is
    /// removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strays_become: Option<String>,
}

/// Which end of a [`TwinOf`] link the property names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TwinEnd {
    /// The link runs from the named record to the record carrying the property.
    #[default]
    Source,
    /// The link runs from the record carrying the property to the named record.
    Target,
}

/// One case where a property and a link are two copies of one relation. The
/// property rules; the link is its copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PairedLink {
    /// The record type that carries the property.
    #[serde(rename = "node_type")]
    pub record_type: String,
    /// The property that rules.
    pub property: String,
    /// The link that copies it.
    #[serde(flatten)]
    pub twin: TwinOf,
}

/// A field's own words for one type, by field: `mathematics` → `lemma`, …
pub(crate) type AlsoCalled = BTreeMap<String, Vec<FieldTerm>>;

/// One word a field uses for what a type holds, and what that mapping means.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldTerm {
    /// The field's word, as the field writes it.
    pub term: String,
    /// What the mapping means, and what it does not.
    pub means: String,
}

/// The fields an `also_called` may name.
// Not read in flo2-core yet: kept from reflow2, where its own tests of the schema files read it.
#[allow(dead_code)]
pub(crate) const TERM_FIELDS: [&str; 4] = ["mathematics", "argument", "law", "science"];

/// What tells a record type apart from the one it is confused with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discrimination {
    /// The words a person says that route here.
    #[serde(default)]
    pub cues: Vec<String>,
    /// The types this is confused with, and why they differ.
    #[serde(default)]
    pub confused_with: Vec<ConfusedWith>,
    /// One sentence that looks like this type and is not, with where it belongs.
    #[serde(default)]
    pub counter_example: Option<String>,
}

/// One neighbouring type, and the sentence that separates them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfusedWith {
    /// The neighbouring record type's name.
    #[serde(rename = "type")]
    pub record_type: String,
    /// What decides between them, in one sentence.
    pub why: String,
}

/// Where an end of a link is `*` on purpose: the types the link is meant for.
/// An empty side is genuinely any.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliberateOpenness {
    #[serde(default)]
    pub from: Vec<String>,
    #[serde(default)]
    pub to: Vec<String>,
}

impl DeliberateOpenness {
    /// Does this declaration say the link is for this pair?
    pub fn covers(&self, from_type: &str, to_type: &str) -> bool {
        let ok = |declared: &Vec<String>, ty: &str| {
            declared.is_empty() || declared.iter().any(|d| d == ty)
        };
        ok(&self.from, from_type) && ok(&self.to, to_type)
    }
}

/// One reading of one relation: the primitive it is an instance of, or the
/// composition of primitives it stands for, with the operators on it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    /// `primitive`, `composite` or `leftover`.
    pub form: String,
    /// The primitive relation, when `form` is `primitive`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primitive: Option<String>,
    /// A narrower kind within the primitive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub: Option<String>,
    /// The formula, when `form` is `composite`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition: Option<String>,
    /// Every primitive the composition uses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    /// Sign, where the relation has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polarity: Option<String>,
    /// Possibility, where the relation has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modality: Option<String>,
    /// The frame a part-of, located-at, during or before holds in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// The declared direction runs against the primitive's own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inverse: bool,
    /// The relation is asserted NOT to hold.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub negated: bool,
    /// Why no reading fits, or a short caveat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Reading {
    /// Does this reading assert `primitive`, as its one primitive or as a
    /// component of its composition? A negated reading asserts nothing.
    pub fn uses(&self, primitive: &str) -> bool {
        !self.negated
            && (self.primitive.as_deref() == Some(primitive)
                || self.components.iter().any(|c| c == primitive))
    }

    /// The primitives the composition itself writes: every word of
    /// [`RELATION_PRIMITIVES`] that appears in it as a whole token (letters,
    /// digits, `_` and `-`), in vocabulary order. Empty with no composition.
    // Not read in flo2-core yet: kept from reflow2, where its own tests of the schema files read it.
    #[allow(dead_code)]
    pub(crate) fn composition_primitives(&self) -> Vec<&'static str> {
        let Some(text) = self.composition.as_deref() else {
            return Vec::new();
        };
        let is_tok = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        let mut words = std::collections::BTreeSet::new();
        let mut cur = String::new();
        for ch in text.chars().chain(std::iter::once(' ')) {
            if is_tok(ch) {
                cur.push(ch);
            } else if !cur.is_empty() {
                words.insert(std::mem::take(&mut cur));
            }
        }
        RELATION_PRIMITIVES
            .iter()
            .copied()
            .filter(|p| words.contains(*p))
            .collect()
    }

    /// The reading in one short line: `part-of⁻¹`, `causes(-)`, `about ∧ norm`.
    pub fn summary(&self) -> String {
        let mut s = String::new();
        if self.negated {
            s.push('¬');
        }
        match self.form.as_str() {
            "primitive" => {
                s.push_str(self.primitive.as_deref().unwrap_or_default());
                if self.inverse {
                    s.push_str("⁻¹");
                }
                if let Some(p) = &self.polarity {
                    s.push_str(&format!("({p})"));
                }
                if let Some(sub) = &self.sub {
                    s.push_str(&format!(" · {sub}"));
                }
            }
            "composite" => s.push_str(&self.components.join(" ∧ ")),
            other => s.push_str(other),
        }
        s
    }
}

/// How a link type is read: the reading it is named for, the modifier kind of
/// each property, and, where one type is several relations told apart by a
/// property value, the reading each value selects.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkReading {
    /// The reading a link carries when no split applies.
    #[serde(flatten)]
    pub reading: Reading,
    /// Every property the link declares, and the modifier kind it is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub modifiers: BTreeMap<String, String>,
    /// The readings selected by a property value on each link, applied in
    /// order; a later split that matches replaces what an earlier one gave.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splits: Vec<ReadingSplit>,
    /// Who says so: `classified` or `reviewed`.
    pub basis: String,
}

impl LinkReading {
    /// Does the reading the type is named for use `primitive`? For a type with
    /// splits, use [`LinkReading::resolve`] to read one link.
    pub fn uses(&self, primitive: &str) -> bool {
        self.reading.uses(primitive)
    }

    /// The reading in one short line, naming the properties that split it:
    /// `causes(+) | by basis, validation_status`.
    pub fn summary(&self) -> String {
        let base = self.reading.summary();
        if self.splits.is_empty() {
            return base;
        }
        let by: Vec<&str> = self.splits.iter().map(|s| s.property.as_str()).collect();
        format!("{base} | by {}", by.join(", "))
    }

    /// The reading(s) one link carries. `value_of` returns that link's
    /// value(s) for a property: the value it holds, its default when it holds
    /// none, and one entry per item of a list.
    pub fn resolve(&self, value_of: impl Fn(&str) -> Vec<String>) -> Vec<Reading> {
        let mut current = vec![self.reading.clone()];
        for split in &self.splits {
            let hits: Vec<Reading> = value_of(&split.property)
                .iter()
                .filter_map(|v| split.values.get(v).cloned())
                .collect();
            if !hits.is_empty() {
                current = hits;
            }
        }
        current
    }
}

/// One property whose value selects which relation a link is.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadingSplit {
    /// The link property whose value decides.
    pub property: String,
    /// The reading each value selects; a value not listed leaves it as it was.
    pub values: BTreeMap<String, Reading>,
    /// What a reader should know about the split.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The primitive relations a reading may name.
// Not read in flo2-core yet: kept from reflow2, where its own tests of the schema files read it.
#[allow(dead_code)]
pub(crate) const RELATION_PRIMITIVES: [&str; 16] = [
    "about",
    "before",
    "becomes",
    "causes",
    "compares",
    "controls",
    "during",
    "flows-to",
    "instance-of",
    "located-at",
    "measures",
    "norm",
    "part-of",
    "same-as",
    "source-of",
    "stance",
];

/// What a property of a link can be, as a qualifier of the relation.
// Not read in flo2-core yet: kept from reflow2, where its own tests of the schema files read it.
#[allow(dead_code)]
pub(crate) const MODIFIER_KINDS: [&str; 18] = [
    "confidence",
    "evidence",
    "identity",
    "lag",
    "lifecycle",
    "location",
    "mechanism",
    "modality",
    "other",
    "perspective",
    "polarity",
    "provenance",
    "quantity",
    "role",
    "statistics",
    "strength",
    "subtype",
    "time",
];

/// The forms a reading takes.
// Not read in flo2-core yet: kept from reflow2, where its own tests of the schema files read it.
#[allow(dead_code)]
pub(crate) const READING_FORMS: [&str; 3] = ["primitive", "composite", "leftover"];

/// Who says a reading is right.
// Not read in flo2-core yet: kept from reflow2, where its own tests of the schema files read it.
#[allow(dead_code)]
pub(crate) const READING_BASES: [&str; 2] = ["classified", "reviewed"];

// -----------------------------------------------------------------------------
// The matching and extraction settings: read and kept as data, offered by no
// ask (choice S6). Typed, so a file that misspells one fails to read, as in
// reflow2.
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum ResolutionStrategy {
    #[default]
    FuzzyThenVector,
    Exact,
    FuzzyOnly,
    VectorOnly,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ResolutionConfig {
    strategy: ResolutionStrategy,
    #[serde(default = "default_fuzzy_threshold")]
    fuzzy_threshold: u32,
    #[serde(default = "default_vector_threshold")]
    vector_threshold: f64,
    #[serde(default = "default_auto_merge")]
    auto_merge_threshold: u32,
}

fn default_fuzzy_threshold() -> u32 {
    70
}
fn default_vector_threshold() -> f64 {
    0.85
}
fn default_auto_merge() -> u32 {
    90
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ExtractionMode {
    include: ExtractionInclude,
    #[serde(default = "default_max_tokens")]
    max_tokens: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum ExtractionInclude {
    All(String),
    Specific(Vec<String>),
}

fn default_max_tokens() -> u32 {
    4096
}

// =============================================================================
// What a check answers
// =============================================================================

/// Whether a type is a record type or a link type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeKind {
    Record,
    Link,
}

/// One end of a link, as [`Schema::check_link`] is given it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct End<'a> {
    /// The type of the record at this end.
    pub record_type: &'a str,
    /// The record's id: what tells a link from a record to itself.
    pub id: &'a str,
}

/// What a check answers: every refusal in the fixed order, the properties the
/// type does not declare, and the properties with each missing one that has a
/// default filled in.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckReport {
    /// Every refusal, in the fixed order. Empty means the write may go ahead.
    pub refusals: Vec<Refusal>,
    /// The names of the properties the type does not declare, sorted. Never a
    /// refusal: they are accepted and kept.
    pub undeclared: Vec<String>,
    /// The properties as given, with each missing one that has a default
    /// filled in. What is stored carries the defaults.
    pub properties: Properties,
}

impl CheckReport {
    /// No refusal: the write may go ahead.
    pub fn is_accepted(&self) -> bool {
        self.refusals.is_empty()
    }

    /// The refusal a write is refused with: the first, in the fixed order.
    pub fn first_refusal(&self) -> Option<&Refusal> {
        self.refusals.first()
    }
}

/// The kinds of refusal a check raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefusalKind {
    /// The type is not known.
    UnknownType,
    /// A required property is missing, and has no default.
    MissingRequired,
    /// A required property is null and may not be.
    Empty,
    /// A value is not of the property's kind (a list item included).
    WrongKind,
    /// A value is not one of the property's allowed values.
    NotAllowed,
    /// A number is outside the property's range.
    OutOfRange,
    /// A record type at an end is one the link type does not allow.
    EndNotAllowed,
    /// A link from a record to itself, where the link type does not allow it.
    LinksToItself,
}

/// One refusal: the type, the property and the reason, in reflow2 0.105.0's
/// words. Its `Display` is the whole message a refused write gives, as
/// reflow2 gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub kind: RefusalKind,
    /// Whether the type is a record type or a link type.
    pub on: TypeKind,
    /// The record or link type.
    pub type_name: String,
    /// The property, where the refusal is about one. A link from a record to
    /// itself names `endpoints`, as reflow2 does.
    pub property: Option<String>,
    /// The reason, in reflow2's words.
    pub reason: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t = &self.type_name;
        let p = self.property.as_deref().unwrap_or_default();
        match (self.kind, self.on) {
            (RefusalKind::UnknownType, TypeKind::Record) => write!(f, "Unknown node type: {t}"),
            (RefusalKind::UnknownType, TypeKind::Link) => write!(f, "Unknown edge type: {t}"),
            (RefusalKind::EndNotAllowed, _) => write!(f, "Invalid edge: {t} {}", self.reason),
            (_, TypeKind::Record) => write!(f, "Validation error on {t}.{p}: {}", self.reason),
            (_, TypeKind::Link) => {
                write!(f, "Validation error on edge {t}.{p}: {}", self.reason)
            }
        }
    }
}
