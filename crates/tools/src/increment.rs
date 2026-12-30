//! What a write's reply says about the increment: the field `increment`, which `callpath`'s stage 12 puts on every
//! write's reply, and the argument `working_on`, which every tool that writes takes (interface 10, section 11;
//! interface 7, section 3; detailed design 11, "An addition on every write").
//!
//! It is not a handler. `callpath` may not use `checks`, where the readings of the open increments and of delivery
//! are, so its stage asks the one function here, [`after_a_write`], after a write's commit. Handed a read view, the
//! name of the tool called, what the write changed, what the call sent for `working_on` and what the session holds
//! for this design, it asks `checks` which increment is current and which open increments the write touched, moves
//! the session's count of writes outside the increments, and answers the field and what the session holds from now
//! on. The field's shape and every sentence in it are here, each once. Nothing is kept here between calls and
//! nothing is written: what lasts between calls is the session's, kept by `callpath`.
//!
//! On the reply of the tool that records a change, the field also names every open increment the change touches, or
//! says in one line that it is in none (interface 10, section 11, "A recorded change"). They are made from the same
//! reading, and a change event is read with the records it is drawn CHANGED to, so a change sent again with none of
//! what it changed is read as the change it is.
//!
//! On the reply of a write that left a requirement or an idea newly accepted and scheduled for nothing, the field
//! also names those records and the open increments, and asks once which increment each goes to (interface 10,
//! section 11, "Every write: what `increment` says of an accepted record"). That member is made in `unscheduled.rs`,
//! from the list of changes and `checks`' one reading; the session holds nothing for it.
//!
//! On the reply of a write that left a function built with no requirement behind it, the field also names the
//! function and says in one line what to do (interface 10, section 11, "Every write: what `increment` says of a
//! function built with no requirement"). That member is made in `functions.rs`, from the list of changes and
//! `checks`' one reading, which is the gap check's; the session holds nothing for it.
//!
//! On the reply of a write that left an open increment with every step done, the field also names the increment and asks,
//! once in a session, whether the owner closes it (`steps.rs`).
//!
//! An increment is named as current when the session said it, when the write touched it, or when the design leaves no
//! other to be the one. With several open and nothing that says which, the field says so and names none (2026-12-29).
//!
//! reflow2 0.105.0 has none of this. No write is refused for it, and on a design with no open increment the field
//! is absent, so such a design's replies are what they were.

use crate::below::Below;
use std::collections::BTreeSet;

use checks::plans::Open;
use graph::{Change, ChangeList, Reader};
use planning::increment::{Current, NotOpen};
use schema::names;
use serde_json::{Map, Value, json};

/// The argument every tool that writes takes: which open increment the session is working on.
pub const ARGUMENT: &str = "working_on";

/// The field every write's reply holds, on a design with an open increment.
pub const FIELD: &str = "increment";

/// How many writes in a row that touched no open increment are asked about, once.
const ASKED_AFTER: u8 = 3;

/// The tool that records a change: its reply's field also names the open increments the change touches.
const RECORDS_A_CHANGE: &str = "add_change_event";

/// The one line that says a recorded change is in no open increment. It gives no advice and names no tool.
const CHANGE_IN_NONE: &str = "This change is in no open increment.";

/// What a call sent for `working_on`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Said {
    /// Nothing: the argument was left out, or sent as null. What the session said before holds.
    #[default]
    Nothing,
    /// Empty, or spaces only: what the session said is cleared.
    Clear,
    /// An id, with the spaces around it taken off.
    Id(String),
}

impl Said {
    /// What the call sent, from the argument as `callpath` took it out of a call's checked arguments. The argument
    /// check has already refused a value that is neither text nor null.
    pub fn of(sent: Option<&Value>) -> Self {
        match sent.and_then(Value::as_str).map(str::trim) {
            None => Said::Nothing,
            Some("") => Said::Clear,
            Some(id) => Said::Id(id.to_string()),
        }
    }
}

/// What a write changed, as `callpath` knows it once the handler has answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrote {
    /// Nothing: the commit held no change, the call was check-only, or the batch was discarded.
    Nothing,
    /// The list of changes of the write's own commit (interface 5).
    Changes(ChangeList),
    /// Not read: an import, whose commit is `exchange`'s own.
    NotRead,
}

/// What a session holds about the increment for one design: what it said it is working on, the increment its count
/// runs against, how many writes in a row have touched no open increment, and whether it has been asked since the
/// count was last at none. `callpath` keeps one for each design a connection writes to and does not look inside.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Held {
    said: Option<String>,
    against: Option<String>,
    outside: u8,
    asked: bool,
    /// The open increments this session was asked about closing, with nothing open left in them.
    asked_to_close: BTreeSet<String>,
}

