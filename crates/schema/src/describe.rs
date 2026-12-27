// From reflow2 0.105.0 crates/reflow2-core/src/vocabulary.rs: the data `describe_schema` replies with, over the schema alone.
//! The data `describe_schema` replies with.
//!
//! Every answer here is a function of the schema alone, sorted, so repeated
//! asks are byte-identical. Each one's serialised shape is reflow2 0.105.0's
//! (`node_type`, `edge_type` and the rest), so the described schema equals
//! reflow2's for the same files; what the tool wraps around it (a size budget,
//! the tools that write a type, deprecations) is the tool's.
//!
//! # Validation is not endorsement
//!
//! [`Ends::accepts`](crate::Ends::accepts) answers "would this write pass?",
//! and it says yes for the `*` wildcard. So "what connects a `Release` to a
//! `Component`?" is not answered by a flat list: a wildcard link type is
//! *permitted* between them without *modelling* them. Every match carries
//! [`EndMatch`], separating an end that names a type from one that accepts
//! everything, and [`LinkQuery::note`] says so in words.

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;

use crate::{
    AlsoCalled, Discrimination, Ends, LinkReading, LinkType, PropertyDef, RecordType, Schema,
    TypeKind, words::kind_name,
};

/// A type that is not known, in reflow2's words: `Unknown node type: X`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotKnown {
    /// Whether a record type or a link type was asked for.
    pub on: TypeKind,
    /// The name asked for.
    pub name: String,
}

impl fmt::Display for NotKnown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.on {
            TypeKind::Record => write!(f, "Unknown node type: {}", self.name),
            TypeKind::Link => write!(f, "Unknown edge type: {}", self.name),
        }
    }
}

impl std::error::Error for NotKnown {}

/// Why a record type was accepted at a link's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EndMatch {
    /// The end names this record type.
    Exact,
    /// The end is `*`; it accepts this type because it accepts any type.
    Wildcard,
}

/// One property of a record or link type, flattened for display.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PropertySpec {
    pub name: String,
    /// The kind of value, lowercased (`string`, `enum`, `liststring`, …).
    pub prop_type: String,
    pub required: bool,
    /// The values allowed, for one of a fixed list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    /// `[min, max]`, for a number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<(f64, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl PropertySpec {
    fn new(name: &str, def: &PropertyDef) -> Self {
        Self {
            name: name.to_string(),
            prop_type: kind_name(def.kind).to_lowercase(),
            required: def.required,
            values: def.values.clone(),
            range: def.range,
            description: def.description.clone(),
        }
    }
}

/// A record type: what it is, and what a write of one must supply.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecordTypeSpec {
    #[serde(rename = "node_type")]
    pub record_type: String,
    /// What the type is, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// What tells this type apart from the one it is confused with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discrimination: Option<Discrimination>,
    /// What a field calls this type.
    #[serde(skip_serializing_if = "AlsoCalled::is_empty")]
    pub also_called: AlsoCalled,
    /// Required properties first, then the rest, each by name.
    pub properties: Vec<PropertySpec>,
}

/// A link type: what it joins, and what it means.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LinkTypeSpec {
    #[serde(rename = "edge_type")]
    pub link_type: String,
    /// The record types allowed at the start; `["*"]` for any.
    pub from: Vec<String>,
    /// The record types allowed at the end; `["*"]` for any.
    pub to: Vec<String>,
    /// What the link asserts, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// How the link is read, in one short line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reads_as: Option<String>,
    /// How the link is read, whole: served where a caller is choosing between
    /// links, not on the listings that carry every link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading: Option<LinkReading>,
    /// What a field calls this relation.
    #[serde(skip_serializing_if = "AlsoCalled::is_empty")]
    pub also_called: AlsoCalled,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<PropertySpec>,
    /// The relation cannot hold from a record to itself. Served where the
    /// whole reading is.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub irreflexive: bool,
}

/// A link type that accepts a given pair of record types, and on what basis.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LinkTypeMatch {
    #[serde(flatten)]
    pub spec: LinkTypeSpec,
    pub from_match: EndMatch,
    pub to_match: EndMatch,
    /// The link declares it is for this pair, though an end accepts anything.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub declared_for_this_pair: bool,
}

impl LinkTypeMatch {
    /// Both ends name their type: the link type models this pair rather than
    /// merely tolerating it.
    pub fn is_exact(&self) -> bool {
        self.from_match == EndMatch::Exact && self.to_match == EndMatch::Exact
    }

