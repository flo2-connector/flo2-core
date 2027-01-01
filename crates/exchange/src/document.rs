// From reflow2 0.105.0 crates/reflow2-core/src/export.rs (`GraphExport`, `ExportedNode`, `ExportedEdge`, `TakenAt`,
// `compute_content_hash`, `chain_after`, `note_what_the_records_leave_out`, `current_acceptances`) and
// provenance.rs (`GraphStamp`, `is_newer`, `version_key`).
//! The export document: its fields, reading it, writing it in reflow2's order, and its content hash (detailed
//! design 8, file `document.rs`; interface 11, section 2).
//!
//! reflow2 writes the file through `serde_json::Value`, whose map keeps its names sorted, so every object in the
//! file has its names in sorted order. Here each object's fields are declared in that sorted order and written
//! directly, which gives the same bytes without building the whole document a second time as a `Value`.

use schema::names;
use std::collections::BTreeMap;
use std::io;

use graph::{Properties, STAMP_NAMES, Value};
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use sha2::{Digest, Sha256};

/// The reflow2 version whose file and schema flo2-core keeps: the version a stamp names, and the one a file's
/// stamp is compared with on import.
// The stamp names reflow2 0.105.0, the version whose file and schema flo2-core keeps, and not flo2-core's own
// version (interface 11, the `stamp` field). With its own, every file reflow2 writes would read as written by a
// later version and be refused without `accept_newer`; with 0.105.0 the two programs' files of one design stay
// byte-equal.
pub const READS_AND_WRITES_AS: &str = "0.105.0";

/// The key of [`ARTIFACT_CHECKSUMS_NOTE`] in `reading_notes`.
pub(crate) const ARTIFACT_CHECKSUMS_NOTE_KEY: &str = "artifact_checksums";

/// What a reader of the file is told when the export left an artifact's checksum off its record (reflow2's
/// words).
pub(crate) const ARTIFACT_CHECKSUMS_NOTE: &str = "An Artifact whose record here has no `checksum` may still have one. \
     An accepted checksum is written once, on the CHANGED edge from the change that accepted it \
     (`checksum_after`, with its `checksum_basis`), and left off the Artifact's record while the \
     two are equal. The current one is on the CHANGED edge into the Artifact with the highest \
     `accepted_seq` (ties go to the smaller change id). reflow2's import puts it back on the \
     record, and the reflow2 kit's tools/design_io.py `current_acceptances` applies the same rule \
     to this file. A checksum still on a record is one that differs from its acceptance, or that \
     no change accepted.";

/// Where an export was taken: a branch and a commit. flo2-core writes none (git is not carried, detailed design 8,
/// choice X3) and keeps one a file holds.
// `taken_at` is reflow2 0.105.0's: the working tree's branch, commit and whether it was dirty, written only by the
// layer that reads git. It is kept in reflow2's shape, read from a file that has one, and never made here
// (interface 11, the `taken_at` field).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakenAt {
    /// The branch checked out, or none on a detached head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// The commit the tree was at.
    pub commit: String,
    /// Whether the tree held other uncommitted work.
    #[serde(default)]
    pub dirty: bool,
}

/// Which program and version wrote a file, and the schema it knew. Fields in sorted order, as the file has them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    /// The link types' names, sorted.
    #[serde(default)]
    pub edge_type_names: Option<Vec<String>>,
    /// How many link types.
    pub edge_types: usize,
    /// Each record property's allowed values, as `Type.property`, sorted; a property with none is left out.
    #[serde(default)]
    pub enum_values: Option<BTreeMap<String, Vec<String>>>,
    /// The record types' names, sorted.
    #[serde(default)]
    pub node_type_names: Option<Vec<String>>,
    /// How many record types.
    pub node_types: usize,
    /// The file format's version: the reflow2 version whose file this is, which reflow2 compares with its own when
    /// it reads one. flo2-core writes reflow2 0.105.0's file, so it writes 0.105.0 here.
    pub reflow2_version: String,
    /// The schema version. Written and read, and compared with nothing (interface 11, section 4, rule 10).
    pub schema_version: u32,
    /// The program and version that wrote the file, when it says. flo2-core always says; reflow2 0.105.0 does not,
    /// and reads a file that does (tested 2026-12-06). Outside the content hash, as the whole stamp is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_by: Option<WrittenBy>,
}

/// The program that wrote a file, and its version. Fields in sorted order, as the file has them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrittenBy {
    /// The program's name.
    pub program: String,
    /// Its version.
    pub version: String,
}

