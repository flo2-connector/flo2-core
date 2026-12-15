// From reflow2 0.105.0 crates/reflow2-core/src/export.rs (`export_graph_carrying`): every record of every type,
// each one's links, sorted; an artifact's checksum left out while it equals its current acceptance; the note; the
// hash. Read from one view, where reflow2 held the design's one lock.
//! Writing the document from one view (detailed design 8, file `export.rs`; interface 11, section 3).

use schema::names;
use std::collections::BTreeMap;

use graph::{Properties, Reader, STAMP_CHANGED, STAMP_CREATED, Value};

use crate::ExchangeError;
use crate::document::{ExportDocument, ExportedEdge, ExportedNode, Stamp, current_acceptances};

/// The whole design as of `view`'s commit, as one document: records of every type the schema declares (types by
/// name, records by id), each record's links (by type and ends), an artifact's checksum left out while it equals
/// its current acceptance, the note that says so, and the content hash. A record's times are carried only with
/// `stamps`. The view makes no writer wait.
pub fn export(
    view: &impl Reader,
    graph_id: &str,
    stamps: bool,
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
            }
            nodes.push(ExportedNode {
                node_type: record.record_type,
                node_id: record.id,
                properties: record.properties,
                stamps: carried,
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
