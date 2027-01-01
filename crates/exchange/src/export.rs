// From reflow2 0.105.0 crates/reflow2-core/src/export.rs (`export_graph_carrying`): every record of every type,
// each one's links, sorted; an artifact's checksum left out while it equals its current acceptance; the note; the
// hash. Read from one view, where reflow2 held the design's one lock.
//! Writing the document from one view (detailed design 8, file `export.rs`; interface 11, section 3).

use schema::names;
use std::collections::BTreeMap;

use graph::{
    LastWriter, Properties, Reader, STAMP_ANSWERED, STAMP_CHANGED, STAMP_CREATED, STAMP_WORDS,
    Value,
};

use crate::ExchangeError;
use crate::document::{
    ExportDocument, ExportedEdge, ExportedNode, Stamp, WrittenFor, current_acceptances,
};

/// The whole design as of `view`'s commit, as one document: records of every type the schema declares (types by
/// name, records by id), each record's links (by type and ends), an artifact's checksum left out while it equals
/// its current acceptance, the note that says so, and the content hash. A record's times are carried only with
/// `stamps`, and then the two reflow2 0.105.0 writes and no other: the document is reflow2's, byte for byte. The
/// view makes no writer wait.
pub fn export(
    view: &impl Reader,
    graph_id: &str,
    stamps: bool,
) -> Result<ExportDocument, ExchangeError> {
    export_carrying(view, graph_id, stamps, false)
}

/// [`export`] with `stamps`, and beside the two times reflow2 0.105.0 writes the two it does not know: when each
/// record's words last changed and when it last answered, on a record that holds them (interface 11, section 3,
/// rule 4). They ride where the older two do, inside the record and inside the content hash. For a copy of a
/// design that flo2-core is to read back; reflow2 would keep the two as properties of the record.
pub fn export_with_words_and_answers(
    view: &impl Reader,
    graph_id: &str,
) -> Result<ExportDocument, ExchangeError> {
    export_carrying(view, graph_id, true, true)
}

/// Say in `document`, an export of the design `view` reads, who each record and link was last written for and through which
/// agent, as `last_written` beside its properties; one nobody is known for gets none. The content hash stays what it was
/// (interface 11, section 3, rule 4).
pub fn name_last_writers(
    view: &impl Reader,
    document: &mut ExportDocument,
) -> Result<(), ExchangeError> {
    let said = |writer: Option<LastWriter>| {
        writer.filter(|w| !w.is_unknown()).map(|writer| WrittenFor {
            writes_for: writer.writes_for,
            through: writer.acting_agent,
        })
    };
    for node in &mut document.nodes {
        node.last_written = said(view.record_writer(&node.node_type, &node.node_id)?);
    }
    for edge in &mut document.edges {
        edge.last_written = said(view.link_writer(&edge.edge_type, &edge.from_id, &edge.to_id)?);
    }
    Ok(())
}

/// What a design's content comes to: its fingerprint, and how many records it is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    /// The content hash of the design's export without its records' times (interface 11, rule 3).
    pub content_hash: String,
    /// How many records the design holds.
    pub records: usize,
}

/// The content fingerprint of the design `view` reads, whose id is `graph_id`: worked out from its content as it
/// stands, as an export of it would be, and never a hash that was written down. `hub` asks it to say whether a
/// pinned design has moved (interface 8, section 8; detailed design 9, choice H4). It goes through the one function
/// that makes an export, so the two cannot come to differ, and holds that export while it is worked out.
pub fn fingerprint(view: &impl Reader, graph_id: &str) -> Result<Fingerprint, ExchangeError> {
    let doc = export(view, graph_id, false)?;
    Ok(Fingerprint {
        content_hash: doc.effective_content_hash(),
        records: doc.nodes.len(),
    })
}

/// The export, with a record's created and changed times when `stamps`, and its words and answer times too when
/// `words_and_answers`, which is read only with `stamps`.
fn export_carrying(
    view: &impl Reader,
    graph_id: &str,
    stamps: bool,
    words_and_answers: bool,
) -> Result<ExportDocument, ExchangeError> {
    let schema = schema::the_schema();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for record_type in schema.record_types() {
        let mut found: Vec<graph::Record> = view
            .records_of_type(record_type)?
            .collect::<Result<_, _>>()?;
        found.sort_by(|a, b| a.id.cmp(&b.id));
        for record in found {
            for link in view.links_out(&record.id, None)? {
                let link = link?;
                edges.push(ExportedEdge {
                    edge_type: link.link_type,
                    from_id: link.from,
                    last_written: None,
                    properties: link.properties,
                    to_id: link.to,
                });
            }
            let mut carried = Properties::new();
            if stamps && let Some(times) = view.stamps(record_type, &record.id)? {
                if let Some(created) = times.created {
                    carried.insert(STAMP_CREATED.to_string(), Value::String(created));
                }
                if let Some(changed) = times.changed {
                    carried.insert(STAMP_CHANGED.to_string(), Value::String(changed));
                }
                // The two times reflow2 0.105.0 does not know ride where the two it knows do, and only when they
                // are asked for by name (interface 11, section 3, rule 4): an export with `stamps` alone is the
                // file reflow2 writes and reads, whatever times the records hold.
                if words_and_answers {
                    if let Some(words) = times.words {
                        carried.insert(STAMP_WORDS.to_string(), Value::String(words));
                    }
                    if let Some(answered) = times.answered {
                        carried.insert(STAMP_ANSWERED.to_string(), Value::String(answered));
                    }
                }
            }
            nodes.push(ExportedNode {
                node_type: record.record_type,
                node_id: record.id,
                properties: record.properties,
                stamps: carried,
                last_written: None,
            });
        }
    }
    edges.sort_by(|a, b| {
        a.edge_type
            .cmp(&b.edge_type)
            .then(a.from_id.cmp(&b.from_id))
            .then(a.to_id.cmp(&b.to_id))
    });
    leave_out_accepted_checksums(&mut nodes, &edges);
    let mut doc = ExportDocument {
        content_hash: None,
        edges,
        graph_id: graph_id.to_string(),
        nodes,
        prev_content_hash: None,
        reading_notes: BTreeMap::new(),
        stamp: Some(Stamp::current()),
        taken_at: None,
    };
    doc.note_what_the_records_leave_out();
    doc.content_hash = Some(doc.compute_content_hash());
    Ok(doc)
}

/// An artifact's `checksum` is written once, on the change that accepted it, and left off the record while the
/// two are equal; its `checksum_basis` with it when that is equal too. A record that disagrees keeps its own.
fn leave_out_accepted_checksums(nodes: &mut [ExportedNode], edges: &[ExportedEdge]) {
    let current = current_acceptances(edges);
    for n in nodes
        .iter_mut()
        .filter(|n| n.node_type == names::record::ARTIFACT)
    {
        let Some((checksum, basis)) = current.get(&n.node_id) else {
            continue;
        };
        if n.properties.get("checksum").and_then(Value::as_str) != Some(checksum.as_str()) {
            continue;
        }
        n.properties.remove("checksum");
        if basis.is_some()
            && n.properties.get("checksum_basis").and_then(Value::as_str) == basis.as_deref()
        {
            n.properties.remove("checksum_basis");
        }
    }
}