impl WrittenBy {
    /// This program: flo2-core, at the version it was built as.
    pub(crate) fn this_program() -> WrittenBy {
        WrittenBy {
            program: "flo2-core".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

impl Stamp {
    /// The stamp this program writes: reflow2 0.105.0's file, with the schema it keeps, naming flo2-core as its writer.
    pub(crate) fn current() -> Stamp {
        Self::of_version(schema::the_schema().version())
    }

    /// The stamp of a design under `version` of the schema: that version's number, types and values, whatever the program
    /// knows beside them (detailed design 2, section 3).
    fn of_version(version: u32) -> Stamp {
        let schema = schema::the_schema();
        let has = |name: &&str| schema.since(name).is_some_and(|since| since <= version);
        let names = |all: &mut dyn Iterator<Item = &str>| -> Vec<String> {
            all.filter(has).map(str::to_string).collect()
        };
        let node_type_names = names(&mut schema.record_types());
        let edge_type_names = names(&mut schema.link_types());
        let mut enum_values = BTreeMap::new();
        for type_name in &node_type_names {
            let Some(def) = schema.record_type(type_name) else {
                continue;
            };
            for (property, d) in &def.properties {
                if let Some(values) = &d.values {
                    if values.is_empty() {
                        continue;
                    }
                    let mut sorted = values.clone();
                    sorted.sort();
                    enum_values.insert(format!("{type_name}.{property}"), sorted);
                }
            }
        }
        Stamp {
            edge_types: edge_type_names.len(),
            node_types: node_type_names.len(),
            edge_type_names: Some(edge_type_names),
            enum_values: Some(enum_values),
            node_type_names: Some(node_type_names),
            reflow2_version: READS_AND_WRITES_AS.to_string(),
            schema_version: version,
            written_by: Some(WrittenBy::this_program()),
        }
    }
}

/// A version as a comparable key (`"0.61.1"` is `[0, 61, 1]`); a segment's leading digits only, none read as 0.
pub(crate) fn version_key(v: &str) -> Vec<u64> {
    v.trim()
        .split('.')
        .map(|seg| {
            seg.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}

/// Whether `candidate` is a strictly later version than `than`.
pub(crate) fn is_newer(candidate: &str, than: &str) -> bool {
    version_key(candidate) > version_key(than)
}

/// Who a record or a link was last written for, and the agent it went through, as a file says it: a member beside the
/// properties, `last_written`, there only when somebody is known and only when the export was asked for it. It is outside the
/// content hash, so that a program which does not know the member, reflow2 among them, leaves it out and still finds the
/// hash right (interface 11, section 3, rule 4).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrittenFor {
    /// The person's id.
    #[serde(rename = "for", default, skip_serializing_if = "Option::is_none")]
    pub writes_for: Option<String>,
    /// The agent's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through: Option<String>,
}

/// A record, as a file holds it. On disk the times (`server_created_at`, `server_changed_at`, `server_seal`, and
/// flo2-core's own `server_words_changed_at` and `server_answered_at`) sit in its properties; here they are held
/// apart, in `stamps`, so nothing that reads a record's properties sees a time as content.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedNode {
    /// Its type.
    pub node_type: String,
    /// Its id.
    pub node_id: String,
    /// Its properties, without the times.
    pub properties: Properties,
    /// The times it carried, as the file stated them.
    pub stamps: Properties,
    /// Who it was last written for, where the file says.
    pub last_written: Option<WrittenFor>,
}

#[derive(Deserialize)]
struct NodeOnDisk {
    node_type: String,
    node_id: String,
    #[serde(default)]
    properties: Properties,
    #[serde(default)]
    last_written: Option<WrittenFor>,
}

impl ExportedNode {
    /// A record from properties as a file holds them: any time among them is moved into `stamps`.
    pub(crate) fn from_disk(
        node_type: String,
        node_id: String,
        mut properties: Properties,
    ) -> Self {
        let mut stamps = Properties::new();
        for k in STAMP_NAMES {
            if let Some(v) = properties.remove(k) {
                stamps.insert(k.to_string(), v);
            }
        }
        ExportedNode {
            node_type,
            node_id,
            properties,
            stamps,
            last_written: None,
        }
    }
}

impl<'de> Deserialize<'de> for ExportedNode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let n = NodeOnDisk::deserialize(d)?;
        Ok(ExportedNode {
            last_written: n.last_written,
            ..ExportedNode::from_disk(n.node_type, n.node_id, n.properties)
        })
    }
}

/// A record's properties with its times put back among them, names sorted.
struct OnDiskProperties<'a> {
    properties: &'a Properties,
    stamps: &'a Properties,
}

