//! A design read from its export file, for a call on a person's own machine that reads the designs a design pins
//! (interface 8, sections 2 and 5; build 8, step 12). `host` opens the file and keeps what was read; `exchange` says
//! what a document is, and `host` may use neither it nor `graph`, so the two asks are here and `callpath` hands them
//! on, as it does the one that puts a design together.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/tracked.rs` (`read`) and `upstream.rs` (`observe_one`).

use exchange::{Asks, ExportDocument, ImportOptions, ItemLayout};
use graph::Record;
use hub::finder::Exported;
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
        Exported {
            graph_id: self.0.graph_id.clone(),
            content_hash: self.0.compute_content_hash(),
            ids: self.0.nodes.iter().map(|n| n.node_id.clone()).collect(),
            pins: self.pins(),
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