    /// 0 exact, 1 declared for this pair, 2 one side exact, 3 the rest. A
    /// declaration is intent about the pair, so it outranks a match on one end.
    fn tier(&self) -> u8 {
        if self.is_exact() {
            0
        } else if self.declared_for_this_pair {
            1
        } else if self.from_match == EndMatch::Exact || self.to_match == EndMatch::Exact {
            2
        } else {
            3
        }
    }

    fn order(a: &Self, b: &Self) -> std::cmp::Ordering {
        a.tier()
            .cmp(&b.tier())
            .then_with(|| (a.from_match, a.to_match).cmp(&(b.from_match, b.to_match)))
            .then_with(|| a.spec.link_type.cmp(&b.spec.link_type))
    }
}

/// The whole vocabulary: every record type and link type, sorted by name.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vocabulary {
    #[serde(rename = "node_types")]
    pub record_types: Vec<RecordTypeSpec>,
    #[serde(rename = "edge_types")]
    pub link_types: Vec<LinkTypeSpec>,
    /// How many link readings say who confirmed them: `classified` or
    /// `reviewed`.
    pub edge_readings_by_basis: BTreeMap<String, usize>,
}

/// One record type in context: its properties and the links it can carry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecordTypeDetail {
    #[serde(flatten)]
    pub spec: RecordTypeSpec,
    /// Link types that accept this type at their start.
    pub outgoing: Vec<LinkTypeMatch>,
    /// Link types that accept this type at their end.
    pub incoming: Vec<LinkTypeMatch>,
}

/// The answer to "what may link an X to a Y?".
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LinkQuery {
    pub from_type: String,
    pub to_type: String,
    /// Exact matches first, then declared, then one side exact, then the rest.
    pub matches: Vec<LinkTypeMatch>,
    /// How many of `matches` model this pair explicitly.
    pub exact_matches: usize,
    /// How many name one end exactly and are open on the other by design.
    pub half_exact_matches: usize,
    /// How many accept the pair through a wildcard but declare they are for it.
    pub modelled_open_matches: usize,
    /// The result in plain words, so a caller that only skims sees the
    /// wildcard caveat.
    pub note: String,
}

/// Where one field's word lives: the field, the term, the type that holds it,
/// and what the mapping means.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct TermHome {
    pub field: String,
    pub term: String,
    #[serde(rename = "node_type", skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    #[serde(rename = "edge_type", skip_serializing_if = "Option::is_none")]
    pub link_type: Option<String>,
    pub means: String,
}

/// How a field's word is compared: lowercased, runs of whitespace collapsed.
pub(crate) fn normalise_term(word: &str) -> String {
    word.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The names at one end, a list sorted.
fn end_names(ends: &Ends) -> Vec<String> {
    match ends {
        Ends::Single(t) => vec![t.clone()],
        Ends::Multiple(ts) => {
            let mut ts = ts.clone();
            ts.sort();
            ts
        }
    }
}

/// How `record_type` matches an end, or `None` if the end does not accept it.
fn classify(ends: &Ends, record_type: &str) -> Option<EndMatch> {
    if !ends.accepts(record_type) {
        return None;
    }
    Some(if ends.names().iter().any(|t| t == record_type) {
        EndMatch::Exact
    } else {
        EndMatch::Wildcard
    })
}

/// How an end reads when the ask does not constrain it.
fn wildcard_or_exact(ends: &Ends) -> EndMatch {
    if ends.names().iter().any(|t| t == Ends::WILDCARD) {
        EndMatch::Wildcard
    } else {
        EndMatch::Exact
    }
}

/// How much of a link's reading an answer carries: one line on listings that
/// carry every link, the whole where a caller is choosing between links.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadingDetail {
    OneLine,
    Full,
}

fn link_spec(name: &str, def: &LinkType, detail: ReadingDetail) -> LinkTypeSpec {
    let mut properties: Vec<PropertySpec> = def
        .properties
        .iter()
        .map(|(n, d)| PropertySpec::new(n, d))
        .collect();
    properties.sort_by(|a, b| a.name.cmp(&b.name));
    LinkTypeSpec {
        link_type: name.to_string(),
        from: end_names(&def.from),
        to: end_names(&def.to),
        hint: def.hint.as_ref().map(|h| h.trim().to_string()),
        reads_as: def.reading.as_ref().map(LinkReading::summary),
        reading: match detail {
            ReadingDetail::Full => def.reading.clone(),
            ReadingDetail::OneLine => None,
        },
        also_called: def.also_called.clone(),
        properties,
        irreflexive: match detail {
            ReadingDetail::Full => def.irreflexive,
            ReadingDetail::OneLine => false,
        },
    }
}

