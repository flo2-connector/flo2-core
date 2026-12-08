//! What the exchange checks share: a small design written through ordinary batches, and the import and export
//! as the handlers call them.

#![allow(dead_code)]

use std::time::Duration;

use exchange::{ExchangeError, ExportDocument, ImportOptions, ImportReport};
use graph::{Design, Expect, Properties, Reader as _, WriterFacts, props};

pub const WAIT: Duration = Duration::from_secs(10);

pub fn empty() -> Design {
    Design::in_memory("1111111111111111", "an empty design").unwrap()
}

pub fn put(design: &Design, records: &[(&str, &str, Properties)], links: &[(&str, &str, &str)]) {
    let mut batch = design.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    for (t, id, p) in records {
        batch.put_record(t, id, p.clone(), Expect::Either).unwrap();
    }
    for (t, from, to) in links {
        batch.put_link(t, from, to, Properties::new()).unwrap();
    }
    batch.commit().unwrap();
}

/// reflow2's `a_design` in its export tests: a project, a requirement it contains, a capability that satisfies
/// it and is allocated to a component, and a file that realizes the capability, pinned by a checksum.
pub fn a_design() -> Design {
    let design = Design::in_memory("2222222222222222", "Weather station").unwrap();
    put(
        &design,
        &[
            ("Project", "proj:p", props! {"name" => "Weather station"}),
            (
                "Requirement",
                "req:offline",
                props! {"name" => "Offline", "statement" => "Must work without a network.", "status" => "accepted"},
            ),
            (
                "Capability",
                "cap:read",
                props! {"name" => "Read sensors", "description" => "polls the sensors"},
            ),
            (
                "Component",
                "cmp:node",
                props! {"name" => "Outdoor node", "purpose" => "the outdoor unit", "level" => "subsystem"},
            ),
            (
                "Artifact",
                "art:read",
                props! {"name" => "reading.py", "location" => "src/reading.py", "artifact_type" => "code", "checksum" => "sha256:abc"},
            ),
        ],
        &[
            ("SATISFIES", "cap:read", "req:offline"),
            ("ALLOCATED_TO", "cap:read", "cmp:node"),
            ("CONTAINS", "proj:p", "req:offline"),
            ("REALIZES", "art:read", "cap:read"),
        ],
    );
    design
}

pub fn export(design: &Design) -> ExportDocument {
    exchange::export(&design.view(), &design.identity().id, false).unwrap()
}

pub fn import(design: &Design, doc: &ExportDocument) -> Result<ImportReport, ExchangeError> {
    import_with(design, doc, ImportOptions::default())
}

pub fn import_with(
    design: &Design,
    doc: &ExportDocument,
    options: ImportOptions,
) -> Result<ImportReport, ExchangeError> {
    exchange::import(design, doc, options, WriterFacts::nobody("a test"), WAIT)
}

pub fn doc(text: &str) -> ExportDocument {
    ExportDocument::from_text(text).unwrap()
}

pub fn commit_number(design: &Design) -> graph::CommitNumber {
    design.view().commit_number()
}

pub fn holds(design: &Design, record_type: &str, id: &str) -> bool {
    design.view().record(record_type, id).unwrap().is_some()
}
