// From reflow2 0.105.0 crates/reflow2-core/src/export.rs (`import_graph_with`, `import_document`, `ImportReport`,
// `ImportOptions`, `integrity_note`, `provenance_note`, `removed_note`), identity.rs (`adopt_on_import`,
// `would_adopt_on_import`), graph.rs (`holds_a_design`), intent.rs (`SettleWhen`, `newly_settles`,
// `more_than_a_proposal`, `approval_more_than_a_proposal`, `has_approver`; its `SETTLING` table is `kinds`',
// handed in) and reflow2-mcp settles.rs
// (`SettleWatch`). Written into one import batch, which only this module opens (interface 7, rule 4).
//! Reading a document into one import batch (detailed design 8, file `import.rs`; interface 11, section 4).
//!
//! reflow2's order of steps: the later-version refusal; the id an empty design takes; each record in the file's
//! order; the names that name nothing; each link; the paired properties and links brought into step; then, on any
//! fault, a check reports and an import is refused with nothing written. Every fault is collected.
//!
//! Two steps are not reflow2's (the owner's word of 2026-12-23; interface 10, section 8). Hidden characters are taken
//! out of each record's and link's texts as they are read, and an id that holds one is a fault (`clean.rs`). And once
//! the whole document is in the batch, what each record it changed held before is kept (`kept.rs`).

use schema::names;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

use graph::{
    ById, Design, GraphError, ImportWrite, ImportWriter, ImportedTimes, LastWriter, Properties,
    Reader, STAMP_ANSWERED, STAMP_CHANGED, STAMP_CREATED, STAMP_WORDS, StampOrigin, StopSignal,
    Value, WriterFacts,
};
use serde::Serialize;

use crate::ExchangeError;
use crate::clean::{HiddenCharacters, Taken, hidden_in_a_named_id, hidden_in_an_id};
use crate::conversions::{
    self, LinkKey, TakenAway, TwinRepairs, authored_roles, declared_refs, edge_rewrite_for,
    fill_accepted_checksum, named_replacement, normalize_authored_by, retired_node_type_hint,
    widen_whole_numbers,
};
use crate::document::{
    ExportDocument, ExportedEdge, READS_AND_WRITES_AS, WrittenFor, current_acceptances, is_newer,
};
use crate::kept::{Asks, KeepEarlier, PriorStatePreserved};

/// reflow2's import arguments (interface 11, section 4), and the call's stop signal beside them.
#[derive(Debug, Clone, Default)]
pub struct ImportOptions {
    /// Read a file written by a later version than this program.
    pub accept_newer: bool,
    /// A record the design holds keeps the properties the file leaves out.
    pub merge: bool,
    /// Do the whole import, report, and write nothing.
    pub check_only: bool,
    /// A record or link the design already holds is a fault.
    pub add_only: bool,
    /// A record that would arrive settled, a change to anything settled, or an approver's signature, is a fault.
    pub proposals_only: bool,
    /// The call's stop signal (interface 9, rule 7), put around the import batch and the view it writes over. Once
    /// raised, the next pull on any of their streams ends as "stopped", and an import or a check not yet committed
    /// lets its batch go and writes nothing. Not one of reflow2's arguments: a signal never raised, the default,
    /// changes nothing an import does.
    pub stop: StopSignal,
    /// The version of the schema the design's store was made under, which [`import`] reads from the design; none reads as
    /// the newest. A file that would leave the design with records of a version its owner did not move it to is refused.
    pub made_under: Option<u32>,
}

/// What a check would write.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct WouldWrite {
    /// Records.
    pub nodes: usize,
    /// Links.
    pub edges: usize,
}

/// The steps of a line of reasoning a file holds (interface 11, section 4, rule 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReasoningSteps {
    /// How many records of the step type the file holds.
    pub count: usize,
    /// What became of them, and what reads them.
    pub note: String,
}

/// What an import did, in reflow2's fields, with the count of reasoning steps beside them.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ImportReport {
    /// Records written: every record of the file, on a written import.
    pub nodes_written: usize,
    /// Links written.
    pub edges_written: usize,
    /// This was a check, and nothing was written.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub checked_only: bool,
    /// On a check: every item the same import would be refused for.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faults: Vec<String>,
    /// On a check: what the import would write.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub would_write: Option<WouldWrite>,
    /// On a check: the id an empty design would take.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub would_adopt_identity: Option<String>,
    /// Links whose end is in neither the file nor the design, not written.
    pub skipped_edges: Vec<String>,
    /// The file's content hash does not match its content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrity_note: Option<String>,
    /// The file had no stamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance_note: Option<String>,
    /// The id an empty design took.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adopted_identity: Option<String>,
    /// Older links written as the link they meant.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub migrated_edges: Vec<String>,
    /// Properties naming a record in neither the file nor the design, written as stated.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dangling_node_refs: Vec<String>,
    /// Links from a record to itself that their type does not allow, kept as the file holds them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub self_loops_kept: Vec<String>,
    /// Values written that the file did not state, by `Type.property`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub materialized: BTreeMap<String, usize>,
    /// The paired properties and links brought into step.
    #[serde(skip_serializing_if = "TwinRepairs::is_empty")]
    pub twin_repairs: TwinRepairs,
    /// Stored values removed from records the design held, by `Type.property`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub properties_removed: BTreeMap<String, usize>,
    /// Stored values changed on records the design held, by `Type.property`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub properties_changed: BTreeMap<String, usize>,
    /// A few of the records that lost values, and what they lost.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed_from: Vec<String>,
    /// What the removals mean.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_note: Option<String>,
    /// The records the design held whose content the import replaced, and where what they held is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_state_preserved: Option<PriorStatePreserved>,
    /// The hidden characters taken out of the document's texts, and from which fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden_characters: Option<HiddenCharacters>,
    /// The steps of a line of reasoning the file holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_steps: Option<ReasoningSteps>,
    /// Records the import moved into settled intent that carry nobody's signature (reflow2's `SettleWatch`), for
    /// the reply's `settled_without_approver`. Empty on a check.
    #[serde(skip)]
    pub settled_without_approver: Vec<String>,
}