fn record_spec(name: &str, def: &RecordType) -> RecordTypeSpec {
    let mut properties: Vec<PropertySpec> = def
        .properties
        .iter()
        .map(|(n, d)| PropertySpec::new(n, d))
        .collect();
    // Required first, then by name: a reader sees what it must supply first.
    properties.sort_by(|a, b| b.required.cmp(&a.required).then(a.name.cmp(&b.name)));
    RecordTypeSpec {
        record_type: name.to_string(),
        hint: def.hint.as_ref().map(|h| h.trim().to_string()),
        discrimination: def.discrimination.clone(),
        also_called: def.also_called.clone(),
        properties,
    }
}

/// The plain-language reading of a pair's matches.
fn link_query_note(
    from_type: &str,
    to_type: &str,
    total: usize,
    exact: usize,
    half: usize,
    declared: usize,
) -> String {
    match (total, exact, half, declared) {
        (0, ..) => format!(
            "No edge type in this schema connects {from_type} to {to_type}. \
             Either the relationship belongs somewhere else in the design, or it \
             needs a new edge type in a schema domain — do not force it through an \
             edge that means something different."
        ),
        (n, 0, 0, 0) => format!(
            "NOTHING IN THIS VOCABULARY IS FOR {from_type} -> {to_type}. The {n} below \
             accept the pair only because an endpoint is the `*` wildcard, and none of \
             them DECLARES itself for it: they will validate, but validating is not the \
             same as meaning what you intend. This is the honest 'ask for a new edge \
             type' answer — prefer leaving the edge out to asserting one that is wrong."
        ),
        (n, 0, 0, d) => format!(
            "No edge type names both {from_type} and {to_type} in the schema, but {d} of \
             the {n} below (listed first) DECLARE they are for this pair — their endpoint \
             is open by design, not by oversight, and for this pair such an edge is the \
             modelled fit. Read its `hint`. The rest accept the pair through a `*` \
             wildcard and say nothing about meaning it."
        ),
        (n, 0, h, 0) => format!(
            "No edge type names both {from_type} and {to_type}, but {h} of the {n} \
             below (listed first) name one side exactly and are open on the other \
             by design — for its pair such an edge is the modelled fit, not a \
             loophole; read its `hint`. The rest accept the pair only through a \
             `*` wildcard on both sides."
        ),
        (n, 0, h, d) => format!(
            "No edge type names both {from_type} and {to_type}. {d} of the {n} below \
             DECLARE they are for this pair and are listed first; {h} more name one \
             side exactly and are open on the other by design. For this pair either \
             is the modelled fit rather than a loophole — read the `hint`. The rest \
             accept the pair only through a `*` wildcard on both sides."
        ),
        (_, k, _, _) => format!(
            "{k} edge type(s) explicitly model {from_type} -> {to_type}; these are \
             listed first. Any others accept the pair via a `*` wildcard endpoint."
        ),
    }
}

impl Schema {
    fn known_record(&self, name: &str) -> Result<&RecordType, NotKnown> {
        self.record_types.get(name).ok_or_else(|| NotKnown {
            on: TypeKind::Record,
            name: name.to_string(),
        })
    }

    /// The schema, described: every record type and link type, sorted by
    /// name, each link's reading in one line.
    pub fn describe(&self) -> Vocabulary {
        let record_types = self
            .record_types
            .iter()
            .map(|(n, d)| record_spec(n, d))
            .collect();
        let link_types = self
            .link_types
            .iter()
            .map(|(n, d)| link_spec(n, d, ReadingDetail::OneLine))
            .collect();
        let mut edge_readings_by_basis = BTreeMap::new();
        for def in self.link_types.values() {
            if let Some(r) = &def.reading {
                *edge_readings_by_basis.entry(r.basis.clone()).or_insert(0) += 1;
            }
        }
        Vocabulary {
            record_types,
            link_types,
            edge_readings_by_basis,
        }
    }

    /// One record type's properties, and every link type that can leave or
    /// arrive at it, best fits first.
    pub fn describe_record_type(&self, name: &str) -> Result<RecordTypeDetail, NotKnown> {
        let def = self.known_record(name)?;
        let spec = record_spec(name, def);
        let mut outgoing = Vec::new();
        let mut incoming = Vec::new();
        for (link_name, link) in &self.link_types {
            if let Some(from_match) = classify(&link.from, name) {
                outgoing.push(LinkTypeMatch {
                    spec: link_spec(link_name, link, ReadingDetail::OneLine),
                    from_match,
                    // The far end is not constrained by this ask: say whether
                    // it is a wildcard.
                    to_match: wildcard_or_exact(&link.to),
                    declared_for_this_pair: false,
                });
            }
            if let Some(to_match) = classify(&link.to, name) {
                incoming.push(LinkTypeMatch {
                    spec: link_spec(link_name, link, ReadingDetail::OneLine),
                    from_match: wildcard_or_exact(&link.from),
                    to_match,
                    declared_for_this_pair: false,
                });
            }
        }
        outgoing.sort_by(LinkTypeMatch::order);
        incoming.sort_by(LinkTypeMatch::order);
        // A link's field terms are served where the link is the subject, not
        // on a record type's list of the links it can carry.
        for m in outgoing.iter_mut().chain(incoming.iter_mut()) {
            m.spec.also_called.clear();
        }
        Ok(RecordTypeDetail {
            spec,
            outgoing,
            incoming,
        })
    }

