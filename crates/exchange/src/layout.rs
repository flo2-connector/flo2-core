// From reflow2 0.105.0 crates/reflow2-core/src/item_layout.rs (`DesignStamp`, `ItemFile`, `parse_item`, `assemble`).
//! A design laid out as one file for each record and each link, which is how reflow2 0.105.0 saves one so that git
//! merges it: made into the document the single file would hold (interface 11, section 2; detailed design 8, file
//! `layout.rs`). Nothing here opens a file: each is handed in with its place in the folder.
//!
//! `design.json` holds the design's id; each file under `nodes/` one record, and each under `edges/` one link, with a
//! hash of its own content and the one it replaced. As in reflow2, what a file holds says what it is, and not where it
//! sits.
//!
//! reflow2 also works out whether each file matches its own hash and sits where its content belongs, and says so in an
//! import's report and in its gate. It reads a pinned design without either, so neither is worked out here.

use std::collections::BTreeMap;

use graph::Properties;
use serde::Deserialize;

use crate::document::{ExportDocument, ExportedEdge, ExportedNode};

/// The file that names the design.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DesignStamp {
    graph_id: String,
    // Compared with nothing, as an export's is (interface 11, section 4, rule 10); but a file without it, or with
    // another kind of value there, is no stamp.
    #[serde(rename = "schema_version")]
    _schema_version: u32,
    #[serde(default, rename = "migrated_from")]
    _migrated_from: Option<String>,
}

/// The file of one record or one link. A name this does not know is refused, as in reflow2, for it would be dropped.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemFile {
    #[serde(default)]
    node_type: Option<String>,
    #[serde(default)]
    node_id: Option<String>,
    #[serde(default)]
    edge_type: Option<String>,
    #[serde(default)]
    from_id: Option<String>,
    #[serde(default)]
    to_id: Option<String>,
    #[serde(default)]
    properties: Properties,
    #[serde(default, rename = "content_hash")]
    _content_hash: Option<String>,
    #[serde(default, rename = "prev_item_hash")]
    _prev_item_hash: Option<String>,
}

/// How many of the items two files hold are named.
const NAMED: usize = 5;

/// A design laid out as one file for each record and each link, taken in file by file.
#[derive(Debug, Default)]
pub struct ItemLayout {
    graph_id: String,
    nodes: BTreeMap<(String, String), ExportedNode>,
    edges: BTreeMap<(String, String, String), ExportedEdge>,
    /// Where each item was found, by the words that name it.
    found: BTreeMap<String, String>,
    twice: Vec<String>,
}

impl ItemLayout {
    /// Take the design's id from `stamp`, the content of `design.json`; without it the document names no design. Fails
    /// with where it stops being one.
    pub fn name(&mut self, stamp: &[u8]) -> Result<(), serde_json::Error> {
        let stamp: DesignStamp = serde_json::from_slice(stamp)?;
        self.graph_id = stamp.graph_id;
        Ok(())
    }

    /// Take in the file at `place` in the folder, which holds `content`. Fails, in reflow2's words, when it holds
    /// neither a record nor a link.
    pub fn add(&mut self, place: &str, content: &[u8]) -> Result<(), String> {
        let file: ItemFile = serde_json::from_slice(content)
            .map_err(|e| format!("{place} is not a flo2-core or reflow2 item file: {e}"))?;
        let ends = (
            file.node_type,
            file.node_id,
            file.edge_type,
            file.from_id,
            file.to_id,
        );
        let name = match &ends {
            (Some(node_type), Some(id), None, None, None) => format!("{node_type} {id}"),
            (None, None, Some(edge_type), Some(from), Some(to)) => {
                format!("{edge_type} {from} -> {to}")
            }
            _ => {
                return Err(format!(
                    "{place} is neither a node (node_type + node_id) nor an edge (edge_type + from_id + to_id)"
                ));
            }
        };
        if let Some(first) = self.found.insert(name.clone(), place.to_string()) {
            self.twice.push(format!("{name} in {first} and {place}"));
            return Ok(());
        }
        match ends {
            (Some(node_type), Some(id), ..) => {
                let node = ExportedNode::from_disk(node_type, id, file.properties);
                self.nodes
                    .insert((node.node_type.clone(), node.node_id.clone()), node);
            }
            (.., Some(edge_type), Some(from_id), Some(to_id)) => {
                let key = (edge_type.clone(), from_id.clone(), to_id.clone());
                self.edges.insert(
                    key,
                    ExportedEdge {
                        edge_type,
                        from_id,
                        last_written: None,
                        properties: file.properties,
                        to_id,
                    },
                );
            }
            _ => {}
        }
        Ok(())
    }