impl Held {
    /// The open increment the session said it is working on, if it said one and it was open when it was last read
    /// after a write. `callpath` hands it to every handler with the session's other facts
    /// ([`crate::served::Session`]), so that `what_next` answers inside the increment the session named; reading it
    /// changes nothing.
    pub fn said(&self) -> Option<&str> {
        self.said.as_deref()
    }

    /// Back to a count of none, with the ask free to be put again.
    fn count_from_none(&mut self) {
        self.outside = 0;
        self.asked = false;
    }
}

/// What a write did, read from its list of changes.
enum Did {
    /// It changed nothing.
    Nothing,
    /// Its list was not read.
    NotRead,
    /// The open increments it touched, and whether it changed a DesignEpoch record.
    Changed {
        touched: BTreeSet<String>,
        an_epoch: bool,
    },
}

/// What the reply of a write says about the increment, and what the session holds from now on. `view` is the design
/// after the write's commit; `tool` is the name of the tool called; `held` is what the session held before the call.
/// The first answer is the reply's `increment`, or nothing on a design with no open increment and nothing to say of
/// what was sent. When the reading fails, the write stands: the field says so and the session is left as it was.
pub fn after_a_write<B: Below>(
    view: &dyn Reader,
    tool: &str,
    wrote: &Wrote,
    said: &Said,
    held: &Held,
) -> (Option<Map<String, Value>>, Held) {
    match read_after::<B>(view, tool, wrote, said, held) {
        Ok(answer) => answer,
        Err(failure) => {
            let mut field = Map::new();
            field.insert("touched".into(), Value::Null);
            field.insert("not_read".into(), not_read(&failure.to_string()).into());
            (Some(field), held.clone())
        }
    }
}