/// How many records that lost values `removed_from` names.
pub(crate) const REMOVED_FROM_SHOWN: usize = 5;

/// The types whose records make a design: a store holding none of them takes a file's id.
const HOLDS_A_DESIGN: [&str; 8] = [
    names::record::PROJECT,
    names::record::REQUIREMENT,
    names::record::CAPABILITY,
    names::record::COMPONENT,
    names::record::DECISION,
    names::record::ARTIFACT,
    names::record::VERIFICATION,
    names::record::FRAGMENT,
];

/// reflow2's words for a file written by a later version (`provenance::BEHIND_HAZARD`).
pub(crate) const BEHIND_HAZARD: &str = "Everything in it still reads, but every write THIS binary makes \
     materialises its own schema defaults onto records the newer reflow2 left implicit — measured \
     2026-09-14: an 0.59.0 server wrote `role: author` onto 853 AUTHORED_BY edges of a 0.60.2 \
     record, and nothing said so. Update flo2-core before writing.";

// ---- which stored values settle intent (reflow2's `intent::SETTLING`) ----------------------------------------

/// When a stored value settles intent: one row's rule of reflow2's `intent::SETTLING`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettleWhen {
    /// Any stated value but these, the values a record lands at.
    NotIn(Vec<String>),
    /// One of these.
    In(Vec<String>),
    /// Any stated value.
    Present,
}

impl SettleWhen {
    fn settles(&self, value: Option<&Value>) -> bool {
        let value = value.filter(|v| !v.is_null());
        match self {
            SettleWhen::Present => value.is_some(),
            SettleWhen::NotIn(landing) => value.is_some_and(|v| match v.as_str() {
                Some(s) => !landing.iter().any(|l| l == s),
                None => true,
            }),
            SettleWhen::In(set) => value
                .and_then(Value::as_str)
                .is_some_and(|s| set.iter().any(|x| x == s)),
        }
    }
}

/// One row of the table of which stored values settle intent: a record type, the property read, and when its
/// value settles. `proposals_only` and the report's count of records arriving settled without a signature read it.
/// The table is `kinds`', handed in by `tools` for each import and never copied here: `exchange` may use only
/// `graph` and `schema` (owner's word of 2026-12-08; detailed design 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettleRule {
    /// The record type the row is for.
    pub record_type: String,
    /// The property whose value settles.
    pub property: String,
    /// When it settles.
    pub when: SettleWhen,
}

fn settling_property<'t>(
    settling: &'t [SettleRule],
    node_type: &str,
) -> Option<(&'t str, &'t SettleWhen)> {
    settling
        .iter()
        .find(|r| r.record_type == node_type)
        .map(|r| (r.property.as_str(), &r.when))
}

fn shown(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        other => format!("{other:?}"),
    }
}

/// `Decision dec:x status=accepted` when writing `after` over `stored` settles intent anew.
fn newly_settles(
    settling: &[SettleRule],
    node_type: &str,
    id: &str,
    stored: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    let (property, when) = settling_property(settling, node_type)?;
    let new = after.get(property).filter(|v| !v.is_null());
    if !when.settles(new) {
        return None;
    }
    let old = stored
        .and_then(|s| s.get(property))
        .filter(|v| !v.is_null());
    if old == new {
        return None;
    }
    Some(format!(
        "{node_type} {id} {property}={}",
        shown(new.unwrap_or(&Value::Null))
    ))
}

/// Why writing `after` over `stored` is more than a proposal, in reflow2's words; `None` when it only proposes.
fn more_than_a_proposal(
    settling: &[SettleRule],
    node_type: &str,
    id: &str,
    stored: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    let (property, _) = settling_property(settling, node_type)?;
    let Some(stored) = stored else {
        return newly_settles(settling, node_type, id, None, after).map(|settle| {
            format!(
                "this import takes proposals only, and this record arrives settled ({settle}): \
                 settling a record is its owner's act on the design, never a file's"
            )
        });
    };
    let old = stored.get(property).filter(|v| !v.is_null());
    let new = after.get(property).filter(|v| !v.is_null());
    if old == new {
        return None;
    }
    let said = |v: Option<&Value>| v.map_or_else(|| "not stated".to_string(), shown);
    Some(format!(
        "this import takes proposals only, and it would move this record's {property} from {} to {}: \
         a record the design holds is moved by its owner on the design, never by a file",
        said(old),
        said(new)
    ))
}

