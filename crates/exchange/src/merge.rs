//! Two exports of one design joined, each changed since the export they both come from (interface 11, section 6a; asked
//! for from use as F-003, 2026-12-29). The rules are reflow2 0.105.0's (`crates/reflow2-core/src/merge.rs`), record by
//! record, link by link and value by value and never line by line:
//!
//! - what one side changed is taken, and what both changed alike is taken once;
//! - what both changed differently is asked, and never picked;
//! - a record or link one side took out and the other changed is asked, since taking out loses the change.
//!
//! Three things differ, each where reflow2's rule loses something without a word. A record one side took out, unchanged
//! on the other, is asked about when the other drew or changed a link to it: reflow2 takes it out and leaves the link with
//! no end, which the next import skips. A record or link that comes out as one side held it keeps the times, and who wrote it
//! last, that that side's file states. Exports of two different designs are refused.
//!
//! Pure: the same three documents and the same answers give the same document, and nothing is read or written here.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Properties, Value};
use schema::fnv1a;

use crate::document::{ExportDocument, ExportedEdge, ExportedNode, WrittenFor};

/// Which of the three documents an answer takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The one both come from.
    Base,
    /// The one theirs is merged into.
    Ours,
    /// The one merged in.
    Theirs,
}

impl Side {
    /// The side of this name: `base`, `ours` or `theirs`.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "base" => Some(Self::Base),
            "ours" => Some(Self::Ours),
            "theirs" => Some(Self::Theirs),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Ours => "ours",
            Self::Theirs => "theirs",
        }
    }
}

/// What both sides changed, and only a person can settle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    /// The same for the same difference against the same base, so an answer given by it holds when the merge is run again.
    pub id: String,
    /// The question, with what each side holds.
    pub question: String,
}

/// What a merge came to.
#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    /// The two in one: ours, with theirs merged in. `None` while a conflict has no answer.
    pub document: Option<ExportDocument>,
    /// The conflicts with no answer, by what they are about.
    pub conflicts: Vec<Conflict>,
    /// How many records, links and values were taken from the one side that changed them.
    pub taken: usize,
    /// Links left out because the record at an end was taken out by an answer.
    pub links_left_out: Vec<String>,
}

type Link<'a> = (&'a str, &'a str, &'a str);

/// Join `ours` and `theirs`, which both come from `base`, by the answers in `decided`: which side each conflict takes, by
/// its id. Fails when they are exports of two designs, or an answer names no conflict of this merge.
pub fn merge(
    base: &ExportDocument,
    ours: &ExportDocument,
    theirs: &ExportDocument,
    decided: &BTreeMap<String, Side>,
) -> Result<Merged, String> {
    if ours.graph_id != theirs.graph_id && !ours.graph_id.is_empty() && !theirs.graph_id.is_empty()
    {
        return Err(format!(
            "these are exports of two designs, {} and {}, and not two states of one, so they are not merged",
            ours.graph_id, theirs.graph_id
        ));
    }
    let mut asking = Asking {
        decided,
        used: BTreeSet::new(),
        base_hash: base.effective_content_hash(),
        open: Vec::new(),
        taken: 0,
    };
    let (b, o, t) = (records(base), records(ours), records(theirs));
    let (bl, ol, tl) = (links(base), links(ours), links(theirs));
    let (reached_by_ours, reached_by_theirs) = (reached(&ol, &bl), reached(&tl, &bl));
    let ids: BTreeSet<&str> = b.keys().chain(o.keys()).chain(t.keys()).copied().collect();
    let mut nodes = Vec::new();
    for id in &ids {
        let reached = (reached_by_ours.contains(id), reached_by_theirs.contains(id));
        let three = (b.get(id).copied(), o.get(id).copied(), t.get(id).copied());
        nodes.extend(asking.record(id, three, reached));
    }
    let keys: BTreeSet<Link<'_>> = bl
        .keys()
        .chain(ol.keys())
        .chain(tl.keys())
        .copied()
        .collect();
    let writers = [ours, theirs, base].map(writers);
    let mut edges = Vec::new();
    for key in keys {
        let three = (
            bl.get(&key).copied(),
            ol.get(&key).copied(),
            tl.get(&key).copied(),
        );
        edges.extend(asking.link(key, three).map(|edge| ExportedEdge {
            last_written: written_as(&edge, &writers),
            ..edge
        }));
    }
    let unknown: Vec<&str> = decided
        .keys()
        .filter(|id| !asking.used.contains(*id))
        .map(String::as_str)
        .collect();
    if !unknown.is_empty() {
        return Err(format!(
            "no conflict of this merge is named {}",
            unknown.join(", ")
        ));
    }
    let mut merged = Merged {
        document: None,
        conflicts: asking.open,
        taken: asking.taken,
        links_left_out: Vec::new(),
    };
    if !merged.conflicts.is_empty() {
        return Ok(merged);
    }
    // A link to a record no side holds was so before, and is left for an import to name. One to a record this merge took
    // out goes with it: it was asked about, and the answer was to take the record out.
    let kept: BTreeSet<&str> = nodes.iter().map(|n| n.node_id.as_str()).collect();
    let gone = |id: &str| ids.contains(id) && !kept.contains(id);
    let (left_out, edges): (Vec<_>, Vec<_>) = edges
        .into_iter()
        .partition(|e| gone(&e.from_id) || gone(&e.to_id));
    merged.links_left_out = left_out.iter().map(|e| link_name(key_of(e))).collect();
    // The order of an export: records by type, then id; links are in it by their keys.
    nodes.sort_by(|a, b| (&a.node_type, &a.node_id).cmp(&(&b.node_type, &b.node_id)));
    let mut document = ExportDocument {
        content_hash: None,
        edges,
        graph_id: if ours.graph_id.is_empty() {
            theirs.graph_id.clone()
        } else {
            ours.graph_id.clone()
        },
        nodes,
        prev_content_hash: Some(ours.effective_content_hash()),
        reading_notes: BTreeMap::new(),
        stamp: ours.stamp.clone(),
        taken_at: None,
    };
    document.note_what_the_records_leave_out();
    document.content_hash = Some(document.compute_content_hash());
    merged.document = Some(document);
    Ok(merged)
}