fn read_after<B: Below>(
    view: &dyn Reader,
    tool: &str,
    wrote: &Wrote,
    said: &Said,
    held: &Held,
) -> Result<(Option<Map<String, Value>>, Held), checks::ChecksError> {
    let (sent, before) = match said {
        Said::Nothing => (None, held.said.as_deref()),
        Said::Clear => (None, None),
        Said::Id(id) => (Some(id.as_str()), held.said.as_deref()),
    };
    let now = B::current_increment(view, sent, before)?;
    let mut next = held.clone();
    next.said = said_from_now_on(&now, sent, before);
    if now.open.is_empty() && now.sent_not_open.is_none() && now.held_not_open.is_none() {
        // No open increment, and nothing to say of what was sent: the reply is what it was before this stage.
        next.against = None;
        next.count_from_none();
        return Ok((None, next));
    }
    let read = match wrote {
        Wrote::Nothing => Did::Nothing,
        Wrote::NotRead => Did::NotRead,
        Wrote::Changes(list) if list.is_empty() => Did::Nothing,
        Wrote::Changes(list) if list.entries.len() > graph::LIST_LIMIT => Did::NotRead,
        Wrote::Changes(list) => {
            let (ids, events) = ids_named(list);
            Did::Changed {
                touched: B::increments_touched(view, &ids, &events, &now.open)?,
                an_epoch: list.entries.iter().any(is_an_epochs_record),
            }
        }
    };

    // An increment that was only worked out is named as current when this write touched it, or when the design leaves
    // no other to be the one. Otherwise it is the first of several in the line, which says what to do next and not what
    // this session is doing: naming it tells a session of an increment it has nothing to do with, on every write.
    let named_as_current = match (&now.current, &read) {
        (None, _) => None,
        (Some(id), _) if now.by_session => Some(id),
        (Some(id), Did::Changed { touched, .. }) if touched.contains(id) => Some(id),
        (Some(id), _) => B::increment_told_by_the_design(view, id)?.then_some(id),
    };

    let mut field = Map::new();
    if let Some(id) = named_as_current {
        field.insert("epoch_id".into(), id.as_str().into());
        if let Some(open) = now.open.iter().find(|o| &o.epoch_id == id) {
            field.insert("name".into(), open.name.as_str().into());
            if open.name_cut {
                field.insert("name_cut".into(), true.into());
            }
        }
        let by = if now.by_session {
            "session"
        } else {
            "worked_out"
        };
        field.insert("by".into(), by.into());
    }
    let touched_current = match &read {
        Did::NotRead => Value::Null,
        Did::Nothing => false.into(),
        Did::Changed { touched, .. } => now
            .current
            .as_ref()
            .is_some_and(|id| touched.contains(id))
            .into(),
    };
    field.insert("touched".into(), touched_current);
    if let Did::Changed { touched, .. } = &read {
        let others: Vec<&String> = touched
            .iter()
            .filter(|id| now.current.as_ref() != Some(*id))
            .collect();
        if !others.is_empty() {
            field.insert("also_touched".into(), json!(others));
        }
        // A recorded change: every open increment it touches, the current one included, or the one line. Only when
        // the write changed something that was read: a call that changed nothing says nothing of the change.
        if tool == RECORDS_A_CHANGE {
            let touches: Vec<Value> = now
                .open
                .iter()
                .filter(|open| touched.contains(&open.epoch_id))
                .map(named)
                .collect();
            if touches.is_empty() {
                field.insert("change_in_none".into(), CHANGE_IN_NONE.into());
            }
            field.insert("change_touches".into(), touches.into());
        }
        // The open increments this write left with every step done: asked once in a session, and again only after one
        // was open in between. Closing is the owner's (interface 10, section 11, "`nothing_left`").
        if let Some(done) =
            crate::steps::nothing_left::<B>(view, &now.open, touched, &mut next.asked_to_close)?
        {
            field.insert(crate::steps::NOTHING_LEFT.into(), done);
        }
    }
    // What this write left newly accepted and scheduled for nothing: the records, the open increments and the one
    // ask (interface 10, section 11, "Every write: what `increment` says of an accepted record"). Only on a list
    // that was read, and read from that list first: a write that accepted nothing, or that named the increment its
    // record goes to, reads nothing more here. Nothing of the session is read or moved for it.
    if let (Wrote::Changes(list), Did::Changed { .. }) = (wrote, &read)
        && let Some(member) = crate::unscheduled::after_a_write::<B>(view, list, &now.open)?
    {
        field.insert(crate::unscheduled::FIELD.into(), member);
    }
    // The functions this write left built with no requirement behind them, and the one line (interface 10, section
    // 11, "Every write: what `increment` says of a function built with no requirement"). Only on a design with an
    // open increment, and only on a list that was read: a list that shows no function made or marked, and nothing
    // taken out from behind one, reads nothing more here. Nothing of the session is read or moved for it, and a
    // read that fails is said as any failure of this function is.
    if let (Wrote::Changes(list), Did::Changed { .. }) = (wrote, &read)
        && !now.open.is_empty()
        && let Some(member) = crate::functions::after_a_write::<B>(view, list)?
    {
        field.insert(crate::functions::FIELD.into(), member);
    }

    // The count is against one increment: when another is current, it starts again from none.
    if next.against != now.current {
        next.against.clone_from(&now.current);
        next.count_from_none();
    }
    match (&now.current, &read) {
        (None, _) | (_, Did::NotRead) => next.count_from_none(),
        (Some(_), Did::Nothing) => {}
        (Some(id), Did::Changed { touched, an_epoch }) => {
            if !touched.is_empty() || *an_epoch {
                next.count_from_none();
            } else {
                next.outside = next.outside.saturating_add(1).min(ASKED_AFTER);
                // The ask goes on the one reply on which the count reaches three, and on no later one until the
                // count has been back at none.
                if next.outside >= ASKED_AFTER && !next.asked {
                    next.asked = true;
                    let words = match named_as_current {
                        Some(_) => ask(id),
                        None => ask_which(now.open.len()),
                    };
                    field.insert("ask".into(), words.into());
                }
            }
        }
    }

    if let (Some(id), Some(reads)) = (sent, &now.sent_not_open) {
        field.insert("not_taken".into(), not_taken(id, reads).into());
    }
    if let (Some(id), Some(reads)) = (before, &now.held_not_open) {
        field.insert("no_longer".into(), no_longer(id, reads).into());
    }
    if now.current.is_none() {
        field.insert("none_because".into(), none_because(now.open.len()).into());
    } else if named_as_current.is_none() {
        field.insert("none_because".into(), not_said_which(now.open.len()).into());
    }
    Ok((Some(field), next))
}

/// What the session says it is working on once this call is done: the id sent, when it is an open increment; what
/// it said before, while that is one; and nothing once it was cleared or stopped being open.
fn said_from_now_on(now: &Current, sent: Option<&str>, before: Option<&str>) -> Option<String> {
    match sent {
        Some(id) if now.sent_not_open.is_none() => Some(id.to_string()),
        _ if now.held_not_open.is_some() => None,
        _ => before.map(str::to_string),
    }
}

/// One open increment as a recorded change's list names it: its id and its name, cut as the field's own `name` is.
/// `propagate_from`'s handler names each increment a radius reaches through it too, so the two never come to name
/// an increment differently.
pub(crate) fn named(open: &Open) -> Value {
    let mut entry = Map::new();
    entry.insert("epoch_id".into(), open.epoch_id.as_str().into());
    entry.insert("name".into(), open.name.as_str().into());
    if open.name_cut {
        entry.insert("name_cut".into(), true.into());
    }
    Value::Object(entry)
}