impl Serialize for OnDiskProperties<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.stamps.is_empty() {
            return self.properties.serialize(s);
        }
        let merged: BTreeMap<&str, &Value> = self
            .properties
            .iter()
            .chain(self.stamps.iter())
            .map(|(k, v)| (k.as_str(), v))
            .collect();
        let mut map = s.serialize_map(Some(merged.len()))?;
        for (k, v) in merged {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

/// A record as it is written. Fields in sorted order, as the file has them.
#[derive(Serialize)]
struct NodeOut<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    last_written: Option<&'a WrittenFor>,
    node_id: &'a str,
    node_type: &'a str,
    properties: OnDiskProperties<'a>,
}

impl<'a> NodeOut<'a> {
    /// The record as its content is: without who wrote it last.
    fn content(node: &'a ExportedNode) -> Self {
        NodeOut {
            last_written: None,
            node_id: &node.node_id,
            node_type: &node.node_type,
            properties: OnDiskProperties {
                properties: &node.properties,
                stamps: &node.stamps,
            },
        }
    }
}

impl Serialize for ExportedNode {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        NodeOut {
            last_written: self.last_written.as_ref(),
            ..NodeOut::content(self)
        }
        .serialize(s)
    }
}

/// A link, as a file holds it. Fields in sorted order, as the file has them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportedEdge {
    /// Its type.
    pub edge_type: String,
    /// The id of the record it leaves.
    pub from_id: String,
    /// Who it was last written for, where the file says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_written: Option<WrittenFor>,
    /// Its properties.
    #[serde(default)]
    pub properties: Properties,
    /// The id of the record it enters.
    pub to_id: String,
}

/// A link as its content is: without who wrote it last. Fields in sorted order.
#[derive(Serialize)]
struct EdgeContent<'a> {
    edge_type: &'a str,
    from_id: &'a str,
    properties: &'a Properties,
    to_id: &'a str,
}

impl<'a> EdgeContent<'a> {
    fn of(edge: &'a ExportedEdge) -> Self {
        EdgeContent {
            edge_type: &edge.edge_type,
            from_id: &edge.from_id,
            properties: &edge.properties,
            to_id: &edge.to_id,
        }
    }
}

/// A whole design, as one document (interface 11, section 2). Fields in sorted order, as the file has them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportDocument {
    /// The SHA-256 of the design's content: its id, records and links. Absent in a file written before hashing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    /// Every link, by type and ends.
    #[serde(default)]
    pub edges: Vec<ExportedEdge>,
    /// The design's id; empty in a hand-written document.
    #[serde(default)]
    pub graph_id: String,
    /// Every record, types by name, records by id.
    #[serde(default)]
    pub nodes: Vec<ExportedNode>,
    /// The content hash of the file this one replaced, when it replaced one with other content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_content_hash: Option<String>,
    /// Notes for a reader of the file, by topic. Not part of the content hash.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reading_notes: BTreeMap<String, String>,
    /// Which program and version wrote it. May be absent in a file to be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamp: Option<Stamp>,
    /// Where it was taken, when a program that reads git wrote it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken_at: Option<TakenAt>,
}

/// A writer that feeds a hash.
struct HashWriter(Sha256);

impl io::Write for HashWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl ExportDocument {
    /// Say in the stamp which version of the schema the design is under. An export says the newest until it is told, because
    /// the version a store was made under is not in what a view reads. The stamp is outside the content hash.
    pub fn under_version(&mut self, version: u32) {
        self.stamp = Some(Stamp::of_version(version));
    }

    /// Read a document from JSON text.
    pub fn from_text(text: &str) -> Result<ExportDocument, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Read a document from a JSON object.
    pub fn from_object(
        object: serde_json::Map<String, serde_json::Value>,
    ) -> Result<ExportDocument, serde_json::Error> {
        serde_json::from_value(serde_json::Value::Object(object))
    }

    /// The document as a file holds it: pretty-printed, names sorted, with a closing newline.
    pub fn to_file_text(&self) -> Result<String, serde_json::Error> {
        let mut text = serde_json::to_string_pretty(self)?;
        text.push('\n');
        Ok(text)
    }

    /// The document as one JSON value, for a reply.
    pub fn to_value(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::to_value(self)
    }

