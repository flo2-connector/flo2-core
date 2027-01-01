//! `export_graph` and `import_graph`, with the file side of both on a person's own machine (detailed design 11,
//! file `on_exchange.rs`; detailed design 8, choice X3). The only file in `tools` that touches a file.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/exchange.rs` (`export_graph`, `import_graph`,
//! `checked_reply`), `export_write.rs` (`chain_and_write`), `saved_design.rs` (`read_design`, `is_item_layout`),
//! `service.rs` (`refuse_a_path_on_a_registry`, `file_write_permitted`), `settles.rs` (`report_unsigned`) and
//! `reflow2-core/src/sync.rs` (`assess_overwrite`). Not carried (X3): the item layout of one file per record, the
//! reading of git for the file's lineage and the moment, and the record beside the store of the last export, so
//! `chained_from` is `disk` or `nothing` and the divergence check reads only the file there.
//!
//! `export_graph`'s reply holds one field flo2-core adds, `unanswered_left_out`, when the export does not carry the
//! two times and something stands unanswered: how many items, behind how many sources, the file cannot say stand
//! unanswered (interface 10, section 11; `crate::unanswered`).

use crate::as_read::{self, AsRead};
use crate::below::{Below, ToImport};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use views::Results;

use exchange::{
    Asks, EarlierContent, ExportDocument, ImportOptions, ImportReport, SettleRule, SettleWhen,
};
use graph::{GraphError, Properties, Record, Writer};
use kinds::common::keep_prior::Kept;
use kinds::common::owners_word;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::exported_file;
use crate::served::{Files, GivenOf};
use crate::unanswered;

/// `kinds`' table of which stored values settle intent, as `exchange` is handed it for each import: one copy, in
/// `kinds` (owner's word of 2026-12-08; detailed designs 6 and 8).
pub fn settling() -> Vec<SettleRule> {
    let words = |values: &[&str]| values.iter().map(ToString::to_string).collect();
    kinds::common::definitions::settle_definitions()
        .iter()
        .map(|s| SettleRule {
            record_type: s.record_type.to_string(),
            property: s.property.to_string(),
            when: match s.when {
                owners_word::SettleWhen::NotIn(values) => SettleWhen::NotIn(words(values)),
                owners_word::SettleWhen::In(values) => SettleWhen::In(words(values)),
                owners_word::SettleWhen::Present => SettleWhen::Present,
            },
        })
        .collect()
}

/// `kinds`' keeping of a record's earlier content, as `exchange` is handed it for each import: the one every revise
/// keeps by, so an import keeps what it replaces as any write does (the owner's word of 2026-12-23; interface 11,
/// section 4, rule 11).
pub fn keeping_earlier<B: Below>()
-> impl FnMut(&mut dyn Writer, &Record, &Properties) -> Result<EarlierContent, GraphError> {
    let mut before = B::Keeping::default();
    move |batch, prior, now| {
        Ok(
            match B::keep_before_an_import(&mut before, batch, prior, now)? {
                Kept::NothingReplaced => EarlierContent::NothingReplaced,
                Kept::In(snapshots) => EarlierContent::KeptIn(snapshots),
                Kept::Not(why) => EarlierContent::NotKept(why),
            },
        )
    }
}

/// How long an import waits for the design before it answers "busy" (`callpath`'s choice P1).
const IMPORT_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

fn flag<B: Below>(given: &GivenOf<'_, B>, name: &str) -> bool {
    matches!(given.args.get(name), Some(Value::Bool(true)))
}

fn text<'a, B: Below>(given: &'a GivenOf<'_, B>, name: &str) -> Option<&'a str> {
    given.args.get(name).and_then(Value::as_str)
}

/// reflow2's refusal of a path on a design served for others, with the route that does work.
pub(crate) fn path_not_served(argument: &str, path: &str, route: &str) -> String {
    format!(
        "a path is not served here; {route} This server serves designs by graph_id from a \
         registry for other people, and a file on its host (`{argument}`: {path}) is not \
         a design it serves — it reads none."
    )
}

/// The route `import_graph`'s refusal of a path names.
const IMPORT_ROUTE: &str = "send the export itself as `document`; another design held here is not imported by \
     graph_id yet.";