/// Every id a list of changes names: each record entry's id and both ends of each link entry. With them, those of
/// the ids that are change events, told from the list alone: the id of each ChangeEvent record entry created or
/// changed, and the `from` end of each CHANGED link entry created or changed. `checks` reads each of those with the
/// records it is drawn CHANGED to.
fn ids_named(list: &ChangeList) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut ids, mut events) = (BTreeSet::new(), BTreeSet::new());
    for entry in &list.entries {
        match entry {
            Change::RecordCreated { record_type, id }
            | Change::RecordChanged {
                record_type, id, ..
            } => {
                if record_type == names::record::CHANGE_EVENT {
                    events.insert(id.clone());
                }
                ids.insert(id.clone());
            }
            Change::RecordDeleted { id, .. } => {
                ids.insert(id.clone());
            }
            Change::LinkCreated {
                link_type,
                from,
                to,
            }
            | Change::LinkChanged {
                link_type,
                from,
                to,
            } => {
                if link_type == names::link::CHANGED {
                    events.insert(from.clone());
                }
                ids.insert(from.clone());
                ids.insert(to.clone());
            }
            Change::LinkDeleted { from, to, .. } => {
                ids.insert(from.clone());
                ids.insert(to.clone());
            }
        }
    }
    (ids, events)
}

/// Whether the entry is a DesignEpoch record created, changed or deleted: an increment planned, closed, reopened,
/// marked arrived or taken away.
fn is_an_epochs_record(entry: &Change) -> bool {
    match entry {
        Change::RecordCreated { record_type, .. }
        | Change::RecordChanged { record_type, .. }
        | Change::RecordDeleted { record_type, .. } => record_type == names::record::DESIGN_EPOCH,
        _ => false,
    }
}

/// The one sentence that asks, after three writes in a row that touched no open increment: whether to go back, add
/// the work, start another increment or set this one aside, each with the served tool that does it.
fn ask(epoch: &str) -> String {
    format!(
        "The last three writes touched no open increment: should the work go back to '{epoch}' (arrival_delta lists \
         what it still owes), be added to it (plan_epoch with `steps`), start another increment (plan_epoch), or \
         should '{epoch}' be set aside (close_increment)?"
    )
}

/// The same, where nothing says which of several open increments the session is on: none is named, since the first of
/// them is no more this session's than the others.
fn ask_which(open: usize) -> String {
    format!(
        "The last three writes touched no open increment, and nothing says which of the {open} open ones this session is \
         on (loop_status lists them): should the session say it (`working_on`), should this work be added to one of them \
         (plan_epoch with `steps`), or should it start another increment (plan_epoch)?"
    )
}

/// Why no increment is named, where several are open and nothing says which one the session is on.
fn not_said_which(open: usize) -> String {
    format!(
        "No increment is named, because {open} are open and nothing says which one this session is on: say it with \
         `working_on`."
    )
}

/// Why a `working_on` this call sent was not taken.
fn not_taken(id: &str, reads: &NotOpen) -> String {
    let why = match reads {
        NotOpen::Gone => format!("'{id}' names no increment of this design."),
        NotOpen::Withdrawn => format!(
            "'{id}' was withdrawn by an accepted decision, and only an open increment is worked on."
        ),
        NotOpen::Reads(status) => {
            format!("'{id}' reads `{status}`, and only an open increment (`planned`) is worked on.")
        }
    };
    format!("`working_on` was not taken, and the rest of the call was carried out as sent: {why}")
}

/// That the increment the session said it is working on is no longer one to work on. `what_next`'s handler says it
/// through this function too, on a read, so a write's reply and a read's never come to say it differently.
pub(crate) fn no_longer(id: &str, reads: &NotOpen) -> String {
    let what = match reads {
        NotOpen::Gone => "is no longer in the design".to_string(),
        NotOpen::Withdrawn => "was withdrawn by an accepted decision".to_string(),
        NotOpen::Reads(status) => format!("reads `{status}` now"),
    };
    format!(
        "'{id}', which this session said it was working on, {what}, so the current increment is worked out again."
    )
}

/// Why no increment is current, on a design with `open` open increments. `what_next`'s handler says it through this
/// function too, so a write's reply and a read's never come to say it differently.
pub(crate) fn none_because(open: usize) -> String {
    if open == 0 {
        "No increment is current, because this design holds no open increment: plan one with plan_epoch."
            .to_string()
    } else {
        format!(
            "No increment is current, because none of the {open} open increment(s) holds unfinished work: give one \
             its steps (plan_epoch with `steps`), or say which one this session is on (`working_on`)."
        )
    }
}

/// That the increment could not be read after the call, with the failure.
fn not_read(failure: &str) -> String {
    format!("The call was carried out, and the increment could not be read after it: {failure}.")
}