    /// The content hash: `sha256:` and the SHA-256, in lower-case hex, of the compact JSON of the design's id,
    /// records and links, every name in sorted order. The stamp, the chain, the notes, `taken_at` and who
    /// wrote each record and link last are not in it; a record's times are, when the document carries them.
    pub fn compute_content_hash(&self) -> String {
        #[derive(Serialize)]
        struct Content<'a> {
            edges: Vec<EdgeContent<'a>>,
            graph_id: &'a str,
            nodes: Vec<NodeOut<'a>>,
        }
        let mut writer = HashWriter(Sha256::new());
        serde_json::to_writer(
            &mut writer,
            &Content {
                edges: self.edges.iter().map(EdgeContent::of).collect(),
                graph_id: &self.graph_id,
                nodes: self.nodes.iter().map(NodeOut::content).collect(),
            },
        )
        .expect("a document's content writes as JSON");
        let digest = writer.0.finalize();
        let mut hex = String::with_capacity(7 + 64);
        hex.push_str("sha256:");
        for b in digest {
            use std::fmt::Write as _;
            let _ = write!(hex, "{b:02x}");
        }
        hex
    }

    /// The content hash with every record's times left out, so a file made with `stamps` and one made without have the
    /// same when they hold the same design.
    pub fn hash_without_times(mut self) -> String {
        for node in &mut self.nodes {
            node.stamps.clear();
        }
        self.compute_content_hash()
    }

    /// The hash for the chain: the one the document holds, or worked out when it holds none.
    pub fn effective_content_hash(&self) -> String {
        self.content_hash
            .clone()
            .unwrap_or_else(|| self.compute_content_hash())
    }

    /// Whether the hash the document holds matches its content; `None` when it holds none.
    pub fn verify_content_hash(&self) -> Option<bool> {
        self.content_hash
            .as_ref()
            .map(|h| *h == self.compute_content_hash())
    }

    /// Whether the document has no stamp: written by hand or by another program.
    pub fn is_unstamped(&self) -> bool {
        self.stamp.is_none()
    }

    /// Link this document to the one it is about to replace: content changed, the chain advances to that one's
    /// hash; content unchanged, that one's own chain is kept, so an unchanged design writes the same bytes.
    pub fn chain_after(&mut self, predecessor: &ExportDocument) {
        let prev_hash = predecessor.effective_content_hash();
        let own = self.effective_content_hash();
        self.prev_content_hash = if own == prev_hash {
            predecessor.prev_content_hash.clone()
        } else {
            Some(prev_hash)
        };
    }

    /// Write `reading_notes` from what the document holds: the note on left-out checksums, present exactly when an
    /// artifact's record has no `checksum` and a link holds its current acceptance.
    pub(crate) fn note_what_the_records_leave_out(&mut self) {
        let current = current_acceptances(&self.edges);
        let left_off = self.nodes.iter().any(|n| {
            n.node_type == names::record::ARTIFACT
                && current.contains_key(&n.node_id)
                && !n.properties.contains_key("checksum")
        });
        if left_off {
            self.reading_notes.insert(
                ARTIFACT_CHECKSUMS_NOTE_KEY.to_string(),
                ARTIFACT_CHECKSUMS_NOTE.to_string(),
            );
        } else {
            self.reading_notes.remove(ARTIFACT_CHECKSUMS_NOTE_KEY);
        }
    }
}

