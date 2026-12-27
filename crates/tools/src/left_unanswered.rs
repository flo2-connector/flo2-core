//! What a write left unanswered: the field `left_unanswered`, which `callpath`'s stage 12 puts on the reply of a
//! write that changed a source's words and left a file or a check behind it that has not answered since (interface
//! 10, section 11, "Every write: the reply field `left_unanswered`"; detailed design 11, "An addition on every
//! write"; step 3 of the increment "a change leaves something owed").
//!
//! It is not a handler. `callpath` may not use `checks`, where the reading is, so its stage asks the one function
//! here, [`after_a_write`], after a write's commit and outside the handler. Handed a read view and what the write
//! changed, it asks `checks` which records of the commit's list of changes are sources to read and what stands
//! unanswered behind each, and answers the field. The field's shape and every sentence in it are here, each once.
//! Nothing is kept and nothing is written.
//!
//! **What it may read.** One allowance of [`ALLOWANCE`] stored items for the whole write, apart from the bound on
//! what a call reads outside its handler (interface 10, section 11, beside that bound). `checks`' reading makes no
//! ask the allowance could not pay for, so the store reads no more for this field than the allowance, whatever
//! stands behind the sources and however many the write changed. Where the allowance ends, the field says so: a
//! source's count reads "or more", and the sources not come to are counted and the first of them named, from the
//! list of changes, with no read.
//!
//! **What it covers.** A source the write created or changed, in its words or in the standing a source is told by.
//! A link the write drew behind a source whose words it did not change is not in the write's reply: the reading of
//! the whole design names it (`checks`' `unanswered_in_design`, which the gap list and the loop's reading say with
//! step 4 of the increment).
//!
//! reflow2 0.105.0 has none of this. No write is refused or failed for it, and a write that left nothing
//! unanswered holds no such field, so its reply is what it was.

use crate::below::Below;
use checks::ChecksError;
use checks::reports::behind::{Allowance, Unanswered};
use graph::{ChangeList, Reader};
use kinds::common::definitions::{DIRECT_THREAD, view_definitions};
use serde_json::{Value, json};

use crate::increment::Wrote;

/// The field a write's reply holds when the write left something unanswered.
pub const FIELD: &str = "left_unanswered";

/// How many stored items the reading for one write's reply may read: the values the store copies out and the keys
/// it passes over. It is the owner's number (decided on 2026-12-17), stated in interface 10, section 11, beside
/// the bound on what a call reads outside its handler, 48 for its first record, and apart from it. It is the same
/// for every write and every size of design.
pub const ALLOWANCE: usize = 96;

/// How many items a source's row names, and how many sources not read are named: the first by id, and the first
/// in the order of the list of changes.
const NAMED: usize = 5;

/// What the field says to do, on every reply that holds a source's row or a count of sources not read.
pub(crate) const HOW: &str = "Each item is a file or a check behind a source whose words changed, and it has not answered \
since. A file has answered once a checksum is accepted for it (`set_artifact_checksums`), a check once a run's \
outcome, `passing` or `failing`, is recorded for it (`set_verification_status`). To answer in words, hand \
`acknowledge_gaps` an item's `gap_id`, with `affected_ids` naming the source and the item, to record that it was \
looked at and needs no change; or a source's `wording_only_gap_id`, with `affected_ids` naming the source, to \
record that the change was of wording only. A count with `or_more` true is as far as one write's reading went, and \
more may stand behind the source.";

/// Why an import's reply does not say what it left unanswered.
const AN_IMPORT: &str =
    "The changes of an import are not listed, so what it left unanswered was not read.";

/// Why the reply of a write with a very long list of changes does not say what it left unanswered.
const A_LONG_LIST: &str = "The write changed more than 10,000 records and links, so what it left \
unanswered was not read.";

/// That what the write left unanswered could not be read after the call, with the failure.
fn not_read(failure: &str) -> String {
    format!(
        "The call was carried out, and what it left unanswered could not be read after it: {failure}."
    )
}

