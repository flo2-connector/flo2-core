// From reflow2 0.105.0 crates/reflow2-core/src/foundation/core/schema.rs (the types) and src/schema.rs (read once per process).
//! `schema`: what the 29 record types and 71 link types of a design are, and what flo2-core says of them.
//!
//! It is built on the shared module of the same name, which it takes as `shared_schema`: that one reads schema files,
//! joins them and checks a record or a link, for any program. What is about designs is here: the 12 files and their
//! versions ([`the_schema`]), the keys only these files use (what tells a type from the one it is confused with, how a
//! link is read, the words of other fields), the schema described for `describe_schema`, reflow2's words for a refusal,
//! and the names of the types ([`names`]). It keeps [interface 2](../../../docs/interfaces/02-schema.md) as detailed
//! design 2 says, and hands on what a module needs of the shared one, so a module of flo2-core names this one alone.
//!
//! The files are read once, the first time [`the_schema`] (or [`try_the_schema`]) is called, which `host` does before
//! anything else. Every later call gets the same copy, with no lock.

pub mod dates;
mod describe;
mod fnv;
pub mod hints;
mod load;
pub mod names;
mod said_otherwise;
mod words;

use std::collections::BTreeMap;
use std::ops::Deref;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

pub use describe::{
    EndMatch, LinkQuery, LinkTypeMatch, LinkTypeSpec, NotKnown, PropertySpec, RecordTypeDetail,
    RecordTypeSpec, TermHome, Vocabulary,
};
pub use fnv::fnv1a;
pub use said_otherwise::reflow2s_words;
pub use shared_schema::{
    CheckReport, End, Ends, LoadError, PairedLink, Properties, PropertyDef, Refusal, RefusalKind,
    TwinEnd, TwinOf, TypeCode, TypeKind, Value, ValueKind, props,
};

// =============================================================================
// The one schema of the program
// =============================================================================

/// The schema, read from the built-in files the first time it is asked for.
///
/// The `Result` is kept rather than only the schema, so a broken file fails
/// the same way on the first call and on every call after it.
static THE_SCHEMA: LazyLock<Result<Schema, LoadError>> =
    LazyLock::new(|| load::newest(load::VERSIONS));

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

/// The schema as a program that knew no later version than `version` has it, or `None` when there is no such version. No design is
/// opened with one: it is what a comparison with reflow2 0.105.0, whose schema is the first, is made with.
pub fn as_of(version: u32) -> Option<Result<Schema, LoadError>> {
    let at = load::VERSIONS.iter().position(|(v, _)| *v == version)?;
    Some(load::newest(&load::VERSIONS[..=at]))
}

// =============================================================================
// The schema and its types
// =============================================================================

/// The whole schema: the shared module's, with what flo2-core's files say beside. Built once, never changed.
///
/// Whatever the shared one is asked (the types' names, a check, a code) is asked of this one too.
#[derive(Debug, Clone)]
pub struct Schema {
    whole: shared_schema::Schema,
    versions_known: Vec<u32>,
    record_types: BTreeMap<String, RecordType>,
    link_types: BTreeMap<String, LinkType>,
}

impl Deref for Schema {
    type Target = shared_schema::Schema;

    fn deref(&self) -> &Self::Target {
        &self.whole
    }
}

impl Schema {
    /// The schema's name, read from the first file.
    pub fn name(&self) -> &str {
        &self.whole.versions()[0].name
    }

    /// The schema's version number: the newest the program knows.
    pub fn version(&self) -> u32 {
        self.versions_known.last().copied().unwrap_or_default()
    }

    /// The version that brought a record type or a link type in, or `None`: not known (rule 5). A design under an earlier
    /// version may not hold one. Where two files declare the type, it is as old as the first.
    pub fn since(&self, type_name: &str) -> Option<u32> {
        let file = self.whole.declared_in(type_name, None)?;
        let of = self.whole.versions().iter().find(|f| f.file == file);
        of.map(|f| f.version)
    }

    /// Every version of the schema the program knows, oldest first: this one is the last, and holds what each before it does. A design is opened only
    /// when the version it says it is written under is among them.
    pub fn versions_known(&self) -> &[u32] {
        &self.versions_known
    }

    /// One record type's definition, or `None`: not known (rule 5).
    pub fn record_type(&self, name: &str) -> Option<&RecordType> {
        self.record_types.get(name)
    }

    /// One link type's definition, or `None`: not known (rule 5).
    pub fn link_type(&self, name: &str) -> Option<&LinkType> {
        self.link_types.get(name)
    }
}

/// One record type's definition: what a check reads of it, which it is read as, and what tells a person what it is.
#[derive(Debug, Clone)]
pub struct RecordType {
    definition: shared_schema::RecordType,
    /// What the type is, in words: when to use it. (The files call it
    /// `extraction_hint`.)
    pub hint: Option<String>,
    /// The notes that tell this type from the ones it is confused with.
    pub discrimination: Option<Discrimination>,
    /// The names other fields use for this type.
    pub also_called: AlsoCalled,
}

impl Deref for RecordType {
    type Target = shared_schema::RecordType;

    fn deref(&self) -> &Self::Target {
        &self.definition
    }
}

/// One link type's definition: what a check reads of it, which it is read as, and what it means.
#[derive(Debug, Clone)]
pub struct LinkType {
    definition: shared_schema::LinkType,
    /// What the link asserts, in words. (The files call it `extraction_hint`.)
    pub hint: Option<String>,
    /// The family of reasoning the link belongs to (`causal`, `risk`, …), when
    /// it is one.
    pub inference_category: Option<String>,
    /// Where an end is `*` on purpose, the pairs the link is meant for.
    /// Advisory: it never changes what the link accepts.
    pub deliberately_open: Option<DeliberateOpenness>,
    /// How the link is read, in primitive terms. Advisory: it never changes
    /// what the link accepts.
    pub reading: Option<LinkReading>,
    /// The names other fields use for this relation.
    pub also_called: AlsoCalled,
}

impl Deref for LinkType {
    type Target = shared_schema::LinkType;

    fn deref(&self) -> &Self::Target {
        &self.definition
    }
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