/// Why an author link is more than a proposal; `before` and `after` in the set shape.
fn approval_more_than_a_proposal(
    before: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    let approves = |p: &Properties| authored_roles_in_set(p).iter().any(|r| r == "approver");
    if before == Some(after) {
        return None;
    }
    if approves(after) {
        return Some(
            "this import takes proposals only, and this signature carries the approver role: \
             an approval is its owner's own act on the design, never carried in by a file"
                .to_string(),
        );
    }
    before.is_some_and(approves).then(|| {
        "this import takes proposals only, and it would change an approval the design holds: \
         an approval is its owner's own act on the design, never moved by a file"
            .to_string()
    })
}

fn authored_roles_in_set(p: &Properties) -> Vec<String> {
    match p.get("roles") {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

fn in_set_shape(p: &Properties) -> Properties {
    let mut p = p.clone();
    normalize_authored_by(&mut p);
    p
}

fn has_approver(batch: &dyn Reader, id: &str) -> Result<bool, GraphError> {
    for link in batch.links_out(id, Some(names::link::AUTHORED_BY))? {
        if authored_roles(&link?.properties)
            .iter()
            .any(|r| r == "approver")
        {
            return Ok(true);
        }
    }
    Ok(false)
}

// ---- the notes ----------------------------------------------------------------------------------------------

fn integrity_note(doc: &ExportDocument) -> Option<String> {
    match doc.verify_content_hash() {
        Some(false) => Some(
            "the document's content_hash does not match its content — it was edited outside \
             flo2-core or reflow2 or corrupted since it was exported"
                .to_string(),
        ),
        _ => None,
    }
}

fn provenance_note(doc: &ExportDocument, check_only: bool) -> Option<String> {
    let imported = if check_only {
        "it would be imported as unstamped"
    } else {
        "imported as unstamped"
    };
    doc.is_unstamped().then(|| {
        format!(
            "the document had no stamp — {imported} (a hand-authored or third-party document, \
             not one flo2-core or reflow2 exported); provenance and the upgrade-direction check cannot be \
             run on it"
        )
    })
}

/// What an import removed from records the design held (reflow2's words). The offer to write the edits with
/// `create_nodes` was left out until that tool was served (interface 10, rule 7); it is served from build 4 of 8.
fn removed_note(
    removed: &BTreeMap<String, usize>,
    nodes: usize,
    check_only: bool,
) -> Option<String> {
    if removed.is_empty() {
        return None;
    }
    let total: usize = removed.values().sum();
    if check_only {
        return Some(format!(
            "This import WOULD REMOVE {total} stored value(s) from {nodes} node(s) the design \
             already holds; this was a check, and nothing was removed. A document states each \
             node whole, so what it leaves out is removed. `properties_removed` counts them by \
             Type.property and `removed_from` names a few. If the document is meant to EDIT \
             those nodes, import it with `merge: true` (or write the edits with create_nodes), \
             which keeps what a call leaves out."
        ));
    }
    Some(format!(
        "This import REMOVED {total} stored value(s) from {nodes} node(s) the design already \
         held. A document states each node whole, so what it leaves out is removed: that is how \
         an export→import round trip reproduces a design and how a document drops a property. \
         `properties_removed` counts them by Type.property and `removed_from` names a few. If \
         the document was meant to EDIT those nodes, put back what they held from the snapshots \
         `prior_state_preserved` tells of, then import with `merge: true` (or write the edits \
         with create_nodes), which keeps what a call leaves out."
    ))
}

fn reasoning_steps(doc: &ExportDocument, check_only: bool) -> Option<ReasoningSteps> {
    let count = doc
        .nodes
        .iter()
        .filter(|n| n.node_type == names::record::INFERENCE)
        .count();
    let stored = if check_only {
        "would be stored"
    } else {
        "were stored"
    };
    (count > 0).then(|| ReasoningSteps {
        count,
        note: format!(
            "This document holds {count} step(s) of a line of reasoning (records of type {}). They \
             {stored} as the document holds them. get_node on a step, or on what one concludes, says how it \
             reads, and loop_status what the reasoning still owes.", names::record::INFERENCE
        ),
    })
}

// ---- the import ---------------------------------------------------------------------------------------------

/// A fault that ends the import at once: the store failed, the design was busy, or the work was stopped.
fn fatal(e: &GraphError) -> bool {
    matches!(
        e,
        GraphError::Storage(_) | GraphError::Busy { .. } | GraphError::Stopped
    )
}

/// Whether the import may go on: once the call's stop signal is raised, the walk ends at the next record or link,
/// as a stream of a stopped view ends at its next pull. A record is read by its id, and a point read does not look
/// at the signal (interface 3), so the walk looks before each one.
/// Who a file says a record or link was last written for, for `graph` to keep as the file's word.
fn writer_of(said: Option<&WrittenFor>) -> Option<LastWriter> {
    said.map(|said| LastWriter {
        writes_for: said.writes_for.clone(),
        acting_agent: said.through.clone(),
        origin: StampOrigin::Imported,
    })
}

/// Why the ids a file names as a last writer are faults: a hidden character in one would name somebody else.
fn hidden_in_a_writer(said: Option<&WrittenFor>) -> Vec<String> {
    let Some(said) = said else {
        return Vec::new();
    };
    [
        ("`last_written.for`", &said.writes_for),
        ("`last_written.through`", &said.through),
    ]
    .into_iter()
    .filter_map(|(what, id)| hidden_in_an_id(what, id.as_ref()?))
    .collect()
}

fn still_going(options: &ImportOptions) -> Result<(), GraphError> {
    if options.stop.is_raised() {
        Err(GraphError::Stopped)
    } else {
        Ok(())
    }
}

/// The design before the import, asked by id: the first type by name that holds it.
struct Before<'v> {
    view: &'v dyn Reader,
    types: HashMap<String, Option<String>>,
}

impl Before<'_> {
    fn type_of(&mut self, id: &str) -> Result<Option<String>, GraphError> {
        if let Some(t) = self.types.get(id) {
            return Ok(t.clone());
        }
        let t = match self.view.record_by_id(id)? {
            ById::Absent => None,
            ById::One(r) => Some(r.record_type),
            ById::Several(types) => types.into_iter().next(),
        };
        self.types.insert(id.to_string(), t.clone());
        Ok(t)
    }
}