/// The stored items of the allowance kept back for a view's first looks. A read view learns once, at one key's
/// read, whether it holds anything in a key space of the store, the first time it is asked into that space, and
/// that key falls to whichever reader of the commit asks first (detailed design 12, "One read the stage takes over
/// from the next call"). The reading asks into two: the records, for a record and its times, and the links into a
/// record. So two of the allowance are kept back for them and the walk is handed the rest: what the store reads
/// for the field, first looks and all, is never more than [`ALLOWANCE`].
const FIRST_LOOKS: usize = 2;

/// What a write's reply says it left unanswered, or `None` when it left nothing: the write changed no source, or
/// every file and check behind the sources it changed has answered since. `view` reads the design after the
/// write's commit and `wrote` is what the write changed. Beside it, the stored items the reading took of its
/// allowance: what it counted for each ask, and the two kept back for a view's first looks when it read at all.
/// That is what `callpath` counts for the reading, apart from the rest of the call.
///
/// The field holds `sources`: for each source with something unanswered behind it, its id and type, when its words
/// last changed, the count of items, whether the count is that or more, the id that records "wording only" for it,
/// and the first five items by id, each with its type, when it last answered and the id that records "looked at,
/// no change needed" for it. When the allowance ended before every source was read, `sources_not_read` holds how
/// many were not and the ids of the first five. `how` says in words what to do.
///
/// An import, whose changes `callpath` is not handed, and a write of more than [`graph::LIST_LIMIT`] changes, are
/// not read: the field then holds `not_read`, the reason, alone. A reading that fails does not fail the write,
/// which has committed: the field holds `not_read`, with the failure, alone, and the whole allowance is counted.
pub fn after_a_write<B: Below>(view: &dyn Reader, wrote: &Wrote) -> (Option<Value>, u64) {
    let list = match wrote {
        Wrote::Nothing => return (None, 0),
        Wrote::NotRead => return (Some(json!({ "not_read": AN_IMPORT })), 0),
        Wrote::Changes(list) if list.entries.len() > graph::LIST_LIMIT => {
            return (Some(json!({ "not_read": A_LONG_LIST })), 0);
        }
        Wrote::Changes(list) => list,
    };
    match read::<B>(view, list) {
        Ok(answered) => answered,
        Err(failure) => (
            Some(json!({ "not_read": not_read(&failure.to_string()) })),
            ALLOWANCE as u64,
        ),
    }
}

fn read<B: Below>(
    view: &dyn Reader,
    list: &ChangeList,
) -> Result<(Option<Value>, u64), ChecksError> {
    let sources = B::sources_changed(view, &DIRECT_THREAD, list)?;
    if sources.is_empty() {
        return Ok((None, 0));
    }
    let withdrawn = view_definitions().withdrawn;
    let mut allowance = Allowance::of(ALLOWANCE - FIRST_LOOKS);
    let mut rows: Vec<Value> = Vec::new();
    let mut unread: Vec<&str> = Vec::new();
    for (record_type, id) in &sources {
        if allowance.left() == 0 {
            unread.push(id);
            continue;
        }
        let found = B::unanswered_behind(
            view,
            &withdrawn,
            &DIRECT_THREAD,
            record_type,
            id,
            &mut allowance,
        )?;
        rows.extend(found.as_ref().map(row));
    }
    let took = (ALLOWANCE - allowance.left()) as u64;
    if rows.is_empty() && unread.is_empty() {
        return Ok((None, took));
    }
    let mut field = json!({ "sources": rows });
    if !unread.is_empty() {
        field["sources_not_read"] = json!({
            "count": unread.len(),
            "first": unread.iter().take(NAMED).collect::<Vec<_>>(),
        });
    }
    field["how"] = HOW.into();
    Ok((Some(field), took))
}

/// One source's row.
pub(crate) fn row(found: &Unanswered) -> Value {
    json!({
        "source": found.source,
        "type": found.source_type,
        "words_changed_at": found.words,
        "count": found.items.len(),
        "or_more": found.more,
        "wording_only_gap_id": found.wording_only_gap_id,
        "items": found
            .items
            .iter()
            .take(NAMED)
            .map(|item| {
                json!({
                    "id": item.id,
                    "type": item.record_type,
                    "answered_at": item.answered,
                    "gap_id": item.gap_id,
                })
            })
            .collect::<Vec<_>>(),
    })
}