    /// The document, in the order an export has, so its content hash is the single file's. Fails, in reflow2's words,
    /// when two files hold one record or one link: to take either would drop the other.
    pub fn document(self) -> Result<ExportDocument, String> {
        if !self.twice.is_empty() {
            let more = match self.twice.len().saturating_sub(NAMED) {
                0 => String::new(),
                more => format!(" (+{more} more)"),
            };
            return Err(format!(
                "{} item(s) are held by two files, and choosing one would drop the other: {}{more}",
                self.twice.len(),
                self.twice[..self.twice.len().min(NAMED)].join(", ")
            ));
        }
        let mut document = ExportDocument {
            content_hash: None,
            edges: self.edges.into_values().collect(),
            graph_id: self.graph_id,
            nodes: self.nodes.into_values().collect(),
            prev_content_hash: None,
            reading_notes: BTreeMap::new(),
            stamp: None,
            taken_at: None,
        };
        document.note_what_the_records_leave_out();
        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAMP: &str = r#"{"graph_id": "g", "schema_version": 40}"#;

    fn layout() -> ItemLayout {
        let mut layout = ItemLayout::default();
        layout.name(STAMP.as_bytes()).unwrap();
        layout
    }

    /// Whatever order its files come in and wherever they sit, the document is the one a file of the same design
    /// holds, and so is its hash; what the files say of themselves is no part of it.
    #[test]
    fn the_document_is_the_single_files_in_whatever_order_and_place_the_files_come() {
        let file = ExportDocument::from_text(
            r#"{"graph_id": "g",
                "edges": [{"edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:a", "properties": {}}],
                "nodes": [{"node_type": "Capability", "node_id": "cap:a", "properties": {"name": "A", "weight": 1.0}},
                          {"node_type": "Requirement", "node_id": "req:a", "properties": {"server_seal": "s"}},
                          {"node_type": "Requirement", "node_id": "req:b"}]}"#,
        )
        .unwrap();
        let items = [
            (
                "nodes/z.json",
                r#"{"node_id": "req:b", "node_type": "Requirement"}"#,
            ),
            (
                "edges/00/0.json",
                r#"{"content_hash": "sha256:not this", "edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:a"}"#,
            ),
            (
                "nodes/Requirement/req%3Aa.json",
                r#"{"node_id": "req:a", "node_type": "Requirement", "prev_item_hash": "x",
                    "properties": {"server_seal": "s"}}"#,
            ),
            (
                "edges/a.json",
                r#"{"node_id": "cap:a", "node_type": "Capability", "properties": {"weight": 1.0, "name": "A"}}"#,
            ),
        ];
        let read = |items: &[(&str, &str)]| {
            let mut layout = layout();
            for (place, content) in items {
                layout.add(place, content.as_bytes()).unwrap();
            }
            layout.document().unwrap()
        };
        let forward = read(&items);
        assert_eq!(forward, file);
        assert_eq!(forward.compute_content_hash(), file.compute_content_hash());
        let mut backward = items;
        backward.reverse();
        assert_eq!(read(&backward), file);
    }

    #[test]
    fn what_is_no_stamp_no_item_or_an_item_twice_is_refused_in_reflow2s_words() {
        for stamp in [
            "",
            "{}",
            "[]",
            r#"{"graph_id": "g"}"#,
            r#"{"graph_id": "g", "schema_version": "40"}"#,
            r#"{"graph_id": "g", "schema_version": 40, "taken_at": {}}"#,
        ] {
            assert!(
                ItemLayout::default().name(stamp.as_bytes()).is_err(),
                "{stamp}"
            );
        }
        for (content, says) in [
            (
                "<<<<<<< ours",
                "nodes/a.json is not a flo2-core or reflow2 item file: ",
            ),
            (
                r#"{"node_id": "a", "node_type": "Requirement", "notes": ""}"#,
                "nodes/a.json is not a flo2-core or reflow2 item file: unknown field `notes`, expected one of `node_type`, `node_id`",
            ),
            (
                r#"{"node_id": "a"}"#,
                "nodes/a.json is neither a node (node_type + node_id) nor an edge (edge_type + from_id + to_id)",
            ),
            (
                r#"{"node_id": "a", "node_type": "Requirement", "to_id": "b"}"#,
                "nodes/a.json is neither a node",
            ),
        ] {
            let why = layout()
                .add("nodes/a.json", content.as_bytes())
                .unwrap_err();
            assert!(why.starts_with(says), "{why}");
        }
        let mut twice = layout();
        for n in 0..7 {
            for place in ["nodes/a", "nodes/b"] {
                let item = format!(r#"{{"node_id": "r{n}", "node_type": "T"}}"#);
                twice
                    .add(&format!("{place}{n}.json"), item.as_bytes())
                    .unwrap();
            }
        }
        let why = twice.document().unwrap_err();
        assert!(
            why.starts_with(
                "7 item(s) are held by two files, and choosing one would drop the other: \
                 T r0 in nodes/a0.json and nodes/b0.json, T r1 in "
            ) && why.ends_with("nodes/b4.json (+2 more)"),
            "{why}"
        );
    }
}
