//! What an import says of the content it replaced (detailed design 8, file `kept.rs`; interface 11, section 4, rule 11).
//! A record the design held loses nothing for good when a document states it otherwise: what it held is kept in the
//! design, and the reply names the record and where. How earlier content is kept is `kinds`' (`common/keep_prior.rs`),
//! which `exchange` may not use (docs/modules.md), so `tools` hands it in for each import, as it does the table of which
//! stored values settle intent.

use std::fmt;

use graph::{GraphError, Properties, Reader, Record, Writer};
use serde::Serialize;

/// Where the content a record held is kept, once an import replaced some of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EarlierContent {
    /// Nothing the record held was replaced or removed, so nothing is kept.
    NothingReplaced,
    /// In these snapshots, which between them hold every value replaced.
    KeptIn(Vec<String>),
    /// It could not be kept, and why. The import stands, as any write does there.
    NotKept(String),
}

/// Keep what a record held: handed the import's batch, with the whole document in it, the record as the design held it
/// before the import, and its properties now. `kinds`' function, handed in by `tools`.
pub type KeepEarlier<'k> =
    dyn FnMut(&mut dyn Writer, &Record, &Properties) -> Result<EarlierContent, GraphError> + 'k;

/// What an import asks as it goes, both handed in by `tools`.
pub struct Asks<'k> {
    /// Asked once, of the design as the import's batch found it and before the document is read into it. An error ends the
    /// import with nothing written.
    pub first: &'k mut (dyn FnMut(&dyn Reader) -> Result<(), GraphError> + 'k),
    /// Asked of each record the document replaces some of.
    pub keep: &'k mut KeepEarlier<'k>,
}

impl fmt::Debug for Asks<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Asks").finish_non_exhaustive()
    }
}

/// One record whose earlier content is kept, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeptRecord {
    /// The record.
    pub node_id: String,
    /// The snapshots that hold what it held.
    pub preserved_in: Vec<String>,
}

/// One record whose earlier content could not be kept, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LostRecord {
    /// The record.
    pub node_id: String,
    /// Why not.
    pub why: String,
}

/// What an import replaced on records the design held, and where the content they held is kept: all counted, a few
/// named.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PriorStatePreserved {
    /// How many records' earlier content is kept.
    pub count: usize,
    /// The first [`NAMED`] of them, in the document's order, each with the snapshots that hold it.
    pub nodes: Vec<KeptRecord>,
    /// How many more there are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes_not_shown: Option<usize>,
    /// How many records' earlier content could not be kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_preserved: Option<usize>,
    /// The first [`NAMED`] of those, each with why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_preserved_nodes: Vec<LostRecord>,
    /// What it means, and how to read one back.
    pub note: String,
}

/// At most this many records are named in either list; the rest are counted.
const NAMED: usize = 10;

impl PriorStatePreserved {
    /// Take in what was done with one record's earlier content.
    pub(crate) fn add(&mut self, node_id: &str, earlier: EarlierContent) {
        match earlier {
            EarlierContent::NothingReplaced => {}
            EarlierContent::KeptIn(preserved_in) => {
                self.count += 1;
                if self.nodes.len() < NAMED {
                    self.nodes.push(KeptRecord {
                        node_id: node_id.to_string(),
                        preserved_in,
                    });
                }
            }
            EarlierContent::NotKept(why) => {
                self.not_preserved = Some(self.not_preserved.unwrap_or(0) + 1);
                if self.not_preserved_nodes.len() < NAMED {
                    self.not_preserved_nodes.push(LostRecord {
                        node_id: node_id.to_string(),
                        why,
                    });
                }
            }
        }
    }

    /// The report with its note; `None` when the import replaced nothing.
    pub(crate) fn said(mut self, check_only: bool) -> Option<Self> {
        let lost = self.not_preserved.unwrap_or(0);
        if self.count + lost == 0 {
            return None;
        }
        self.nodes_not_shown = Some(self.count - self.nodes.len()).filter(|more| *more > 0);
        let mut note = String::new();
        if self.count > 0 {
            let (replaces, kept) = if check_only {
                ("would replace", "would be kept")
            } else {
                ("REPLACED", "IS PRESERVED")
            };
            note = format!(
                "This import {replaces} content on {} node(s) the design already held, and what each held before \
                 {kept} in the design, in the snapshot(s) named beside it. Read one with get_node on the snapshot; \
                 get_node on the node with `include_edges` lists its snapshots (HAS_SNAPSHOT).",
                self.count
            );
        }
        if lost > 0 {
            if !note.is_empty() {
                note.push(' ');
            }
            note.push_str(&format!(
                "The earlier content of {lost} node(s) {} kept, each for the reason beside it: it is in your last \
                 export, or nowhere.",
                if check_only { "would NOT be" } else { "is NOT" }
            ));
        }
        self.note = note;
        Some(self)
    }
}