/// The refusal of a file written by a later version, in reflow2's words.
fn later_version_refusal(written_by: &str) -> String {
    format!(
        "REFUSED: this document was written by reflow2 {written_by}, and you are running {READS_AND_WRITES_AS}, \
         which is BEHIND it. Nothing was written. {BEHIND_HAZARD} Update flo2-core and import \
         again — or pass accept_newer: true if you mean to read it with this \
         binary, and read the report's `materialized` field for exactly what it \
         wrote that the document did not state."
    )
}

/// The answer to a document a later version wrote, when `accept_newer` was not given: a check reports the refusal as its
/// one fault. `None` for every other document.
fn refused_as_later(
    doc: &ExportDocument,
    options: &ImportOptions,
) -> Option<Result<ImportReport, ExchangeError>> {
    let written_by = &doc.stamp.as_ref()?.reflow2_version;
    if options.accept_newer || !is_newer(written_by, READS_AND_WRITES_AS) {
        return None;
    }
    let refusal = ExchangeError::LaterVersion(later_version_refusal(written_by));
    Some(if options.check_only {
        Ok(ImportReport {
            checked_only: true,
            faults: vec![refusal.to_string()],
            would_write: Some(WouldWrite::default()),
            ..ImportReport::default()
        })
    } else {
        Err(refusal)
    })
}

/// Import `doc` into `design`, in one import batch opened here, waiting up to `wait` for the design, and commit it when
/// [`import_into_batch`] answers with something to commit: on any fault, and after every check, the batch is let go and
/// nothing is written.
pub fn import(
    design: &Design,
    doc: &ExportDocument,
    options: ImportOptions,
    settling: &[SettleRule],
    keep: &mut KeepEarlier<'_>,
    facts: WriterFacts,
    wait: Duration,
) -> Result<ImportReport, ExchangeError> {
    let asks = Asks {
        first: &mut |_| Ok(()),
        keep,
    };
    import_asking(design, doc, options, settling, asks, facts, wait)
}

/// [`import`], with `asks.first` asked of the design as the batch found it, before the document is read into it. What it
/// answers with an error is let go, and nothing is written: nobody writes between the answer and the import.
pub fn import_asking(
    design: &Design,
    doc: &ExportDocument,
    mut options: ImportOptions,
    settling: &[SettleRule],
    asks: Asks<'_>,
    facts: WriterFacts,
    wait: Duration,
) -> Result<ImportReport, ExchangeError> {
    // Refused before the design is waited for.
    if let Some(refused) = refused_as_later(doc, &options) {
        return refused;
    }
    options.made_under = design.made_under();
    let mut batch = design.import_batch(wait, facts, false)?;
    // The call's stop signal around the batch, and the view it writes over (interface 9, rule 7).
    batch.set_stop(options.stop.clone());
    // The writer is held, so the last commit is the batch's own base: the design before the import.
    let base = design.view().with_stop(options.stop.clone());
    if let Err(e) = (asks.first)(&base) {
        batch.discard();
        return Err(ExchangeError::Graph(e));
    }
    let design_id = design.identity().id;
    let answer = import_into_batch(
        &design_id, &base, &mut batch, doc, &options, settling, asks.keep,
    );
    match &answer {
        Ok(report) if !report.checked_only && report.faults.is_empty() => {
            batch.commit()?;
        }
        _ => batch.discard(),
    }
    answer
}

/// Read `doc` into an import batch the caller opened, and commits or lets go: the whole of an import but its opening
/// and its commit. `design_id` is the design's id and `base` what it held when the batch was opened; `options.stop` is to
/// stand around both already. Faults are collected: a check reports them, and an import is refused with all of them.
/// `settling` is the table of which stored values settle intent, and `keep` keeps what a record held once the document
/// replaced some of it: both are handed in from `kinds` (see [`SettleRule`] and [`KeepEarlier`]). An import whose stop
/// signal is raised before it is read whole ends with [`GraphError::Stopped`].
///
/// The caller commits only a report that is no check's ([`ImportReport::checked_only`]) and names no fault: whatever
/// else is answered, the batch may hold part of the document.
pub fn import_into_batch(
    design_id: &str,
    base: &dyn Reader,
    batch: &mut dyn ImportWriter,
    doc: &ExportDocument,
    options: &ImportOptions,
    settling: &[SettleRule],
    keep: &mut KeepEarlier<'_>,
) -> Result<ImportReport, ExchangeError> {
    if let Some(refused) = refused_as_later(doc, options) {
        return refused;
    }
    let outcome = walk(design_id, base, batch, doc, options, settling, keep);
    // Stopped before its commit: whatever the walk found, nothing is written.
    if options.stop.is_raised() {
        return Err(ExchangeError::Graph(GraphError::Stopped));
    }
    outcome
}

