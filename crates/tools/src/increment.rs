//! What a write's reply says about the increment: the field `increment`, which `callpath`'s stage 12 puts on every
//! write's reply, and the argument `working_on`, which every tool that writes takes (interface 10, section 11;
//! interface 7, section 3; detailed design 11, "An addition on every write").
//!
//! It is not a handler: `callpath` asks [`after_a_write`] after a write's commit. Here are the shapes both hold, and
//! `on_planning` makes the field, or, in a build without `planning`, says that there is none.

use crate::answer::Answer;
use crate::below::Below;
use std::collections::BTreeSet;

use checks::plans::Open;
use graph::{ChangeList, Reader};
use serde_json::{Map, Value};

/// The argument every tool that writes takes: which open increment the session is working on.
pub const ARGUMENT: &str = "working_on";

/// The field every write's reply holds, on a design with an open increment.
pub const FIELD: &str = "increment";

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
    pub(crate) said: Option<String>,
    pub(crate) against: Option<String>,
    pub(crate) outside: u8,
    pub(crate) asked: bool,
    /// The open increments this session was asked about closing, with nothing open left in them.
    pub(crate) asked_to_close: BTreeSet<String>,
    /// The increment the session said last and then cleared, so clearing it is no way around marking it.
    pub(crate) cleared: Option<String>,
}

impl Held {
    /// The open increment the session said it is working on, if it said one and it was open when it was last read
    /// after a write. `callpath` hands it to every handler with the session's other facts
    /// ([`crate::served::Session`]), so that `what_next` answers inside the increment the session named; reading it
    /// changes nothing.
    pub fn said(&self) -> Option<&str> {
        self.said.as_deref()
    }
}

/// What the reply of a write says about the increment, and what the session holds from now on. `view` is the design
/// after the write's commit; `tool` is the name of the tool called; `held` is what the session held before the call.
/// The first answer is the reply's `increment`, or nothing on a design with no open increment and nothing to say of
/// what was sent. When the reading fails, the write stands: the field says so and the session is left as it was. A
/// build without `planning` says only that a `working_on` sent was not read.
pub fn after_a_write<B: Below>(
    view: &dyn Reader,
    before: Option<&dyn Reader>,
    tool: &str,
    wrote: &Wrote,
    said: &Said,
    held: &Held,
) -> (Option<Map<String, Value>>, Held) {
    crate::on_planning::after_a_write::<B>(view, before, tool, wrote, said, held)
}

/// The answer in place of a call that says the session goes on to another increment while the one it leaves is finished
/// and not marked (the owner's word of 2026-12-28); none for every other call. `view` is the design as the call will
/// leave it, so the call that marks the one may go on to the other. It is the one refusal an increment can bring. A build
/// without `planning` holds no session to it.
pub fn refused<B: Below>(view: &dyn Reader, said: &Said, held: &Held) -> Option<Answer> {
    crate::on_planning::refused::<B>(view, said, held)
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