/// The route `export_graph`'s refusal of a path names, in the same words' place.
// A hosted `export_graph` with a `path` is refused in `import_graph`'s sentence, but for the way on (interface 11,
// section 3): where `import_graph` says to send the document, this says to call without `path`, so that it names
// something an export can do.
const EXPORT_ROUTE: &str = "call `export_graph` without `path` and the document is the reply.";

/// A path that names the item layout: a folder, or a path ending in a separator (reflow2's `is_item_layout`). `at` is
/// where the path names on disk (`on_disk`).
fn is_item_layout(path: &str, at: &Path) -> bool {
    at.is_dir() || path.ends_with('/') || path.ends_with(std::path::MAIN_SEPARATOR)
}

/// Where a path a tool is sent names on disk: read against the session's working folder when the holder serves the
/// call, and against this program's own otherwise, so it names what it names to the program the caller started
/// (interface 9, section 2). Every sentence names the path as it was sent, as reflow2's do.
pub(crate) fn on_disk<B: Below>(given: &GivenOf<'_, B>, path: &str) -> PathBuf {
    match &given.session.working_folder {
        Some(folder) => folder.join(path),
        None => PathBuf::from(path),
    }
}

fn item_layout_refused(path: &str) -> String {
    format!(
        "REFUSED: {path} is an item layout (a folder: one file per node and per edge), and this flo2-core exports \
         and imports a design as one .json file only. Nothing was written. Name a .json file."
    )
}

// ---- export_graph -----------------------------------------------------------------------------------------

/// The argument flo2-core adds to `export_graph` (a row of `list::ADDED`).
const WORDS_AND_ANSWER_STAMPS: &str = "words_and_answer_stamps";

/// Another: the file says who each record and link was last written for.
const LAST_WRITTEN: &str = "last_written";

/// Another: the language the design is written in.
const FORMAT: &str = "format";

