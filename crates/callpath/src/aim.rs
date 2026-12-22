//! A call on a hub (detailed design 12, files `aim.rs` and `size.rs`, "A call across a hub's members", choice P5):
//! stage 1's ask of `hub` where the call is aimed, and stages 4 to 12 run on each design it names, with the replies
//! handed back to `hub` to put together. A hub is a design whose call the host sent with a list of members; any other
//! call is on its one design, and nothing here touches it.
//!
//! `hub` says where, and marks and puts together what comes back; this runs the tool there, holds one member at a
//! time (choice H3), keeps the call's one clock, and holds a reply to its size with what the hub adds counted.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/view.rs` (`serve`, `serve_in_view`, `route`,
//! `on_member`, `budget_for`, `within_budget`, `noted`, `reply_value`, `view_result`).

use std::collections::BTreeSet;

use hub::aim::{Aim, Asked, MEMBER, aim, member_sent, take_marks_off};
use hub::clock::Clock;
use hub::finder::{Held, Members, NotFound};
use hub::together::{Answers, Its, Part, held_to, ran_on};
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::{Value, json};
use tools::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, chars_of, hold_a_merged_search};
use tools::list::Access;
use tools::served::Tool;

use crate::reply::refused_before_running;
use crate::session::{CallFacts, Connection, WayOfRunning};
use crate::stages::{Answered, Arguments, Checked, OpenDesign, Program, Ready, Trace};

/// The one tool whose reply on a hub is one list and not each design's own.
const SEARCH: &str = "search_design";

/// The tool that gives the whole of a document unless a size is named: it is held to a size only then.
const WHOLE_UNLESS_A_SIZE_IS_NAMED: &str = "get_instructions";

/// The argument a tool takes a time of its own by (`loop_status`), which a hub's clock follows.
const TIME: &str = "time_budget_ms";

