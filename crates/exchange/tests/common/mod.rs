//! What the exchange checks share: a small design written through ordinary batches, and the import and export
//! as the handlers call them.

#![allow(dead_code)]

use std::time::Duration;

use exchange::{EarlierContent, ExchangeError, ExportDocument, ImportOptions, ImportReport};
use graph::{Design, Expect, Properties, Reader as _, WriterFacts, props};

/// The type of the one record holding `id`: a link is put with each end's type (owner's word of 2026-12-08).
fn type_of<R: graph::Reader + ?Sized>(reader: &R, id: &str) -> String {
    match reader.record_by_id(id).unwrap() {
        graph::ById::One(record) => record.record_type,
        other => panic!("{id} is not held by one record: {other:?}"),
    }
}

pub const WAIT: Duration = Duration::from_secs(10);

pub fn empty() -> Design {
    Design::in_memory(schema::the_schema(), "1111111111111111", "an empty design").unwrap()
}

pub fn put(design: &Design, records: &[(&str, &str, Properties)], links: &[(&str, &str, &str)]) {
    let mut batch = design.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    for (t, id, p) in records {
        batch.put_record(t, id, p.clone(), Expect::Either).unwrap();
    }
    for (t, from, to) in links {
        let (ft, tt) = (type_of(&batch, from), type_of(&batch, to));
        batch
            .put_link(t, &ft, from, &tt, to, Properties::new())
            .unwrap();
    }
    batch.commit().unwrap();
}

/// reflow2's `a_design` in its export tests: a project, a requirement it contains, a capability that satisfies
/// it and is allocated to a component, and a file that realizes the capability, pinned by a checksum.
pub fn a_design() -> Design {
    let design =
        Design::in_memory(schema::the_schema(), "2222222222222222", "Weather station").unwrap();
    fill(&design);
    design
}

/// `a_design` with a clock that stands still at `time`, set before anything is written: every record's created
/// and changed time is `time`, so two such designs export alike with `stamps`.
pub fn a_design_at(time: &'static str) -> Design {
    let design =
        Design::in_memory(schema::the_schema(), "2222222222222222", "Weather station").unwrap();
    design.set_clock(std::sync::Arc::new(move || time.to_string()));
    fill(&design);
    design
}

/// The records and links of `a_design`, written into `design`.
fn fill(design: &Design) {
    put(
        design,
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
}

pub fn export(design: &Design) -> ExportDocument {
    exchange::export(&design.view(), &design.identity().id, false).unwrap()
}

/// The table of which stored values settle intent these tests hand an import: none. The table is `kinds`', which
/// `exchange` may not use (owner's word of 2026-12-08); `tools`' tests import with it, where it is handed in.
pub const NO_SETTLING: &[exchange::SettleRule] = &[];

/// The keeping of a record's earlier content these tests hand an import: it stores nothing, and answers what `kinds`'
/// would, with a name made of the record's id. `tools`' tests import with `kinds`' own.
pub fn kept_by_a_stand_in(
    _: &mut graph::Batch,
    prior: &graph::Record,
    now: &Properties,
) -> Result<EarlierContent, graph::GraphError> {
    let lost = |(name, was): (&String, &graph::Value)| now.get(name) != Some(was);
    Ok(match prior.properties.iter().any(lost) {
        true => EarlierContent::KeptIn(vec![format!("kept:{}", prior.id)]),
        false => EarlierContent::NothingReplaced,
    })
}

pub fn import(design: &Design, doc: &ExportDocument) -> Result<ImportReport, ExchangeError> {
    import_with(design, doc, ImportOptions::default())
}

pub fn import_with(
    design: &Design,
    doc: &ExportDocument,
    options: ImportOptions,
) -> Result<ImportReport, ExchangeError> {
    exchange::import(
        design,
        doc,
        options,
        NO_SETTLING,
        &mut kept_by_a_stand_in,
        WriterFacts::nobody("a test"),
        WAIT,
    )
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