fn records(of: &ExportDocument) -> BTreeMap<&str, &ExportedNode> {
    of.nodes.iter().map(|n| (n.node_id.as_str(), n)).collect()
}

/// Who wrote each link last, where a side's file says, with the properties it had there.
type Writers<'a> = BTreeMap<Link<'a>, (&'a Properties, &'a WrittenFor)>;

fn writers(of: &ExportDocument) -> Writers<'_> {
    of.edges
        .iter()
        .filter_map(|e| Some((key_of(e), (&e.properties, e.last_written.as_ref()?))))
        .collect()
}

/// Who wrote `edge` last, by the first of `sides` that held it as it came out.
fn written_as(edge: &ExportedEdge, sides: &[Writers<'_>; 3]) -> Option<WrittenFor> {
    let held = sides.iter().filter_map(|side| side.get(&key_of(edge)));
    held.filter(|(properties, _)| **properties == edge.properties)
        .map(|(_, writer)| (*writer).clone())
        .next()
}

fn key_of(edge: &ExportedEdge) -> Link<'_> {
    (&edge.edge_type, &edge.from_id, &edge.to_id)
}

fn links(of: &ExportDocument) -> BTreeMap<Link<'_>, &Properties> {
    of.edges
        .iter()
        .map(|e| (key_of(e), &e.properties))
        .collect()
}

/// The records at an end of a link this side drew or changed.
fn reached<'a>(
    side: &BTreeMap<Link<'a>, &Properties>,
    base: &BTreeMap<Link<'a>, &Properties>,
) -> BTreeSet<&'a str> {
    side.iter()
        .filter(|(key, properties)| base.get(*key) != Some(properties))
        .flat_map(|((_, from, to), _)| [*from, *to])
        .collect()
}

fn link_name((edge_type, from, to): Link<'_>) -> String {
    format!("{edge_type} {from} -> {to}")
}

fn shown(value: Option<&Value>) -> String {
    value.map_or_else(
        || "nothing".to_string(),
        |v| serde_json::to_string(v).unwrap_or_else(|_| format!("{v:?}")),
    )
}

/// The conflicts met on the way, and the answers they are settled by.
struct Asking<'a> {
    decided: &'a BTreeMap<String, Side>,
    used: BTreeSet<String>,
    base_hash: String,
    open: Vec<Conflict>,
    taken: usize,
}