/// Where a call runs, as stage 1 found it.
#[derive(Debug)]
pub(crate) enum To {
    /// The design the call came to, as any call.
    Here,
    /// The same, and the reply says that a hub was asked for and why this program serves none.
    HubNotServed(&'static str),
    /// The hub's own design alone, with a note on the reply.
    Hub(String),
    /// One member, with the ids the call passed that carried its mark.
    Member {
        id: String,
        passed: BTreeSet<String>,
    },
    /// Every design the caller may read, the hub first, within the clock's time: the call's own when its tool took
    /// one.
    Every { members: Members, time: Option<u64> },
}

/// `member`, as a call sent it, taken out before any other look at the arguments: it is never the tool's own.
#[derive(Debug)]
pub(crate) enum Sent {
    /// On a hub.
    ToAHub {
        member: Option<String>,
        members: Members,
    },
    /// On a design that is no hub, or that this program serves as none.
    Alone,
}

/// Stage 1's look at `member`: taken out of the arguments, and refused where it is not an id, or where there is no
/// hub to aim at. It comes before the tool is looked for, as in reflow2.
pub(crate) fn take_member(
    tool: &str,
    args: &mut Arguments,
    connection: &Connection,
    facts: &CallFacts,
) -> Result<Sent, Answered> {
    let bad = |why: String| Err(ErrorData::invalid_params(why, None));
    if let Some(members) = facts.finder.members() {
        let member = member_sent(args.take(MEMBER)).map_err(bad)?;
        return Ok(Sent::ToAHub { member, members });
    }
    let Some(sent) = args.take(MEMBER) else {
        return Ok(Sent::Alone);
    };
    if let Some(why) = facts.hub_not_served {
        return match member_sent(Some(sent)).map_err(bad)? {
            Some(member) if !facts.finder.is_here(&member) => {
                Err(bad(hub::aim::hub_not_served(&member, why)))
            }
            _ => Ok(Sent::Alone),
        };
    }
    // With no list of members, reflow2 reads the argument on a person's own machine, where it may name a design this
    // one pins, and on a server of many refuses it unread. Neither names a design here (interface 10, section 8), but
    // what each says of an argument that names none is kept.
    let read = connection.way == WayOfRunning::OwnMachine && tools::served::find(tool).is_some();
    if read && member_sent(Some(sent)).map_err(bad)?.is_none() {
        return Ok(Sent::Alone);
    }
    Err(Ok(refused_before_running(hub::aim::no_hub(tool))))
}

/// Stage 1: where the call runs. On a hub the arguments are walked once, their marks taken off and the members they
/// name noted, and `hub` says where. A member the caller may not read is refused here, in the finder's own words,
/// before the arguments are looked at further.
pub(crate) fn where_to(
    sent: Sent,
    tool: &Tool,
    args: &mut Arguments,
    facts: &CallFacts,
    trace: &mut Trace,
) -> Result<To, Answered> {
    let Sent::ToAHub { member, members } = sent else {
        return Ok(facts.hub_not_served.map_or(To::Here, To::HubNotServed));
    };
    let named = args.walk(1, trace, |args| take_marks_off(args, &members));
    let asked = Asked {
        tool: &tool.entry.name,
        writes: tool.access() == Access::Writes,
        stays: tool.entry.stays_on_the_hub(),
    };
    let aimed = aim(&asked, member.as_deref(), &named, &members)
        .map_err(|why| Err(ErrorData::invalid_params(why, None)))?;
    Ok(match aimed {
        Aim::Hub(None) => To::Here,
        Aim::Hub(Some(note)) => To::Hub(note),
        Aim::Member(id) => {
            if members.not_readable.contains(&id)
                && let Err(why) = facts.finder.find(&id, None)
            {
                return Err(Err(not_found(&id, &why)));
            }
            To::Member {
                id,
                passed: named.ids,
            }
        }
        Aim::Every => To::Every {
            members,
            time: if crate::stages::declares(tool, TIME) {
                args.get(TIME).and_then(Value::as_u64)
            } else {
                None
            },
        },
    })
}

impl Program {
    /// Stages 4 to 12, on each design the call is aimed at.
    pub(crate) fn run_where_aimed(
        &self,
        design: &OpenDesign,
        ready: Ready,
        facts: &CallFacts,
        trace: &mut Trace,
    ) -> Answered {
        let Ready { tool, to, call } = ready;
        let call = match (&to, call) {
            (_, Ok(call)) => call,
            // Refused before it ran, and aimed at a member, whose own refusal it is.
            (To::Member { id, passed }, Err(refused)) => {
                let held = facts.finder.find(id, None);
                let held = held.map_err(|why| not_found(id, &why))?;
                return marked(*refused, id, passed, held.design());
            }
            (_, Err(refused)) => return *refused,
        };
        match to {
            To::Here => self.run_on(design, call, facts, trace),
            To::HubNotServed(why) => {
                let note = hub::aim::alone(&design.id(), why);
                noted(self.run_on(design, call, facts, trace), &note)
            }
            To::Hub(note) => within_its_size(tool, call, &note, |call| {
                let answer = self.run_on(design, call, facts, trace);
                let own = size_of(&answer);
                (answer, own)
            }),
            To::Member { id, passed } => {
                // Held while the call runs on it, and while the ids of its reply are marked.
                let held = facts.finder.find(&id, None);
                let held = held.map_err(|why| not_found(&id, &why))?;
                let member = held.design();
                let facts = facts.on_a_member(&id);
                let answer = within_its_size(tool, call, &ran_on(&id), |call| {
                    let answer = self.run_on(member, call, &facts, trace);
                    let own = size_of(&answer);
                    (marked(answer, &id, &passed, member), own)
                });
                followed(held.as_ref(), answer)
            }
            To::Every { members, time } => {
                self.on_every_design(design, tool, &call, facts, trace, &members, time)
            }
        }
    }

