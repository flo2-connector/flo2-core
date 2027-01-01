//! A design read from its export file, for a call on a person's own machine that reads the designs a design pins
//! (interface 8, sections 2 and 5; build 8, step 12). `host` opens the file and keeps what was read; `exchange` says
//! what a document is, and `host` may use neither it nor `graph`, so the two asks are here and `callpath` hands them
//! on, as it does the one that puts a design together.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/tracked.rs` (`read`) and `upstream.rs` (`observe_one`).

use std::collections::BTreeMap;

use exchange::{Asks, ExportDocument, ImportOptions, ItemLayout, Side};
use graph::Record;
use hub::finder::Exported;
use hub::names_others::{is_its_own_work, of_the_records};
use kinds::common::pin::Pin;
use schema::names::record::RESOURCE;

use crate::assemble::Assembled;
use crate::below::{Below, ToImport};
use crate::on_exchange::{keeping_earlier, settling};

/// The document of an export, a file or a folder of them, whichever program wrote it.
#[derive(Debug)]
pub struct Export(ExportDocument);

/// The files of an export that is a folder, one for each record and link, taken in as `host` reads them.
#[derive(Debug, Default)]
pub struct ExportFiles(ItemLayout);

impl ExportFiles {
    /// Take the id of the design from `stamp`, what the file that names it holds. Fails with where it stops being one.
    pub fn name(&mut self, stamp: &[u8]) -> Result<(), String> {
        self.0.name(stamp).map_err(|e| e.to_string())
    }

    /// Take in what the file at `place` in the folder holds. Fails, naming the place, when it is no record and no link.
    pub fn add(&mut self, place: &str, content: &[u8]) -> Result<(), String> {
        self.0.add(place, content)
    }

    /// The export they make. Fails when two of them hold the same record or link.
    pub fn together(self) -> Result<Export, String> {
        self.0.document().map(Export)
    }
}

impl Export {
    /// Read the text of a file. Fails with where it stops being an export.
    pub fn read(text: &str) -> Result<Self, String> {
        ExportDocument::from_text(text)
            .map(Self)
            .map_err(|e| e.to_string())
    }

    /// What a watch, a link or a reading of who names whom needs of it: the file's own content, before an import fills in, converts or skips
    /// anything, so its fingerprint is the one reflow2 works out from the same file.
    pub fn says(&self) -> Exported {
        let nodes = || self.0.nodes.iter();
        let ids = nodes().map(|n| n.node_id.clone()).collect();
        let pins = self.pins();
        let records = nodes().map(|n| (n.node_type.as_str(), n.node_id.as_str(), &n.properties));
        let links = self.0.edges.iter();
        let links = links.map(|e| (e.from_id.as_str(), e.to_id.as_str()));
        let names_others = of_the_records(records, &ids, &pins, links);
        let apart = nodes().filter(|n| !is_its_own_work(&n.node_type, &n.node_id));
        Exported {
            graph_id: self.0.graph_id.clone(),
            content_hash: self.0.compute_content_hash(),
            apart: apart.map(|n| n.node_id.clone()).collect(),
            ids,
            pins,
            names_others,
        }
    }

    /// The other designs it pins, as their records in the file say it.
    fn pins(&self) -> Vec<Pin> {
        let resources = self.0.nodes.iter().filter(|n| n.node_type == RESOURCE);
        let mut pins: Vec<Pin> = resources
            .filter_map(|n| {
                Pin::of(Record {
                    record_type: n.node_type.clone(),
                    id: n.node_id.clone(),
                    properties: n.properties.clone(),
                })
            })
            .collect();
        pins.sort_by(|a, b| a.id.cmp(&b.id));
        pins
    }

    /// Import it into `design`, a new one in memory, whole or not at all, and wait for its text index to take it in: a
    /// search of it answers at once and of everything. As any import of a file nobody signs for here, and, as in
    /// reflow2, a file a later version wrote is refused. Fails with why, in the words of an import.
    pub fn put_into<B: Below>(
        &self,
        design: &Assembled<B>,
        stop: graph::StopSignal,
    ) -> Result<(), String> {
        let settling = settling();
        let asked = ToImport {
            document: &self.0,
            options: ImportOptions {
                stop,
                ..ImportOptions::default()
            },
            settling: &settling,
            facts: graph::WriterFacts::nobody("a pinned design is read, not written"),
            // The design is this call's own: no other writer is waited for.
            wait: std::time::Duration::ZERO,
        };
        let asks = Asks {
            first: &mut |_| Ok(()),
            keep: &mut keeping_earlier::<B>(),
        };
        B::import(design.design(), asked, asks).map_err(|e| e.to_string())?;
        B::wait_confirmed(design.search()).map_err(|e| e.to_string())?;
        // The index of a design just read is always new, which is no news to who asks: the report of it, which the
        // first search is given, is taken here.
        B::search(design.search(), &B::view(design.design()), "new", None, 1)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Two exports of one design joined, as `host` writes and says it (interface 11, section 6a).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Joined {
    /// The text of the file they make; none while a conflict has no answer.
    pub text: Option<String>,
    /// Each conflict with no answer: its id, and the question.
    pub conflicts: Vec<(String, String)>,
    /// How many changes were taken from the one side that made them.
    pub taken: usize,
    /// What a person is told beside it.
    pub notes: Vec<String>,
}

/// Join the exports `ours` and `theirs`, which both come from `base`, each the text of its file; `base` is empty when the
/// file is new on both sides. `decided` says which side a conflict takes, by its id: `base`, `ours` or `theirs`.
pub fn join(
    base: &str,
    ours: &str,
    theirs: &str,
    decided: &[(String, String)],
) -> Result<Joined, String> {
    let read = |name: &str, text: &str| {
        ExportDocument::from_text(text)
            .map_err(|e| format!("{name} is not a flo2-core or reflow2 export: {e}"))
    };
    let base = read("base", if base.trim().is_empty() { "{}" } else { base })?;
    let (ours, theirs) = (read("ours", ours)?, read("theirs", theirs)?);
    let mut answers = BTreeMap::new();
    for (id, side) in decided {
        let taken = Side::named(side)
            .ok_or_else(|| format!("{id} is answered {side:?}: say base, ours or theirs"))?;
        if answers
            .insert(id.clone(), taken)
            .is_some_and(|before| before != taken)
        {
            return Err(format!("{id} is answered twice, differently"));
        }
    }
    let merged = exchange::merge(&base, &ours, &theirs, &answers)?;
    let mut notes = Vec::new();
    for (name, document) in [("base", &base), ("ours", &ours), ("theirs", &theirs)] {
        if document.verify_content_hash() == Some(false) {
            notes.push(format!("{name} does not match its own content_hash: it was changed by hand, or joined line by line"));
        }
    }
    notes.extend(
        merged
            .links_left_out
            .iter()
            .map(|link| format!("left out with the record at its end: {link}")),
    );
    Ok(Joined {
        text: merged
            .document
            .map(|d| d.to_file_text())
            .transpose()
            .map_err(|e| e.to_string())?,
        conflicts: merged
            .conflicts
            .into_iter()
            .map(|c| (c.id, c.question))
            .collect(),
        taken: merged.taken,
        notes,
    })
}