/// The handler.
pub(crate) fn export_graph<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let stamps = flag(given, "stamps");
    let path = text(given, "path").map(str::to_string);
    if let Some(path) = &path {
        if given.files == Files::NotServed && !path.trim().is_empty() {
            return Answer::BadArguments(path_not_served("path", path, EXPORT_ROUTE));
        }
        if is_item_layout(path, &on_disk(given, path)) {
            return Answer::BadArguments(item_layout_refused(path));
        }
    }
    // flo2-core's own argument (interface 10, section 11): the design in another language, which nothing reads back.
    if text(given, FORMAT) == Some("sysml") {
        let not_with = [
            "stamps",
            WORDS_AND_ANSWER_STAMPS,
            LAST_WRITTEN,
            "accept_divergence",
        ];
        if let Some(sent) = not_with.iter().find(|name| flag(given, name)) {
            return Answer::BadArguments(format!(
                "`{sent}` is about the design's own JSON document, and `format` asks for SysML, which carries none of \
                 it. Nothing was written. Leave one of the two out."
            ));
        }
        return crate::on_sysml::export(given, view, path.as_deref());
    }
    // flo2-core's own argument (interface 10, section 11): with `stamps`, the two times reflow2 0.105.0 does not
    // know ride too. It is read only with `stamps`, as `overwrite` and `accept_divergence` are read only with
    // `path`: given alone it does nothing, and the export is the one reflow2 gives.
    let with_times = stamps && flag(given, WORDS_AND_ANSWER_STAMPS);
    let exported = if with_times {
        B::export_with_words_and_answers(view, &given.design.id)
    } else {
        B::export(view, &given.design.id, stamps)
    };
    let mut export = match exported {
        Ok(export) => export,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    // flo2-core's own argument too: who each record and link was last written for, outside the content hash.
    if flag(given, LAST_WRITTEN)
        && let Err(e) = B::name_last_writers(view, &mut export)
    {
        return Answer::Failure(e.to_string());
    }
    // The stamp says the version the design is under, which its owner may have moved (detailed design 2, section 3).
    match graph::written_under(view, given.session.made_under, None) {
        Ok(version) => export.under_version(version),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // flo2-core's own field (interface 10, section 11): an export that does not carry the two times says how many
    // items it leaves out that stand unanswered, read here, inside the handler. One that carries them, or of a
    // design with nothing unanswered, is answered as it was.
    let left_out = if with_times {
        None
    } else {
        match unanswered::left_out_of_an_export::<B>(view, &*given.views.kept_of(view)) {
            Ok(field) => field,
            Err(e) => return Answer::Failure(e.to_string()),
        }
    };
    let Some(path) = path else {
        return match export.to_value() {
            Ok(mut value) => {
                unanswered::put_on(&mut value, unanswered::LEFT_OUT, left_out);
                Answer::data(value)
            }
            Err(e) => Answer::Failure(format!("failed to serialize result: {e}")),
        };
    };
    let target = match may_write(given, &path) {
        Ok(target) => target,
        Err(refused) => return refused,
    };
    let written = match chain_and_write(
        &mut export,
        &path,
        &target,
        flag(given, "accept_divergence"),
    ) {
        Ok(written) => written,
        Err(words) => return Answer::BadArguments(words),
    };
    let resolved = std::fs::canonicalize(&target)
        .map(|p| p.display().to_string())
        .unwrap_or(path);
    let mut receipt = json!({
        "path": resolved,
        "bytes": written.bytes,
        "nodes": export.nodes.len(),
        "edges": export.edges.len(),
        "content_hash": export.content_hash,
        "prev_content_hash": export.prev_content_hash,
        "chained_from": written.chained_from,
        "wrote": written.wrote,
        "layout": "file",
        "taken_at": export.taken_at,
        "stamp": export.stamp,
    });
    if written.wrote == "unchanged" {
        receipt["wrote_note"] = json!(
            "NOTHING WAS WRITTEN — the file already held exactly this design, byte for byte. \
             That is not a failure and not a refusal, and it is worth reading twice on a \
             shared server: it means somebody else's export already carried your work, so \
             there was nothing left for yours to add. `content_hash` and `prev_content_hash` \
             look identical to a successful write and cannot tell you this."
        );
    }
    if let Some(note) = written.chain_note {
        receipt["chain_note"] = json!(note);
    }
    if let Some(note) = written.sync_note {
        receipt["sync_note"] = json!(note);
    }
    unanswered::put_on(&mut receipt, unanswered::LEFT_OUT, left_out);
    exported_file::note(&given.session, &target, export);
    Answer::data(receipt)
}

/// Where `path` names on disk, when an export may be written there; otherwise the refusal.
fn may_write<B: Below>(given: &GivenOf<'_, B>, path: &str) -> Result<PathBuf, Answer> {
    if given.files == Files::ReadOnly {
        return Err(Answer::NotAllowed(format!(
            "this flo2-core server is READ-ONLY, and `export_graph` would write {path}. Read-only \
             changes nothing, in the design or on disk, so no file was written. Call \
             `export_graph` without `path` to get the document in the reply, or use a server \
             started without --read-only."
        )));
    }
    let target = on_disk(given, path);
    if target.exists() && !flag(given, "overwrite") {
        return Err(Answer::BadArguments(format!(
            "{path} already exists — refusing to overwrite it. Pass overwrite=true \
             to replace it, or choose a path that does not exist."
        )));
    }
    Ok(target)
}

/// What writing a text in another language did.
#[cfg(feature = "sysml")]
pub(crate) struct Replaced {
    /// Where the file is.
    pub(crate) at: String,
    /// `created`, `changed` or `unchanged`.
    pub(crate) wrote: &'static str,
}

/// Write `words` at `path`, which no import reads back. A design's own export there is never replaced by it: that file can
/// be the only copy of somebody's work.
#[cfg(feature = "sysml")]
pub(crate) fn replace_text<B: Below>(
    given: &GivenOf<'_, B>,
    path: &str,
    words: &str,
) -> Result<Replaced, Answer> {
    let target = may_write(given, path)?;
    let there = std::fs::read_to_string(&target).ok();
    if let Some(there) = &there
        && ExportDocument::from_text(there).is_ok()
    {
        return Err(Answer::BadArguments(format!(
            "REFUSED: {path} holds a design's own export, which can be read back, and the SysML text cannot. Nothing \
             was written. Name another file, such as one ending in .sysml."
        )));
    }
    let wrote = match there {
        Some(there) if there == words => "unchanged",
        _ if target.exists() => "changed",
        _ => "created",
    };
    std::fs::write(&target, words)
        .map_err(|e| Answer::BadArguments(format!("cannot write export to {path}: {e}")))?;
    let at = std::fs::canonicalize(&target).map_or(path.to_string(), |p| p.display().to_string());
    Ok(Replaced { at, wrote })
}

/// What writing the file did.
struct Written {
    wrote: &'static str,
    chained_from: &'static str,
    chain_note: Option<&'static str>,
    sync_note: Option<String>,
    bytes: usize,
}

/// Why the chain grows from the file being replaced and not from git (reflow2's `chain_note` outside a
/// repository).
const NO_GIT: &str =
    "flo2-core does not read git, so the lineage is anchored at the file being replaced";

fn short(hash: &str) -> String {
    hash.chars().take(19).collect()
}

fn sample(ids: &[String]) -> String {
    if ids.len() <= 5 {
        return ids.join(", ");
    }
    format!("{}, … and {} more", ids[..5].join(", "), ids.len() - 5)
}

fn edge_key(e: &exchange::ExportedEdge) -> String {
    format!("{} {} -> {}", e.edge_type, e.from_id, e.to_id)
}

/// Would writing `mine` over `there` drop records or links the file holds? `Err` is reflow2's refusal; `Ok` the
/// note that the file moved and nothing would be lost, when it did. With no record of the last export (X3), the file
/// is always compared as one this design never synced with.
fn assess_overwrite(
    there: &ExportDocument,
    mine: &ExportDocument,
    path: &str,
) -> Result<Option<String>, String> {
    let found = there.compute_content_hash();
    if mine.effective_content_hash() == found {
        return Ok(None);
    }
    let my_nodes: BTreeSet<&str> = mine.nodes.iter().map(|n| n.node_id.as_str()).collect();
    let dropped_nodes: Vec<String> = there
        .nodes
        .iter()
        .filter(|n| !my_nodes.contains(n.node_id.as_str()))
        .map(|n| n.node_id.clone())
        .collect();
    let my_edges: BTreeSet<String> = mine.edges.iter().map(edge_key).collect();
    let dropped_edges: Vec<String> = there
        .edges
        .iter()
        .map(edge_key)
        .filter(|k| !my_edges.contains(k))
        .collect();
    if dropped_nodes.is_empty() && dropped_edges.is_empty() {
        return Ok(Some(format!(
            "{path} moved since this graph last synced with it (never synced, now {}), but nothing in \
             it would be lost — your design contains everything the file holds. Written.",
            short(&found)
        )));
    }
    // reflow2 also offers `compare_designs` against the file first, a tool flo2-core does not keep: that part is left
    // out (interface 10, rule 7; the owner's word of 2026-12-09).
    Err(format!(
        "REFUSED: writing this design over {path} would DELETE {} node(s) and {} edge(s) \
         that the file holds and your graph does not — almost certainly somebody else's \
         work, pulled into the file after you last synced. The file is at {}, this graph \
         last saw {}.\n\nDropped: {}{}\n\nThis is not a merge conflict and git will not \
         catch it: a stale export is a COMPLETE document, so it merges cleanly and the \
         missing work simply vanishes.\n\nDo this instead:\n  1. `git pull --rebase` (you \
         may already have).\n  2. Bring the file into your graph — `import_graph` from \
         {path}.\n  3. Export again; it will be a superset and go through.\nIf you genuinely \
         mean to discard that work, pass accept_divergence=true.",
        dropped_nodes.len(),
        dropped_edges.len(),
        short(&found),
        "nothing — it has never synced with this file",
        sample(&dropped_nodes),
        if dropped_edges.is_empty() {
            String::new()
        } else {
            format!("; edges: {}", sample(&dropped_edges))
        }
    ))
}

/// Chain the export to the file it replaces, refuse a write that would drop what the file holds unless
/// `accept_divergence`, and write it (reflow2's `chain_and_write`, for one file). `target` is where `path` names on
/// disk (`on_disk`).
fn chain_and_write(
    export: &mut ExportDocument,
    path: &str,
    target: &Path,
    accept_divergence: bool,
) -> Result<Written, String> {
    let mut chained_from = "disk";
    let mut chain_note = None;
    let mut sync_note = None;
    let mut wrote = "created";
    let mut kept_taken_at = None;
    if target.exists() {
        match std::fs::read_to_string(target)
            .ok()
            .and_then(|raw| ExportDocument::from_text(&raw).ok())
        {
            Some(predecessor) => {
                match assess_overwrite(&predecessor, export, path) {
                    Ok(note) => sync_note = note,
                    Err(refusal) if !accept_divergence => return Err(refusal),
                    Err(refusal) => sync_note = Some(refusal),
                }
                wrote = if predecessor.effective_content_hash() == export.effective_content_hash() {
                    kept_taken_at = predecessor.taken_at.clone();
                    "unchanged"
                } else {
                    "changed"
                };
                export.chain_after(&predecessor);
                chain_note = Some(NO_GIT);
            }
            None => {
                wrote = "changed";
                chained_from = "nothing";
                chain_note = Some(
                    "the file being replaced was not a flo2-core or reflow2 export — no lineage \
                     recorded",
                );
            }
        }
    } else {
        chained_from = "nothing";
    }
    export.taken_at = kept_taken_at;
    let text = export
        .to_file_text()
        .map_err(|e| format!("cannot serialize the export: {e}"))?;
    std::fs::write(target, &text).map_err(|e| format!("cannot write export to {path}: {e}"))?;
    Ok(Written {
        wrote,
        chained_from,
        chain_note,
        sync_note,
        bytes: text.len(),
    })
}

// ---- import_graph -----------------------------------------------------------------------------------------

/// The reply of an import that only checked its document: it says what it is, carries no field a real import
/// reports its writes in, and counts what it would write under a name of its own (reflow2's `checked_reply`).
fn checked_reply(report: ImportReport) -> Result<Map<String, Value>, String> {
    let would_be_refused = !report.faults.is_empty();
    let note = if would_be_refused {
        "THIS WAS A CHECK, AND NOTHING WAS WRITTEN: the design is exactly as it was. As the \
         design stands, the same import without `check_only` would be REFUSED and would write \
         nothing either. `faults` lists every item it would be refused for."
    } else {
        "THIS WAS A CHECK, AND NOTHING WAS WRITTEN: the design is exactly as it was. As the \
         design stands, the same import without `check_only` would be accepted and would write \
         what `would_write` counts. To write it, send it again without `check_only`."
    };
    let mut reply = Map::new();
    reply.insert("checked_only".into(), json!(true));
    reply.insert("written".into(), json!(false));
    reply.insert("note".into(), json!(note));
    reply.insert("would_be_refused".into(), json!(would_be_refused));
    reply.insert("faults".into(), json!(report.faults));
    let would = report.would_write.unwrap_or_default();
    reply.insert(
        "would_write".into(),
        json!({"nodes": would.nodes, "edges": would.edges}),
    );
    let rest =
        serde_json::to_value(report).map_err(|e| format!("failed to serialize result: {e}"))?;
    if let Value::Object(mut rest) = rest {
        for a_real_imports in ["nodes_written", "edges_written"] {
            rest.remove(a_real_imports);
        }
        if let Some(repairs) = rest.remove("twin_repairs") {
            rest.insert("would_repair_twins".into(), repairs);
        }
        for (key, value) in rest {
            reply.entry(key).or_insert(value);
        }
    }
    Ok(reply)
}

/// How many unsigned settles a report names before it gives the count only.
const NAMED_AT_MOST: usize = 50;

/// reflow2's `settled_without_approver`, when there is anything to say.
fn report_unsigned(reply: &mut Map<String, Value>, unsigned: &[String]) {
    if unsigned.is_empty() {
        return;
    }
    let named: Vec<&String> = unsigned.iter().take(NAMED_AT_MOST).collect();
    reply.insert(
        "settled_without_approver".into(),
        json!({
            "count": unsigned.len(),
            "nodes": named,
            "note": "These nodes now assert SETTLED intent and carry NOBODY'S NAME: the \
                     document held no AUTHORED_BY role=approver edge for them. They were \
                     written, because this call restores records rather than making a new \
                     decision; where rule:design-intent-moves-only-on-the-owners-word is \
                     enforced they are a red build. Draw authored_by(role='approver') for each \
                     one whose owner's word you have.",
        }),
    );
}

/// Read a document from a file a path names (reflow2's `read_design`, for one file). `at` is where the path names on
/// disk (`on_disk`).
pub(crate) fn read_document(path: &str, at: &Path) -> Result<ExportDocument, String> {
    if is_item_layout(path, at) {
        return Err(item_layout_refused(path));
    }
    let raw = std::fs::read_to_string(at)
        .map_err(|e| format!("failed to read the design from {path}: {e}"))?;
    ExportDocument::from_text(&raw)
        .map_err(|e| format!("{path} is not a flo2-core or reflow2 export document: {e}"))
}

/// The handler. The design is handed over open: only `exchange` opens an import batch (interface 7, rule 4), and
/// no imported record is credited to the caller (detailed design 8, choice X1). `Err` is the design being busy, or
/// failing, before the import began, or the call's stop signal raised before its commit (interface 9, rule 7):
/// `stop` is put around the import batch, so a cancelled import writes nothing.
pub(crate) fn import_graph<B: Below>(
    given: &GivenOf<'_, B>,
    design: &B::Design,
    facts: graph::WriterFacts,
    stop: graph::StopSignal,
) -> Result<Answer, graph::GraphError> {
    let path = text(given, "path").map(str::to_string);
    if given.files == Files::NotServed
        && let Some(path) = path.as_deref().filter(|p| !p.trim().is_empty())
    {
        return Ok(Answer::BadArguments(path_not_served(
            "path",
            path,
            IMPORT_ROUTE,
        )));
    }
    let document = match given.args.get("document") {
        Some(Value::Object(document)) => Some(document.clone()),
        _ => None,
    };
    let doc = match (document, &path) {
        (Some(document), None) => match ExportDocument::from_object(document) {
            Ok(doc) => doc,
            Err(e) => {
                return Ok(Answer::BadArguments(format!(
                    "invalid flo2-core or reflow2 export: {e}"
                )));
            }
        },
        (None, Some(path)) => match read_document(path, &on_disk(given, path)) {
            Ok(doc) => doc,
            Err(words) => return Ok(Answer::BadArguments(words)),
        },
        // reflow2's sentence, with the run of spaces its source line leaves in it.
        (Some(_), Some(_)) => {
            return Ok(Answer::BadArguments(
                "pass document OR path, not both — with two sources there is no way to say                      which one was imported."
                    .to_string(),
            ));
        }
        (None, None) => {
            return Ok(Answer::BadArguments(
                "nothing to import: pass document (an export payload) or path (a file)."
                    .to_string(),
            ));
        }
    };
    let options = ImportOptions {
        accept_newer: flag(given, "accept_newer"),
        merge: flag(given, "merge"),
        check_only: flag(given, "check_only"),
        add_only: flag(given, "add_only"),
        proposals_only: flag(given, "proposals_only"),
        stop,
        // Read from the design where the import begins.
        made_under: None,
    };
    let check_only = options.check_only;
    let whole = !(options.check_only || options.add_only || options.proposals_only);
    let settling = settling();
    let asked = ToImport {
        document: &doc,
        options,
        settling: &settling,
        facts,
        wait: IMPORT_WAIT,
    };
    // What the call says it read is asked in the import's own batch, as `callpath` asks it of every other write.
    let read = AsRead::of(given.args.get(as_read::ARGUMENT));
    let mut moved = None;
    let asks = Asks {
        first: &mut |before| match as_read::refused::<B>(before, &read)? {
            None => Ok(()),
            Some(words) => {
                moved = Some(words);
                Err(graph::GraphError::Stopped)
            }
        },
        keep: &mut keeping_earlier::<B>(),
    };
    let imported = B::import(design, asked, asks);
    if let Some(words) = moved {
        return Ok(Answer::Refusal(words));
    }
    let report = match imported {
        Ok(report) => report,
        Err(exchange::ExchangeError::Graph(e)) => return Err(e),
        Err(e) => return Ok(Answer::BadArguments(e.to_string())),
    };
    let reply = if check_only {
        match checked_reply(report) {
            Ok(reply) => reply,
            Err(words) => return Ok(Answer::Failure(words)),
        }
    } else {
        let unsigned = report.settled_without_approver.clone();
        // What was taken in whole is what the file held: from here the loop's reading says how the two stand. A file
        // of another design, merged into this one, is not this design's file.
        let ours = doc.graph_id == given.design.id || report.adopted_identity.is_some();
        if let Some(path) = path.as_deref().filter(|_| whole && ours) {
            exported_file::note_taken_in(&given.session, &on_disk(given, path), doc);
        }
        let mut reply = match serde_json::to_value(report) {
            Ok(Value::Object(reply)) => reply,
            Ok(_) => Map::new(),
            Err(e) => return Ok(Answer::Failure(format!("failed to serialize result: {e}"))),
        };
        report_unsigned(&mut reply, &unsigned);
        reply
    };
    Ok(Answer::data(Value::Object(reply)))
}