/// The checksum each file's current acceptance recorded, cleaned as the link that carries it is.
fn clean_acceptances(edges: &[ExportedEdge]) -> BTreeMap<String, (String, Option<String>)> {
    let clean = |text: String| graph::sanitize_text(&text).0.into_owned();
    current_acceptances(edges)
        .into_iter()
        .map(|(id, (checksum, basis))| (id, (clean(checksum), basis.map(clean))))
        .collect()
}

/// What the design would hold, with the document in, of a version of the schema its owner did not move it to: one fault for
/// each record type.
fn beyond_its_version(
    batch: &dyn ImportWriter,
    made_under: Option<u32>,
) -> Result<Vec<String>, GraphError> {
    let version = graph::written_under(batch, made_under, None)?;
    let held = graph::held_beyond(batch, version)?;
    let words = held.into_iter().map(|(record_type, n)| {
        format!(
            "the design would hold {n} of type {record_type}, and it is under version {version} of the schema, which has none: \
             only its owner can let it hold them, with an accepted decision that says so (`{}`). Ask them first, or bring \
             the document into a new design",
            graph::MOVES_SCHEMA_TO
        )
    });
    Ok(words.collect())
}

#[allow(clippy::too_many_lines)]
fn walk(
    design_id: &str,
    base: &dyn Reader,
    batch: &mut dyn ImportWriter,
    doc: &ExportDocument,
    options: &ImportOptions,
    settling: &[SettleRule],
    keep: &mut KeepEarlier<'_>,
) -> Result<ImportReport, ExchangeError> {
    let schema = schema::the_schema();
    // Stopped before the walk begins: nothing is read, not even whether the design holds one.
    still_going(options)?;

    let mut faults: Vec<String> = Vec::new();
    let mut hidden = Taken::default();

    // An empty design takes the file's id, inside the batch.
    let mut adopted_identity = None;
    let mut would_adopt_identity = None;
    let holds_a_design = HOLDS_A_DESIGN
        .iter()
        .any(|t| base.count_records(Some(t)).unwrap_or(0) > 0);
    if !holds_a_design && !doc.graph_id.is_empty() && design_id != doc.graph_id {
        if let Some(fault) = hidden_in_an_id("the design's id", &doc.graph_id) {
            faults.push(format!("graph_id {}: {fault}", doc.graph_id));
        }
        if options.check_only {
            would_adopt_identity = Some(doc.graph_id.clone());
        } else {
            batch.set_id(doc.graph_id.clone())?;
            adopted_identity = Some(doc.graph_id.clone());
        }
    }

    let mut types: HashMap<&str, String> = HashMap::new();
    for n in &doc.nodes {
        types.insert(n.node_id.as_str(), n.node_type.clone());
    }
    let mut existing = Before {
        view: base,
        types: HashMap::new(),
    };

    // The links the design holds out of each record a link of the file starts at, for `add_only` and
    // `proposals_only`.
    let mut held_edges: HashMap<LinkKey, Properties> = HashMap::new();
    if options.add_only || options.proposals_only {
        let mut read: HashSet<&str> = HashSet::new();
        for e in &doc.edges {
            let asked = options.add_only || e.edge_type == names::link::AUTHORED_BY;
            if !asked || existing.type_of(&e.from_id)?.is_none() || !read.insert(e.from_id.as_str())
            {
                continue;
            }
            for held in base.links_out(&e.from_id, None)? {
                let held = held?;
                held_edges.insert((held.link_type, held.from, held.to), held.properties);
            }
        }
    }

    // The records the file names whose type settles intent, as the design held them (reflow2's `SettleWatch`).
    let mut watched: Vec<(String, String, Option<Properties>)> = Vec::new();
    if !options.check_only {
        for n in &doc.nodes {
            still_going(options)?;
            if settling_property(settling, &n.node_type).is_some() {
                let stored = if schema.record_type(&n.node_type).is_some() {
                    base.record(&n.node_type, &n.node_id)?.map(|r| r.properties)
                } else {
                    None
                };
                watched.push((n.node_type.clone(), n.node_id.clone(), stored));
            }
        }
    }

    let mut materialized: BTreeMap<String, usize> = BTreeMap::new();
    let mut pending_refs: Vec<(&str, String, String)> = Vec::new();
    let accepted = clean_acceptances(&doc.edges);
    let mut properties_removed: BTreeMap<String, usize> = BTreeMap::new();
    let mut properties_changed: BTreeMap<String, usize> = BTreeMap::new();
    let mut removed_from: Vec<String> = Vec::new();
    let mut nodes_losing = 0usize;
    // The records of the design whose content the document replaced, as `(type, id)`, in its order.
    let mut replaced: Vec<(&str, &str)> = Vec::new();
    let mut taken: Vec<TakenAway> = Vec::new();

    for (index, n) in doc.nodes.iter().enumerate() {
        still_going(options)?;
        let held_as = existing.type_of(&n.node_id)?;
        if options.add_only
            && let Some(held_as) = held_as.clone()
        {
            faults.push(format!(
                "nodes[{index}] {}: the design already holds this record, and an \
                 add-only import never changes one it holds",
                n.node_id
            ));
            types.insert(n.node_id.as_str(), held_as);
            continue;
        }
        if let Some(fault) = hidden_in_an_id("its id", &n.node_id) {
            faults.push(format!("nodes[{index}] {}: {fault}", n.node_id));
        }
        let mut stated = n.properties.clone();
        let def = schema.record_type(&n.node_type);
        if let Some(def) = def {
            for fault in hidden_in_a_named_id(&def.properties, &stated) {
                faults.push(format!("nodes[{index}] {}: {fault}", n.node_id));
            }
        }
        hidden.clean(&format!("node {}", n.node_id), &mut stated);
        fill_accepted_checksum(&n.node_type, &n.node_id, &mut stated, &accepted);
        let before: Option<Properties> = if held_as.as_deref() == Some(n.node_type.as_str()) {
            batch
                .record(&n.node_type, &n.node_id)?
                .map(|r| r.properties)
        } else {
            None
        };
        // An id records of two types hold is reported as the first type's alone, as reflow2 does; what the other's
        // held is kept all the same.
        let held_by_another_type_too = held_as.is_some()
            && before.is_none()
            && def.is_some()
            && base.record(&n.node_type, &n.node_id)?.is_some();
        let mut props = stated.clone();
        if options.merge
            && let Some(before) = &before
        {
            for (k, v) in before {
                props.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        if let Some(def) = def {
            for (prop, target) in declared_refs(&def.properties, &props) {
                pending_refs.push((n.node_id.as_str(), prop, target));
            }
            widen_whole_numbers(&def.properties, &mut props);
            if let Some(before) = &before {
                taken.extend(conversions::about_to_be_taken_away(
                    batch,
                    &n.node_type,
                    &n.node_id,
                    before,
                    &props,
                )?);
            }
        }
        let time = |name: &str| {
            n.stamps
                .get(name)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        // The two times reflow2 0.105.0 does not know come back with the two it knows (interface 11, section 4):
        // `graph` believes each only when it reads as a time, and raises the design's newest to it.
        let times = (!n.stamps.is_empty()).then(|| ImportedTimes {
            created: time(STAMP_CREATED),
            changed: time(STAMP_CHANGED),
            words: time(STAMP_WORDS),
            answered: time(STAMP_ANSWERED),
        });
        let hint = || {
            retired_node_type_hint(&n.node_type)
                .map(|h| format!(" — {h}"))
                .unwrap_or_default()
        };
        let writer = writer_of(n.last_written.as_ref());
        for fault in hidden_in_a_writer(n.last_written.as_ref()) {
            faults.push(format!("nodes[{index}] {}: {fault}", n.node_id));
        }
        match batch.put_imported_record(&n.node_type, &n.node_id, props, times, writer) {
            Ok(ImportWrite::Written(_)) => {
                let stored = batch
                    .record(&n.node_type, &n.node_id)?
                    .map(|r| r.properties)
                    .unwrap_or_default();
                if options.proposals_only
                    && let Some(why) = more_than_a_proposal(
                        settling,
                        &n.node_type,
                        &n.node_id,
                        before.as_ref(),
                        &stored,
                    )
                {
                    faults.push(format!("nodes[{index}] {}: {why}", n.node_id));
                }
                for key in stored.keys() {
                    if !stated.contains_key(key)
                        && !before.as_ref().is_some_and(|b| b.contains_key(key))
                    {
                        *materialized
                            .entry(format!("{}.{key}", n.node_type))
                            .or_insert(0) += 1;
                    }
                }
                if held_by_another_type_too {
                    replaced.push((n.node_type.as_str(), n.node_id.as_str()));
                }
                if let Some(before) = &before {
                    if before.iter().any(|(key, was)| stored.get(key) != Some(was)) {
                        replaced.push((n.node_type.as_str(), n.node_id.as_str()));
                    }
                    let mut lost: Vec<&str> = Vec::new();
                    for (key, was) in before {
                        match stored.get(key) {
                            None => {
                                lost.push(key);
                                *properties_removed
                                    .entry(format!("{}.{key}", n.node_type))
                                    .or_insert(0) += 1;
                            }
                            Some(now) if now != was => {
                                *properties_changed
                                    .entry(format!("{}.{key}", n.node_type))
                                    .or_insert(0) += 1;
                            }
                            Some(_) => {}
                        }
                    }
                    if !lost.is_empty() {
                        nodes_losing += 1;
                        if removed_from.len() < REMOVED_FROM_SHOWN {
                            lost.sort_unstable();
                            removed_from.push(format!("{}: {}", n.node_id, lost.join(", ")));
                        }
                    }
                }
            }
            Ok(ImportWrite::Faulted | ImportWrite::Skipped) => {
                let refusal = batch
                    .import_report()
                    .faults
                    .last()
                    .and_then(|f| f.refusals.first().cloned())
                    .unwrap_or_default();
                faults.push(format!("nodes[{index}] {}: {refusal}{}", n.node_id, hint()));
            }
            Err(e) if fatal(&e) => return Err(e.into()),
            Err(e) => faults.push(format!("nodes[{index}] {}: {e}{}", n.node_id, hint())),
        }
    }

    let mut dangling_node_refs: Vec<String> = Vec::new();
    let mut self_loops_kept: Vec<String> = Vec::new();
    for (node_id, prop, target) in pending_refs {
        if types.contains_key(target.as_str()) || existing.type_of(&target)?.is_some() {
            continue;
        }
        dangling_node_refs.push(format!(
            "{node_id}.{prop} -> {target} (names no node in the document or the graph)"
        ));
    }

    let mut edges_written = 0;
    let mut skipped_edges = Vec::new();
    let mut migrated_edges: Vec<String> = Vec::new();
    let mut from_file: HashSet<LinkKey> = HashSet::new();
    for (index, e) in doc.edges.iter().enumerate() {
        still_going(options)?;
        for (end, id) in [("from_id", &e.from_id), ("to_id", &e.to_id)] {
            if let Some(fault) = hidden_in_an_id(&format!("its `{end}`"), id) {
                faults.push(format!(
                    "edges[{index}] {} {} -> {}: {fault}",
                    e.edge_type, e.from_id, e.to_id
                ));
            }
        }
        for fault in hidden_in_a_writer(e.last_written.as_ref()) {
            faults.push(format!(
                "edges[{index}] {} {} -> {}: {fault}",
                e.edge_type, e.from_id, e.to_id
            ));
        }
        let from = match types.get(e.from_id.as_str()) {
            Some(t) => Some(t.clone()),
            None => existing.type_of(&e.from_id)?,
        };
        let to = match types.get(e.to_id.as_str()) {
            Some(t) => Some(t.clone()),
            None => existing.type_of(&e.to_id)?,
        };
        let (Some(ft), Some(tt)) = (from, to) else {
            skipped_edges.push(format!(
                "{} {} -> {} (endpoint not in the document or the graph)",
                e.edge_type, e.from_id, e.to_id
            ));
            continue;
        };
        let mut props = e.properties.clone();
        if let Some(def) = schema.link_type(&e.edge_type) {
            for fault in hidden_in_a_named_id(&def.properties, &props) {
                faults.push(format!(
                    "edges[{index}] {} {} -> {}: {fault}",
                    e.edge_type, e.from_id, e.to_id
                ));
            }
        }
        hidden.clean(
            &format!("edge {} {} {}", e.from_id, e.edge_type, e.to_id),
            &mut props,
        );
        if e.edge_type == names::link::AUTHORED_BY {
            normalize_authored_by(&mut props);
        }
        let rewrite = edge_rewrite_for(&e.edge_type, &ft, &tt);
        let edge_type = rewrite.map_or(e.edge_type.as_str(), |r| r.becomes);
        let key: LinkKey = (edge_type.to_string(), e.from_id.clone(), e.to_id.clone());
        let held = held_edges.get(&key);
        if options.add_only && held.is_some() {
            faults.push(format!(
                "edges[{index}] {} {} -> {}: the design already holds this \
                 relation, and an add-only import never changes one it holds",
                e.edge_type, e.from_id, e.to_id
            ));
            continue;
        }
        if let Some(r) = rewrite {
            props.clear();
            migrated_edges.push(format!(
                "{} {} -> {} became {} ({})",
                e.edge_type, e.from_id, e.to_id, r.becomes, r.why
            ));
        }
        let link_def = schema.link_type(edge_type);
        if let Some(def) = link_def {
            for (prop, target) in declared_refs(&def.properties, &props) {
                if !types.contains_key(target.as_str()) && existing.type_of(&target)?.is_none() {
                    dangling_node_refs.push(format!(
                        "{edge_type} {} -> {}.{prop} -> {target} (names no node in the \
                         document or the graph)",
                        e.from_id, e.to_id
                    ));
                }
            }
            widen_whole_numbers(&def.properties, &mut props);
        }
        let a_self_loop_that_means_nothing =
            e.from_id == e.to_id && link_def.is_some_and(|d| d.irreflexive);
        let hint = || {
            named_replacement(&e.edge_type, &ft, &tt)
                .map(|h| format!(" — {h}"))
                .unwrap_or_default()
        };
        let writer = writer_of(e.last_written.as_ref());
        match batch.put_imported_link(edge_type, &ft, &e.from_id, &tt, &e.to_id, props, writer) {
            Ok(ImportWrite::Written(_)) => {
                edges_written += 1;
                let stored = batch
                    .link(edge_type, &e.from_id, &e.to_id)?
                    .map(|l| l.properties)
                    .unwrap_or_default();
                if options.proposals_only
                    && edge_type == names::link::AUTHORED_BY
                    && let Some(why) = approval_more_than_a_proposal(
                        held.map(in_set_shape).as_ref(),
                        &in_set_shape(&stored),
                    )
                {
                    faults.push(format!(
                        "edges[{index}] {} {} -> {}: {why}",
                        e.edge_type, e.from_id, e.to_id
                    ));
                }
                if a_self_loop_that_means_nothing {
                    // reflow2's words; the pointer to `delete_edge` came back with the tool on 2026-12-11 (interface
                    // 10, rule 7).
                    self_loops_kept.push(format!(
                        "{edge_type} {} -> {} (a relation that cannot hold \
                         from a node to itself, kept as the document holds \
                         it; remove it with delete_edge)",
                        e.from_id, e.to_id
                    ));
                }
                for k in stored.keys() {
                    if !e.properties.contains_key(k) {
                        *materialized
                            .entry(format!("{}.{k}", e.edge_type))
                            .or_insert(0) += 1;
                    }
                }
                from_file.insert(key);
            }
            Ok(ImportWrite::Faulted) => {
                let refusal = batch
                    .import_report()
                    .faults
                    .last()
                    .and_then(|f| f.refusals.first().cloned())
                    .unwrap_or_default();
                faults.push(format!(
                    "edges[{index}] {} {} -> {}: {refusal}{}",
                    e.edge_type,
                    e.from_id,
                    e.to_id,
                    hint()
                ));
            }
            Ok(ImportWrite::Skipped) => {
                // An end the file names whose own record was refused: reflow2 tried the link and found the end
                // missing. A record of a type nobody declares is held by none, and is not asked for: that ask is
                // refused, which would end the import before its other faults are listed.
                let starts_here =
                    schema.record_type(&ft).is_some() && batch.record(&ft, &e.from_id)?.is_some();
                let missing = if starts_here {
                    format!("{tt} {}", e.to_id)
                } else {
                    format!("{ft} {}", e.from_id)
                };
                faults.push(format!(
                    "edges[{index}] {} {} -> {}: Node not found: {missing}{}",
                    e.edge_type,
                    e.from_id,
                    e.to_id,
                    hint()
                ));
            }
            Err(err) if fatal(&err) => return Err(err.into()),
            Err(err) => faults.push(format!(
                "edges[{index}] {} {} -> {}: {err}{}",
                e.edge_type,
                e.from_id,
                e.to_id,
                hint()
            )),
        }
    }

    // Asked with every record in, since the file may bring the owner's word beside the records it allows.
    faults.extend(beyond_its_version(batch, options.made_under)?);

    if options.check_only && !faults.is_empty() {
        return Ok(ImportReport {
            checked_only: true,
            faults,
            would_write: Some(WouldWrite::default()),
            would_adopt_identity,
            skipped_edges,
            integrity_note: integrity_note(doc),
            provenance_note: provenance_note(doc, true),
            migrated_edges,
            dangling_node_refs,
            self_loops_kept,
            hidden_characters: hidden.said(true),
            reasoning_steps: reasoning_steps(doc, true),
            ..ImportReport::default()
        });
    }
    if !faults.is_empty() {
        return Err(ExchangeError::Faults(faults));
    }
    // The file may have brought the owner's word, or a later state of the decision that was it: the store says the version
    // the design is under with the file in, as it does after a write.
    if options.made_under.is_some() {
        let version = graph::written_under(&*batch, options.made_under, None)?;
        batch.write_under(version)?;
    }

    let twin_repairs = conversions::repair_pairs(batch, base, &from_file, &taken)?;

    let mut settled_without_approver = Vec::new();
    for (node_type, id, stored) in &watched {
        let Some(after) = batch.record(node_type, id)? else {
            continue;
        };
        if let Some(settle) =
            newly_settles(settling, node_type, id, stored.as_ref(), &after.properties)
            && !has_approver(batch, id)?
        {
            settled_without_approver.push(settle);
        }
    }

    // With the whole document in, so that a snapshot it brings is neither written over nor taken twice.
    let mut kept = PriorStatePreserved::default();
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    for (node_type, id) in replaced {
        still_going(options)?;
        if !seen.insert((node_type, id)) {
            continue;
        }
        let (Some(prior), Some(now)) = (base.record(node_type, id)?, batch.record(node_type, id)?)
        else {
            continue;
        };
        kept.add(id, keep(batch, &prior, &now.properties)?);
    }

    let written = WouldWrite {
        nodes: doc.nodes.len(),
        edges: edges_written,
    };
    if nodes_losing > removed_from.len() {
        removed_from.push(format!(
            "… and {} more node(s); `properties_removed` counts them all",
            nodes_losing - removed_from.len()
        ));
    }
    Ok(ImportReport {
        nodes_written: if options.check_only { 0 } else { written.nodes },
        edges_written: if options.check_only { 0 } else { written.edges },
        checked_only: options.check_only,
        faults: Vec::new(),
        would_write: options.check_only.then_some(written),
        would_adopt_identity,
        skipped_edges,
        integrity_note: integrity_note(doc),
        provenance_note: provenance_note(doc, options.check_only),
        adopted_identity,
        migrated_edges,
        dangling_node_refs,
        self_loops_kept,
        materialized,
        twin_repairs,
        removed_note: removed_note(&properties_removed, nodes_losing, options.check_only),
        properties_removed,
        properties_changed,
        removed_from,
        prior_state_preserved: kept.said(options.check_only),
        hidden_characters: hidden.said(options.check_only),
        reasoning_steps: reasoning_steps(doc, options.check_only),
        settled_without_approver,
    })
}