    /// The short view of a record type: its hint and only the properties a
    /// write must supply.
    pub fn describe_record_type_required(&self, name: &str) -> Result<RecordTypeSpec, NotKnown> {
        let mut spec = record_spec(name, self.known_record(name)?);
        spec.properties.retain(|p| p.required);
        Ok(spec)
    }

    /// One link type, read whole: its ends, hint, full reading and properties.
    pub fn describe_link_type(&self, name: &str) -> Result<LinkTypeSpec, NotKnown> {
        let def = self.link_types.get(name).ok_or_else(|| NotKnown {
            on: TypeKind::Link,
            name: name.to_string(),
        })?;
        Ok(link_spec(name, def, ReadingDetail::Full))
    }

    /// Which link types may join `from_type` to `to_type`, best fits first.
    /// Both types must be known: a typo must not read as "nothing links these".
    pub fn link_types_between(
        &self,
        from_type: &str,
        to_type: &str,
    ) -> Result<LinkQuery, NotKnown> {
        self.known_record(from_type)?;
        self.known_record(to_type)?;
        let mut matches: Vec<LinkTypeMatch> = self
            .link_types
            .iter()
            .filter_map(|(name, def)| {
                let from_match = classify(&def.from, from_type)?;
                let to_match = classify(&def.to, to_type)?;
                // Only meaningful where an end is open: a fully named link is
                // already ranked by its ends.
                let open = from_match != EndMatch::Exact || to_match != EndMatch::Exact;
                let declared_for_this_pair = open
                    && def
                        .deliberately_open
                        .as_ref()
                        .is_some_and(|d| d.covers(from_type, to_type));
                Some(LinkTypeMatch {
                    spec: link_spec(name, def, ReadingDetail::Full),
                    from_match,
                    to_match,
                    declared_for_this_pair,
                })
            })
            .collect();
        matches.sort_by(LinkTypeMatch::order);
        // A link's field terms ride the whole listing and a lookup by the
        // term, never a pair's candidates.
        for m in &mut matches {
            m.spec.also_called.clear();
        }
        let exact_matches = matches.iter().filter(|m| m.is_exact()).count();
        let half_exact_matches = matches
            .iter()
            .filter(|m| {
                !m.is_exact() && (m.from_match == EndMatch::Exact || m.to_match == EndMatch::Exact)
            })
            .count();
        let modelled_open_matches = matches.iter().filter(|m| m.declared_for_this_pair).count();
        let note = link_query_note(
            from_type,
            to_type,
            matches.len(),
            exact_matches,
            half_exact_matches,
            modelled_open_matches,
        );
        Ok(LinkQuery {
            from_type: from_type.to_string(),
            to_type: to_type.to_string(),
            matches,
            exact_matches,
            half_exact_matches,
            modelled_open_matches,
            note,
        })
    }

    /// Every field's word any type declares, sorted by field, then term, then
    /// type.
    pub fn field_terms(&self) -> Vec<TermHome> {
        let homes = self
            .record_types
            .iter()
            .map(|(n, d)| (Some(n), None, &d.also_called))
            .chain(
                self.link_types
                    .iter()
                    .map(|(n, d)| (None, Some(n), &d.also_called)),
            );
        let mut out = Vec::new();
        for (record_type, link_type, also_called) in homes {
            for (field, terms) in also_called {
                for t in terms {
                    out.push(TermHome {
                        field: field.clone(),
                        term: t.term.trim().to_string(),
                        record_type: record_type.cloned(),
                        link_type: link_type.cloned(),
                        means: t.means.trim().to_string(),
                    });
                }
            }
        }
        out.sort();
        out
    }

    /// Where a field's word lives: every type whose `also_called` lists it, in
    /// any field. Case and runs of whitespace do not count. Empty when no
    /// field uses the word; a type's own name is not a word here.
    pub fn types_called(&self, word: &str) -> Vec<TermHome> {
        let word = normalise_term(word);
        self.field_terms()
            .into_iter()
            .filter(|h| normalise_term(&h.term) == word)
            .collect()
    }
}