    /// A read on the hub, then on each member the caller may read, one after another under one clock, counted from
    /// when the call arrived. One member is held at a time and let go before the next is asked for (choice H3), so a
    /// hub of any size needs one place under the limit of open designs for its members. A design whose turn the
    /// clock ends, or comes after it, is named as not reached; an open it did not wait for goes on.
    #[allow(clippy::too_many_arguments)]
    fn on_every_design(
        &self,
        design: &OpenDesign,
        tool: &Tool,
        call: &Checked,
        facts: &CallFacts,
        trace: &mut Trace,
        members: &Members,
        time: Option<u64>,
    ) -> Answered {
        let name = tool.entry.name.as_str();
        let clock = Clock::start(call.arrived(), time);
        let clock = self
            .hub_time
            .map_or(clock, |allowed| clock.allowing(allowed));
        let mut answers = Answers::new(name, members, clock);
        let nothing_passed = BTreeSet::new();
        // One design's turn: the call's own signal, raised of itself too when the clock ends.
        let mut turn = |design: &OpenDesign, mut facts: CallFacts, timed: bool| {
            if timed {
                facts.stop = facts.stop.with_time(clock.ends());
            }
            let answer = self.run_on(design, call.clone(), &facts, trace);
            (!facts.stop.time_stopped_it()).then_some(answer)
        };
        // A clock that ended before the hub's own turn, on a call that waited long, stops nothing of it: the design a
        // call came to is always read, as reflow2 reads it.
        match turn(design, facts.clone(), !clock.spent()) {
            Some(answer) => answers.answered(&members.hub, part(answer)),
            None => answers.not_reached(&members.hub, true),
        }
        for member in &members.readable {
            if clock.spent() {
                answers.not_reached(member, false);
                continue;
            }
            match facts.finder.find(member, Some(clock.ends())) {
                Err(NotFound::NotInTime(_)) => answers.not_reached(member, true),
                Err(why) => {
                    let why = not_found(member, &why).message.into_owned();
                    answers.answered(member, Part::Refused(why));
                }
                Ok(held) => match turn(held.design(), facts.on_a_member(member), true) {
                    Some(answer) => {
                        let answer = marked(answer, member, &nothing_passed, held.design());
                        answers.answered(member, part(answer));
                    }
                    None => answers.not_reached(member, true),
                },
            }
        }
        if name != SEARCH {
            let (reply, sentence) = answers.by_design();
            return Ok(of_every_design(reply, &sentence));
        }
        let tracked = call.args.get("tracked_designs").and_then(Value::as_bool);
        let reply = answers
            .merged_search((tracked == Some(true)).then_some(hub::together::TRACKED_DESIGNS));
        let size = call.general.budget_chars;
        let reply = hold_a_merged_search(reply, size.map_or(DEFAULT_REPLY_BUDGET_CHARS, whole));
        let sentence = answers.search_sentence(&reply);
        Ok(of_every_design(reply, &sentence))
    }
}

/// Why a member was not found, as the caller is told: reflow2's words for a member, which could not be "reached"
/// where a design named by an argument could not be "read".
fn not_found(member: &str, why: &NotFound) -> ErrorData {
    match why {
        NotFound::NotHere(words) => ErrorData::invalid_params(words.clone(), None),
        NotFound::NotNow(words) | NotFound::NotInTime(words) => {
            let read = format!("design {member} could not be read right now: ");
            let words = words.strip_prefix(&read).map_or_else(
                || words.clone(),
                |why| format!("design {member} could not be reached right now: {why}"),
            );
            ErrorData::internal_error(words, None)
        }
    }
}

/// `host` told that the call has run on a member; its failure is the answer, as it is for the design a call came to.
fn followed(held: &dyn Held<OpenDesign>, answer: Answered) -> Answered {
    held.follow_the_record()
        .map_err(|why| ErrorData::internal_error(why, None))?;
    answer
}

/// A member's answer with its ids marked: in the data of a reply, and in the words of a refusal. The text beside a
/// reply's data is a sentence, or a document, and is left.
fn marked(
    answer: Answered,
    member: &str,
    passed: &BTreeSet<String>,
    design: &OpenDesign,
) -> Answered {
    let view = design.design().view();
    let mut its = Its::new(member, &view, passed);
    match answer {
        Err(mut refused) => {
            refused.message = its.mark_words(&refused.message).into();
            Err(refused)
        }
        Ok(mut reply) if reply.is_error == Some(true) => {
            for block in &mut reply.content {
                if let Some(text) = block.as_text() {
                    *block = ContentBlock::text(its.mark_words(&text.text));
                }
            }
            Ok(reply)
        }
        Ok(mut reply) => {
            if let Some(data) = reply.structured_content.as_mut() {
                its.mark(data);
            }
            Ok(reply)
        }
    }
}

/// `note` on a reply, as `view_note`: in its data, or after the document of a reply that holds none. A refusal is
/// left as it is: its words say what happened.
fn noted(answer: Answered, note: &str) -> Answered {
    let mut reply = answer?;
    if reply.is_error == Some(true) {
        return Ok(reply);
    }
    match reply
        .structured_content
        .as_mut()
        .and_then(Value::as_object_mut)
    {
        Some(data) => {
            data.insert("view_note".into(), json!(note));
        }
        None => reply
            .content
            .push(ContentBlock::text(format!("view_note: {note}"))),
    }
    Ok(reply)
}

/// The words of a reply's text, one block after another.
fn text_of(reply: &CallToolResult) -> String {
    let texts: Vec<&str> = reply
        .content
        .iter()
        .filter_map(|block| block.as_text().map(|t| t.text.as_str()))
        .collect();
    texts.join("\n")
}

/// One design's answer, as `hub` puts it among the others.
fn part(answer: Answered) -> Part {
    match answer {
        Err(refused) => Part::Refused(refused.message.into_owned()),
        Ok(reply) if reply.is_error == Some(true) => Part::Refused(text_of(&reply)),
        Ok(reply) => match reply.structured_content {
            Some(data) => Part::Data(data),
            None => Part::Words(text_of(&reply)),
        },
    }
}

/// The reply of every design as the protocol's: the data, and in the text the sentence that says whose it is, before
/// the one every reply carries.
fn of_every_design(reply: Value, sentence: &str) -> CallToolResult {
    let mut result = CallToolResult::structured(reply);
    result.content = vec![ContentBlock::text(format!(
        "{sentence}\n\n{}",
        tools::answer::structured_only()
    ))];
    result
}

fn whole(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// How many characters a reply's data is; `None` for a refusal, and for a reply that holds none.
fn size_of(answer: &Answered) -> Option<usize> {
    let reply = answer.as_ref().ok()?;
    if reply.is_error == Some(true) {
        return None;
    }
    reply.structured_content.as_ref().map(chars_of)
}

/// Stage 10 on a hub (choice P5): the call run by `run` on its one design, `note` put on its reply, and the whole,
/// what the hub adds counted, held to the size the call named, or the one every reply is held to. Over it, the design
/// is asked again at what it answered less what was over, at most four times, and the note says so. `run` answers the
/// reply with its ids marked, and how long the design's own was before that.
///
/// It is lowered from what the design answered and not from what it was asked: a design lists whole rows, so its reply
/// sits anywhere up to a row below what it was asked, and lowering the ask would spend that room first and change
/// nothing (reflow2's `within_budget`). A write is never run twice, and a tool that takes no size is not held to one.
fn within_its_size(
    tool: &Tool,
    call: Checked,
    note: &str,
    mut run: impl FnMut(Checked) -> (Answered, Option<usize>),
) -> Answered {
    let named = call.general.budget_chars.map(whole);
    let size = if tool.access() == Access::Writes || !crate::stages::declares(tool, "budget_chars")
    {
        None
    } else if tool.entry.name == WHOLE_UNLESS_A_SIZE_IS_NAMED {
        named
    } else {
        Some(named.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS))
    };
    let Some(size) = size else {
        return noted(run(call).0, note);
    };
    let (first, mut own) = run(call.clone());
    let mut answer = noted(first, note);
    let mut asked = size;
    for _ in 0..4 {
        let Some(over) = size_of(&answer).filter(|now| *now > size).map(|n| n - size) else {
            break;
        };
        let lower = own.map_or(asked, |own| own.min(asked)).saturating_sub(over);
        if lower == 0 || lower == asked {
            break;
        }
        asked = lower;
        let mut again = call.clone();
        again.general.budget_chars = Some(asked as u64);
        let (reply, now) = run(again);
        own = now;
        answer = noted(reply, &held_to(note, size, asked));
    }
    answer
}