impl Asking<'_> {
    /// The answer to a conflict, or none, and then it is open. The id is made as reflow2 makes it.
    fn ask(&mut self, about: &str, property: &str, question: String) -> Option<Side> {
        let id = format!(
            "merge:{:016x}",
            fnv1a(&format!("{}|{about}|{property}", self.base_hash))
        );
        self.used.insert(id.clone());
        let answer = self.decided.get(&id).copied();
        if answer.is_none() {
            self.open.push(Conflict { id, question });
        }
        answer
    }

    fn record(
        &mut self,
        id: &str,
        (base, ours, theirs): (
            Option<&ExportedNode>,
            Option<&ExportedNode>,
            Option<&ExportedNode>,
        ),
        (reached_by_ours, reached_by_theirs): (bool, bool),
    ) -> Option<ExportedNode> {
        match (base, ours, theirs) {
            (None, None, None) | (Some(_), None, None) => None,
            (None, Some(one), None) | (None, None, Some(one)) => {
                self.taken += 1;
                Some(one.clone())
            }
            (Some(b), Some(o), None) => self.taken_out(id, b, o, Side::Ours, reached_by_ours),
            (Some(b), None, Some(t)) => self.taken_out(id, b, t, Side::Theirs, reached_by_theirs),
            (b, Some(o), Some(t)) => {
                let of_type = |n: &ExportedNode| n.node_type.clone();
                let node_type = if o.node_type == t.node_type
                    || b.is_some_and(|b| b.node_type == t.node_type)
                {
                    of_type(o)
                } else if b.is_some_and(|b| b.node_type == o.node_type) {
                    of_type(t)
                } else {
                    let was = b.map_or_else(
                        || "neither side had it before".to_string(),
                        |b| format!("before: {}", b.node_type),
                    );
                    let question = format!(
                        "{id} is a {} in ours and a {} in theirs ({was}). Which record is right?",
                        o.node_type, t.node_type
                    );
                    return match self.ask(id, "node_type", question)? {
                        Side::Base => b.cloned(),
                        Side::Ours => Some(o.clone()),
                        Side::Theirs => Some(t.clone()),
                    };
                };
                let none = Properties::new();
                let before = b.map_or(&none, |b| &b.properties);
                let properties = self.values(id, before, &o.properties, &t.properties);
                let as_is =
                    |n: &&&ExportedNode| n.node_type == node_type && n.properties == properties;
                let (stamps, last_written) = [&o, &t]
                    .into_iter()
                    .find(as_is)
                    .map(|n| (n.stamps.clone(), n.last_written.clone()))
                    .unwrap_or_default();
                Some(ExportedNode {
                    node_type,
                    node_id: id.to_string(),
                    properties,
                    stamps,
                    last_written,
                })
            }
        }
    }

    /// A record only `keeper` still holds.
    fn taken_out(
        &mut self,
        id: &str,
        base: &ExportedNode,
        kept: &ExportedNode,
        keeper: Side,
        reached: bool,
    ) -> Option<ExportedNode> {
        let changed = kept.node_type != base.node_type || kept.properties != base.properties;
        if !changed && !reached {
            self.taken += 1;
            return None;
        }
        let did = if changed {
            "changed it"
        } else {
            "drew or changed a link to it"
        };
        let question = out_or_kept(id, "record", did, keeper);
        match self.ask(id, "", question)? {
            Side::Base => Some(base.clone()),
            side if side == keeper => Some(kept.clone()),
            _ => None,
        }
    }

    fn link(
        &mut self,
        key: Link<'_>,
        (base, ours, theirs): (
            Option<&Properties>,
            Option<&Properties>,
            Option<&Properties>,
        ),
    ) -> Option<ExportedEdge> {
        let name = link_name(key);
        let properties = match (base, ours, theirs) {
            (None, None, None) | (Some(_), None, None) => None,
            (None, Some(one), None) | (None, None, Some(one)) => {
                self.taken += 1;
                Some(one.clone())
            }
            (Some(b), Some(kept), None) | (Some(b), None, Some(kept)) if kept == b => {
                self.taken += 1;
                None
            }
            (Some(b), one, None) | (Some(b), None, one) => {
                let keeper = if ours.is_some() {
                    Side::Ours
                } else {
                    Side::Theirs
                };
                match self.ask(&name, "", out_or_kept(&name, "link", "changed it", keeper))? {
                    Side::Base => Some(b.clone()),
                    side if side == keeper => one.cloned(),
                    _ => None,
                }
            }
            (b, Some(o), Some(t)) => {
                Some(self.values(&name, b.unwrap_or(&Properties::new()), o, t))
            }
        }?;
        let (edge_type, from, to) = key;
        Some(ExportedEdge {
            edge_type: edge_type.to_string(),
            from_id: from.to_string(),
            last_written: None,
            properties,
            to_id: to.to_string(),
        })
    }

    /// The values of one record or link, each by its name.
    fn values(
        &mut self,
        about: &str,
        base: &Properties,
        ours: &Properties,
        theirs: &Properties,
    ) -> Properties {
        let names: BTreeSet<&String> = base
            .keys()
            .chain(ours.keys())
            .chain(theirs.keys())
            .collect();
        let mut out = Properties::new();
        for name in names {
            let (b, o, t) = (base.get(name), ours.get(name), theirs.get(name));
            let value = if o == t {
                o
            } else if o == b || t == b {
                self.taken += 1;
                if o == b { t } else { o }
            } else {
                let question = format!(
                    "{about}, `{name}`: before {}; ours {}; theirs {}. Which is right?",
                    shown(b),
                    shown(o),
                    shown(t)
                );
                match self.ask(about, name, question) {
                    None => continue,
                    Some(Side::Base) => b,
                    Some(Side::Ours) => o,
                    Some(Side::Theirs) => t,
                }
            };
            if let Some(value) = value {
                out.insert(name.clone(), value.clone());
            }
        }
        out
    }
}

fn out_or_kept(about: &str, what: &str, did: &str, keeper: Side) -> String {
    let (keeper, other) = match keeper {
        Side::Ours => (Side::Ours.word(), Side::Theirs.word()),
        side => (side.word(), Side::Ours.word()),
    };
    format!(
        "{about}: {other} took this {what} out and {keeper} {did}. `{keeper}` keeps it, `{other}` takes it out."
    )
}