/// For each artifact, the checksum its current acceptance carries and that acceptance's basis: among the `CHANGED`
/// links into it with `checksum_after`, the highest `accepted_seq` (none reads as 0), ties to the smaller change id.
pub(crate) fn current_acceptances(
    edges: &[ExportedEdge],
) -> BTreeMap<String, (String, Option<String>)> {
    let mut best: BTreeMap<String, (i64, &str, String, Option<String>)> = BTreeMap::new();
    for e in edges.iter().filter(|e| e.edge_type == names::link::CHANGED) {
        let Some(checksum) = e.properties.get("checksum_after").and_then(Value::as_str) else {
            continue;
        };
        let seq = e
            .properties
            .get("accepted_seq")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let basis = e
            .properties
            .get("checksum_basis")
            .and_then(Value::as_str)
            .map(str::to_string);
        let better = match best.get(&e.to_id) {
            None => true,
            Some((s, from, _, _)) => seq > *s || (seq == *s && e.from_id.as_str() < *from),
        };
        if better {
            best.insert(
                e.to_id.clone(),
                (seq, e.from_id.as_str(), checksum.to_string(), basis),
            );
        }
    }
    best.into_iter()
        .map(|(id, (_, _, checksum, basis))| (id, (checksum, basis)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::props;

    fn a_document() -> ExportDocument {
        ExportDocument {
            content_hash: None,
            edges: vec![ExportedEdge {
                edge_type: "SATISFIES".into(),
                from_id: "cap:a".into(),
                last_written: None,
                properties: Properties::new(),
                to_id: "req:a".into(),
            }],
            graph_id: "g".into(),
            nodes: vec![ExportedNode::from_disk(
                "Requirement".into(),
                "req:a".into(),
                props! {"name" => "A", "server_created_at" => "2026-01-01T00:00:00.000000Z", "statement" => "S"},
            )],
            prev_content_hash: None,
            reading_notes: BTreeMap::new(),
            stamp: None,
            taken_at: None,
        }
    }

    #[test]
    fn a_record_s_times_are_held_apart_and_written_back_among_its_properties_in_order() {
        let doc = a_document();
        assert!(doc.nodes[0].stamps.contains_key("server_created_at"));
        assert!(!doc.nodes[0].properties.contains_key("server_created_at"));
        let text = serde_json::to_string(&doc.nodes[0]).unwrap();
        assert_eq!(
            text,
            r#"{"node_id":"req:a","node_type":"Requirement","properties":{"name":"A","server_created_at":"2026-01-01T00:00:00.000000Z","statement":"S"}}"#
        );
    }

    /// A design under the first version of the schema says so in its file, and names no type that came later; the hash, which is
    /// of the content, is the same.
    #[test]
    fn a_stamp_says_the_version_the_design_is_under_with_its_types() {
        let mut doc = a_document();
        let hash = doc.compute_content_hash();
        let mut said = |version| {
            doc.under_version(version);
            let stamp = doc.stamp.as_ref().expect("a stamp");
            let text = serde_json::to_string(stamp).expect("written");
            (
                stamp.schema_version,
                text.contains("\"Risk\""),
                doc.compute_content_hash(),
            )
        };
        assert_eq!(said(1), (1, false, hash.clone()));
        assert_eq!(said(2), (2, true, hash));
    }

    #[test]
    fn the_hash_is_of_the_compact_sorted_content_as_reflow2_works_it_out() {
        let doc = a_document();
        let text = serde_json::to_string(&serde_json::json!({
            "edges": doc.edges,
            "graph_id": doc.graph_id,
            "nodes": doc.nodes,
        }))
        .unwrap();
        let digest = Sha256::digest(text.as_bytes());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(doc.compute_content_hash(), format!("sha256:{hex}"));
    }

    #[test]
    fn the_file_is_the_sorted_pretty_json_with_a_closing_newline() {
        let mut doc = a_document();
        doc.stamp = Some(Stamp::current());
        doc.content_hash = Some(doc.compute_content_hash());
        let text = doc.to_file_text().unwrap();
        assert!(text.ends_with("}\n"));
        let through_value = format!(
            "{}\n",
            serde_json::to_string_pretty(&serde_json::to_value(&doc).unwrap()).unwrap()
        );
        assert_eq!(text, through_value, "the same bytes as reflow2's way");
        let back = ExportDocument::from_text(&text).unwrap();
        assert_eq!(back, doc);
    }

    #[test]
    fn versions_compare_by_their_numbers() {
        assert!(is_newer("0.106.0", "0.105.0"));
        assert!(is_newer("1.0.0", "0.105.0"));
        assert!(!is_newer("0.105.0", "0.105.0"));
        assert!(!is_newer("0.78.0", "0.105.0"));
        assert!(!is_newer("unstamped", "0.105.0"));
        assert_eq!(version_key("0.105.0-rc1"), vec![0, 105, 0]);
    }

    #[test]
    fn the_current_acceptance_is_the_highest_sequence_ties_to_the_smaller_change() {
        let changed = |from: &str, seq: i64, sum: &str| ExportedEdge {
            edge_type: names::link::CHANGED.into(),
            from_id: from.into(),
            last_written: None,
            properties: props! {"accepted_seq" => seq, "checksum_after" => sum},
            to_id: "art:a".into(),
        };
        let edges = vec![
            changed("chg:b", 2, "sha256:b"),
            changed("chg:a", 2, "sha256:a"),
            changed("chg:c", 1, "sha256:c"),
        ];
        let current = current_acceptances(&edges);
        assert_eq!(current["art:a"], ("sha256:a".to_string(), None));
    }
}
