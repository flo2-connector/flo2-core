//! A call on a hub (detailed design 12, files `aim.rs` and `size.rs`, "A call across a hub's members", choice P5):
//! stage 1's ask of `hub` where the call is aimed, and stages 4 to 12 run on each design it names, with the replies
//! handed back to `hub` to put together. A hub is a design whose call the host sent with a list of members; any other
//! call is on its one design, and nothing here touches it.
//!
//! `hub` says where, and marks and puts together what comes back; this runs the tool there, holds one member at a
//! time (choice H3), keeps the call's one clock, and holds a reply to its size with what the hub adds counted.
//!
//! It also carries a change's spread into the hub's other designs (detailed design 9, "Carrying a change's spread into
//! other members"): `propagate_from`'s walk of the design it runs on is made first, that design is let go, `hub` carries
//! the walk on through the call's finder, and the handler is then handed what was found. No handler is handed the
//! finder for it.
//!
//! And before a call runs on a design whose reasoning rests on records of others, `hub` reads those there (detailed
//! design 9, "A premise another design holds"): what they read is put beside what the call reads through, and goes when
//! the call does. The design is let go meanwhile where the finder gave it.
//!
//! On a person's own machine there is no hub, and a design that pins others stands in for one, for reading only (build 8,
//! step 12): a read that names a pinned design runs on that design's export, and `search_design` with
//! `tracked_designs` on this design and each one it pins. The finder gives each, read from its file, as it gives a
//! hub's member. A read that names none runs here alone, and so does every write that names none.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/view.rs` (`serve`, `serve_in_view`, `route`,
//! `on_member`, `budget_for`, `within_budget`, `noted`, `reply_value`, `view_result`) and `service/tracked.rs` (`serve`,
//! `route`, `search`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use graph::{Beside, StopSignal};
use hub::aim::{
    Aim, AimAtPins, Asked, MEMBER, aim, aim_at_pins, member_sent, pinned_not_read, take_marks_off,
};
use hub::clock::Clock;
use hub::far::{NamedElsewhere, Until};
use hub::finder::{Held, Members, NotFound};
use hub::pins::{NotSearched, Pinned, Pins};
use hub::together::{Answers, Part, held_to, ran_on, read_from_its_export};
use hub::walk::Carried;
use kinds::common::held_elsewhere::Written;
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::{Value, json};
use tools::answer::Answer;
use tools::answer::budget::{
    DEFAULT_REPLY_BUDGET_CHARS, EVERY_DESIGN_REPLY_CHARS, chars_of, fair_share,
    hold_a_merged_search, hold_every_design,
};
use tools::held_elsewhere::Made;
use tools::list::Access;
use tools::served::{Handler, Opened, Tool};

use crate::below::Below;
use crate::reply::{from_answer, refused_before_running};
use crate::session::{CallFacts, Connection, Stop, WayOfRunning};
use crate::stages::{Answered, Arguments, Checked, Program, Ready, StepFour, Trace};

/// The tool that says, on a hub itself, what is open in each of its designs.
const LOOP_STATUS: &str = "loop_status";

/// The field it says that in.
const OPEN_NOW: &str = "open_now";

/// The one tool whose reply on a hub is one list and not each design's own.
const SEARCH: &str = "search_design";

/// The tool that gives the whole of a document unless a size is named: it is held to a size only then.
const WHOLE_UNLESS_A_SIZE_IS_NAMED: &str = "get_instructions";

/// The argument that asks a search to be over the pinned designs too.
const TRACKED: &str = "tracked_designs";

/// The one tool that reads the design and yet writes, when it is given a path: a file.
const WRITES_A_FILE: &str = "export_graph";

/// The argument a tool takes a time of its own by (`loop_status`), which a hub's clock follows.
const TIME: &str = "time_budget_ms";

/// What the hub's own reply says of all of its designs, taken out of it to stand once beside every design's reply, where no
/// share of a size can leave it out.
fn the_table(reply: &mut Value, hub: &str) -> Option<Value> {
    let own = reply.get_mut("by_design")?.get_mut(hub)?;
    own.as_object_mut()?.remove(OPEN_NOW)
}

/// Where a call runs, as stage 1 found it.
#[derive(Debug)]
pub(crate) enum To {
    /// The design the call came to, as any call.
    Here,
    /// The same, and the reply says that a hub was asked for and why this program serves none.
    HubNotServed(&'static str),
    /// The same, with a note on the reply: `member` named the design itself, on a person's own machine.
    Noted(String),
    /// One pinned design, read from its export at `path`, with the ids the call passed that carried its mark.
    Pinned {
        id: String,
        path: String,
        passed: BTreeSet<String>,
    },
    /// A search of the design the call came to and of each design it pins, on a person's own machine.
    EveryPin(Pins),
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
    /// On a person's own machine, where a design may pin others: the member named, when one is, and the pins, which
    /// are read only when they matter.
    OwnMachine {
        member: Option<String>,
        pins: Option<Pins>,
    },
}

/// The designs the one the call came to pins, on a person's own machine; `None` when it pins none.
fn pins_of<D>(facts: &CallFacts<D>) -> Result<Option<Pins>, Answered> {
    match facts.finder.pins() {
        None => Ok(None),
        Some(Ok(pins)) => Ok(Some(pins).filter(|pins| !pins.pinned.is_empty())),
        Some(Err(why)) => Err(Err(ErrorData::internal_error(
            format!("could not read this design's declared dependencies: {why}"),
            None,
        ))),
    }
}

/// Stage 1 on a person's own machine: where a call runs on a design that may pin others. A search asked to be over
/// them is looked for first, and its other arguments are never read for a mark; the arguments of a write that names no
/// member are the design's own, whatever they begin with. Any other call's are walked once, their marks taken off, and
/// `hub` says where.
fn where_to_on_ones_own<D: Opened>(
    member: Option<String>,
    pins: Option<Pins>,
    tool: &Tool<D>,
    args: &mut Arguments,
    facts: &CallFacts<D>,
    trace: &mut Trace,
) -> Result<To, Answered> {
    let name = tool.entry.name.as_str();
    let writes = tool.access() == Access::Writes
        || (name == WRITES_A_FILE && args.get("path").is_some_and(|path| !path.is_null()));
    let tracked = name == SEARCH && args.get(TRACKED).and_then(Value::as_bool) == Some(true);
    if member.is_none() && writes {
        return Ok(To::Here);
    }
    let pins = match pins {
        Some(pins) => pins,
        None => match pins_of(facts)? {
            Some(pins) => pins,
            None => return Ok(To::Here),
        },
    };
    if member.is_none() && tracked {
        args.take(TRACKED);
        return Ok(To::EveryPin(pins));
    }
    let members = pins.as_members();
    let named = args.walk(1, trace, |args| take_marks_off(args, &members));
    let asked = Asked {
        tool: name,
        writes,
        stays: false,
    };
    let aimed = aim_at_pins(&asked, member.as_deref(), &named, &pins)
        .map_err(|why| Err(ErrorData::invalid_params(why, None)))?;
    Ok(match aimed {
        AimAtPins::Here(None) => To::Here,
        AimAtPins::Here(Some(note)) => To::Noted(note),
        AimAtPins::Pinned(id) => {
            // One export searched alone is no search of the pinned designs.
            args.take(TRACKED);
            let export = pins.named(&id).and_then(|pin| pin.read_at.export.clone());
            To::Pinned {
                id,
                path: export.unwrap_or_default(),
                passed: named.ids,
            }
        }
    })
}

/// Stage 1: where the call runs. On a hub the arguments are walked once, their marks taken off and the members they
/// name noted, and `hub` says where. A member the caller may not read is refused here, in the finder's own words,
/// before the arguments are looked at further.
pub(crate) fn where_to<D: Opened>(
    sent: Sent,
    tool: &Tool<D>,
    args: &mut Arguments,
    facts: &CallFacts<D>,
    trace: &mut Trace,
) -> Result<To, Answered> {
    let (member, members) = match sent {
        Sent::ToAHub { member, members } => (member, members),
        Sent::Alone => return Ok(facts.hub_not_served.map_or(To::Here, To::HubNotServed)),
        Sent::OwnMachine { member, pins } => {
            return where_to_on_ones_own(member, pins, tool, args, facts, trace);
        }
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

impl<B: Below> Program<B> {
    /// Stage 1's look at `member`: taken out of the arguments, and refused where it is not an id, or where there is no
    /// hub to aim at. It comes before the tool is looked for, as in reflow2.
    pub(crate) fn take_member(
        &self,
        tool: &str,
        args: &mut Arguments,
        connection: &Connection,
        facts: &CallFacts<B::Design>,
    ) -> Result<Sent, Answered> {
        let bad = |why: String| Err(ErrorData::invalid_params(why, None));
        if let Some(members) = facts.finder.members() {
            let member = member_sent(args.take(MEMBER)).map_err(bad)?;
            return Ok(Sent::ToAHub { member, members });
        }
        // Where a pin may be a way to another design: a tool there is not is one design's to refuse, as in reflow2.
        let may_aim = facts.hub_not_served.is_none()
            && connection.way == WayOfRunning::OwnMachine
            && self.find(tool).is_some();
        let Some(sent) = args.take(MEMBER) else {
            return Ok(if may_aim {
                Sent::OwnMachine {
                    member: None,
                    pins: None,
                }
            } else {
                Sent::Alone
            });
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
        // one pins, and on a server of many refuses it unread. Sent as null it is no aim at all there, and nothing else of
        // the call is looked at for one; and a design that pins none has nothing to aim at.
        if may_aim {
            let Some(member) = member_sent(Some(sent)).map_err(bad)? else {
                return Ok(Sent::Alone);
            };
            if let Some(pins) = pins_of(facts)? {
                return Ok(Sent::OwnMachine {
                    member: Some(member),
                    pins: Some(pins),
                });
            }
        }
        Err(Ok(refused_before_running(hub::aim::no_hub(tool))))
    }

    /// Stages 4 to 12, on each design the call is aimed at.
    pub(crate) fn run_where_aimed(
        &self,
        design: &B::Design,
        ready: Ready<B::Design>,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
    ) -> Answered {
        let Ready { tool, to, call } = ready;
        let call = match (&to, call) {
            (_, Ok(call)) => call,
            // Refused before it ran, and aimed at a member, whose own refusal it is.
            (To::Member { id, passed }, Err(refused)) => {
                let held = facts.finder.find(id, None);
                let held = held.map_err(|why| not_found(id, &why))?;
                return self.marked(*refused, id, passed, held.design());
            }
            // And aimed at a pinned design, once its export is known to read.
            (To::Pinned { id, passed, .. }, Err(refused)) => {
                let held = pinned(tool, id, facts)?;
                return self.marked(*refused, id, passed, held.design());
            }
            (_, Err(refused)) => return *refused,
        };
        // What is open in a hub's designs is asked where the hub's own design answers, alone or first of all.
        let on_the_hub = matches!(to, To::Hub(_) | To::Every { .. });
        // What ties a hub's designs together is read where its own design answers on a person's own machine.
        let here = !matches!(to, To::Pinned { .. } | To::Member { .. });
        let call = self.with_the_places(design, tool, call, facts, [on_the_hub, here]);
        match to {
            To::Here => {
                let call = self.here(design, call, facts, trace)?;
                let mut made = Made::default();
                let answer = self.run_on_telling(design, tool, call, facts, trace, &mut made);
                let written = self.written_once(design, facts, &made);
                self.with_what_others_hold(answer, design, facts, None, &made, &written)
            }
            To::HubNotServed(why) => {
                let note = hub::aim::alone(&design.identity().id, why);
                let call = self.here(design, call, facts, trace)?;
                noted(self.run_on(design, tool, call, facts, trace), &note)
            }
            To::Noted(note) => {
                let mut made = Made::default();
                let answer = self.run_on_telling(design, tool, call, facts, trace, &mut made);
                let written = self.written_once(design, facts, &made);
                let answer =
                    self.with_what_others_hold(answer, design, facts, None, &made, &written);
                noted(answer, &note)
            }
            To::Pinned { id, path, passed } => {
                let held = pinned(tool, &id, facts)?;
                let facts = facts.on_a_member(&id);
                let answer = self.run_on(held.design(), tool, call.only_reading(), &facts, trace);
                let answer = self.marked(answer, &id, &passed, held.design());
                noted(answer, &read_from_its_export(&id, &path))
            }
            To::EveryPin(pins) => self.on_every_pin(design, tool, &call, facts, trace, &pins),
            To::Hub(note) => {
                let mut call = call;
                let mut far = self.far_ends(&mut call, &design.identity().id, facts, trace);
                call.beside = self
                    .rests_on(&mut far, design, &call, &unhurried(&facts.stop))
                    .map_err(|why| not_found(&design.identity().id, &why))?;
                if let Some(mut walks) = self.walks(tool, facts, self.clock(&call, None)) {
                    let started = self.set_out(design, &call, facts.stop.signal());
                    call.carried = self.carried_on(&mut walks, &mut far, started)?;
                }
                let mut made = Made::default();
                let answer = within_its_size(tool, call, &note, |call| {
                    let answer = self.run_on_telling(design, tool, call, facts, trace, &mut made);
                    let own = size_of(tool, &answer);
                    (answer, own)
                });
                let written = self.written_once(design, facts, &made);
                self.with_what_others_hold(answer, design, facts, None, &made, &written)
            }
            To::Member { id, passed } => {
                let mut call = call;
                let mut far = self.far_ends(&mut call, &id, facts, trace);
                let mut walks = self.walks(tool, facts, self.clock(&call, None));
                // Held while the call runs on it, and while the ids of its reply are marked.
                let until = unhurried(&facts.stop);
                let found = self.found(&id, facts, &call, &mut far, walks.as_mut(), &until);
                let (held, call) = found.map_err(|why| not_found(&id, &why))?;
                let member = held.design();
                let call = match call {
                    Ok(call) => call,
                    Err(failed) => return self.marked(Err(failed), &id, &passed, member),
                };
                let on_it = facts.on_a_member(&id);
                let mut made = Made::default();
                let answer = within_its_size(tool, call, &ran_on(&id), |call| {
                    let answer = self.run_on_telling(member, tool, call, &on_it, trace, &mut made);
                    let own = size_of(tool, &answer);
                    (self.marked(answer, &id, &passed, member), own)
                });
                let written = self.written_once(member, facts, &made);
                let answer = followed(held.as_ref(), answer);
                // Let go before another is asked for (choice H3).
                drop(held);
                self.with_what_others_hold(answer, design, facts, Some(&id), &made, &written)
            }
            To::Every { members, time } => {
                self.on_every_design(design, tool, &call, facts, trace, &members, time)
            }
        }
    }

    /// The call, with what the other designs it may read say of one another, for a tool that says what the loop is owed:
    /// `loop_status`, and `open_questions` of an empty list. Read once for a call, before any design it is aimed at is held,
    /// and under a clock of its own. `loop_status` `on_the_hub` itself is told too what is open in each of its designs, and a
    /// hub on a person's own machine what ties its designs together, each under another.
    fn with_the_places(
        &self,
        design: &B::Design,
        tool: &Tool<B::Design>,
        mut call: Checked,
        facts: &CallFacts<B::Design>,
        [on_the_hub, asks_here]: [bool; 2],
    ) -> Checked {
        if matches!(tool.handler, Handler::ReadsPlaced(_)) {
            let here = design.identity().id;
            let until = within(facts, hub::place::PLACES_TIME);
            let mut places = self.below.places(&*facts.finder, &here, &until);
            if let Some(places) = &mut places
                && tool.entry.name == LOOP_STATUS
            {
                if on_the_hub {
                    let until = within(facts, hub::place::OPEN_TIME);
                    places.open = self.below.open_across(&*facts.finder, &until);
                }
                if asks_here {
                    let until = within(facts, hub::place::PLACES_TIME);
                    places.tied = self.below.tied(&*facts.finder, &here, &until);
                }
            }
            call.places = places.map(Arc::new);
        }
        call
    }

    /// What a write made that another design may hold already, read in `design`, which now holds it; nothing where the call
    /// can reach no other.
    fn written_once(
        &self,
        design: &B::Design,
        facts: &CallFacts<B::Design>,
        made: &Made,
    ) -> Vec<Written> {
        let finder = &facts.finder;
        let reaches_others = || {
            finder.members().is_some()
                || finder.readable().is_some()
                || matches!(finder.pins(), Some(Ok(pins)) if !pins.pinned.is_empty())
        };
        if made.0.is_empty() || !self.keeps(StepFour::Increment) || !reaches_others() {
            return Vec::new();
        }
        let view = design.seen(facts.stop.signal(), None);
        self.below.written_once(&view, made)
    }

    /// A write's answer, with what the hub's other designs hold already of what it made: asked of each in turn, under a
    /// clock of its own, once the design it wrote to is let go where the finder gave it. `here` is the design the call came
    /// to, and `member` the one written to when it is another. The write has committed, and nothing here fails it.
    fn with_what_others_hold(
        &self,
        answer: Answered,
        here: &B::Design,
        facts: &CallFacts<B::Design>,
        member: Option<&str>,
        made: &Made,
        written: &[Written],
    ) -> Answered {
        let mut reply = answer?;
        let data = reply.structured_content.as_mut();
        let Some(data) = data.and_then(Value::as_object_mut) else {
            return Ok(reply);
        };
        if written.is_empty() {
            return Ok(reply);
        }
        let here = here.identity().id;
        let until = within(facts, hub::twice::TWICE_TIME);
        let of = member.unwrap_or(&here);
        let found = self
            .below
            .held_elsewhere(&*facts.finder, &here, of, written, &until);
        let mark = |id: &str| member.map_or_else(|| id.to_string(), |m| format!("{m}:{id}"));
        if let Some(field) = tools::held_elsewhere::field(&found, made, &mark) {
            data.insert(tools::held_elsewhere::FIELD.into(), field);
        }
        Ok(reply)
    }

    /// A read on the hub, then on each member the caller may read, one after another under one clock, counted from
    /// when the call arrived. One member is held at a time and let go before the next is asked for (choice H3), so a
    /// hub of any size needs one place under the limit of open designs for its members. A design whose turn the
    /// clock ends, or comes after it, is named as not reached; an open it did not wait for goes on.
    #[allow(clippy::too_many_arguments)]
    fn on_every_design(
        &self,
        design: &B::Design,
        tool: &Tool<B::Design>,
        call: &Checked,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
        members: &Members,
        time: Option<u64>,
    ) -> Answered {
        let name = tool.entry.name.as_str();
        let clock = self.clock(call, time);
        let mut walks = self.walks(tool, facts, clock);
        let mut far = self.nothing_read(facts);
        let mut answers = Answers::new(name, members, clock);
        let nothing_passed = BTreeSet::new();
        // How long each member's reply was before its ids were marked.
        let mut own_sizes = BTreeMap::new();
        // One design's turn: the call's own signal, raised of itself too when the clock ends. `call` has what was read of
        // other designs for it, or is why its walk failed, which is then its answer.
        let timed = facts.stop.with_time(clock.ends());
        let timed_out = Until {
            by: Some(clock.ends()),
            stop: timed.signal(),
        };
        let mut turn =
            |design: &B::Design, mut facts: CallFacts<B::Design>, stop: &Stop, call: Prepared| {
                facts.stop = stop.clone();
                let answer = call.and_then(|call| self.run_on(design, tool, call, &facts, trace));
                (!stop.time_stopped_it()).then_some(answer)
            };
        // A clock that ended before the hub's own turn, on a call that waited long, stops nothing of it: the design a
        // call came to is always read, as reflow2 reads it. Its walk may take the clock to its end, and it is read then
        // too.
        let hubs = |spent: bool| if spent { &facts.stop } else { &timed };
        let until = if clock.spent() {
            unhurried(&facts.stop)
        } else {
            timed_out.clone()
        };
        let answered = match self.rests_on(&mut far, design, call, &until) {
            Err(_) => None,
            Ok(beside) => {
                let mut call = call.clone();
                call.beside = beside;
                let call = match walks.as_mut() {
                    Some(walks) => {
                        let started = self.set_out(design, &call, hubs(clock.spent()).signal());
                        self.carried_on(walks, &mut far, started)
                            .map(|carried| call.carrying(carried))
                    }
                    None => Ok(call),
                };
                turn(design, facts.clone(), hubs(clock.spent()), call)
            }
        };
        match answered {
            Some(answer) => answers.answered(&members.hub, part(answer)),
            None => answers.not_reached(&members.hub, true),
        }
        for member in &members.readable {
            if clock.spent() {
                answers.not_reached(member, false);
                continue;
            }
            match self.found(member, facts, call, &mut far, walks.as_mut(), &timed_out) {
                Err(NotFound::NotInTime(_)) => answers.not_reached(member, true),
                Err(why) => {
                    let why = not_found(member, &why).message.into_owned();
                    answers.answered(member, Part::Refused(why));
                }
                Ok((held, call)) => {
                    let facts = facts.on_a_member(member);
                    match turn(held.design(), facts, &timed, call) {
                        Some(answer) => {
                            if let Some(own) = size_of(tool, &answer) {
                                own_sizes.insert(member.clone(), own);
                            }
                            let answer =
                                self.marked(answer, member, &nothing_passed, held.design());
                            answers.answered(member, part(answer));
                        }
                        None => answers.not_reached(member, true),
                    }
                }
            }
        }
        if name != SEARCH {
            let (mut reply, sentence) = answers.by_design();
            let table = the_table(&mut reply, &members.hub);
            let size = size_of_every_design(tool, call)
                .map(|size| size.saturating_sub(table.as_ref().map_or(0, chars_of)));
            if let Some(size) = size
                && chars_of(&reply) > size
            {
                self.ask_for_a_share(
                    &mut reply, size, design, tool, call, facts, trace, clock, &own_sizes, &far,
                );
                // Asked again, the hub said it again.
                the_table(&mut reply, &members.hub);
                reply = hold_every_design(reply, size, name);
            }
            if let Some(table) = table {
                reply[OPEN_NOW] = table;
            }
            return Ok(of_every_design(reply, &sentence));
        }
        let tracked = call.args.get(TRACKED).and_then(Value::as_bool);
        let reply = answers
            .merged_search((tracked == Some(true)).then_some(hub::together::TRACKED_DESIGNS));
        let size = call.general.budget_chars;
        let reply = hold_a_merged_search(reply, size.map_or(DEFAULT_REPLY_BUDGET_CHARS, whole));
        let sentence = answers.search_sentence(&reply);
        Ok(of_every_design(reply, &sentence))
    }

    /// The designs whose replies are over their share of `size` asked again at that share, so that each shortens its own
    /// reply by its own tool's rules before `hold_every_design` holds the whole. A tool that takes no size, and one whose
    /// walk was carried over the hub, is not asked again; nor is anything once the clock has ended: what it answered
    /// first stands, and is held all the same.
    #[allow(clippy::too_many_arguments)]
    fn ask_for_a_share(
        &self,
        reply: &mut Value,
        size: usize,
        design: &B::Design,
        tool: &Tool<B::Design>,
        call: &Checked,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
        clock: Clock,
        own_sizes: &BTreeMap<String, usize>,
        far: &B::Far<'_>,
    ) {
        if !crate::stages::declares(tool, "budget_chars")
            || matches!(tool.handler, Handler::ReadsCarried(_))
        {
            return;
        }
        let whole = chars_of(reply);
        let Some(parts) = reply["by_design"].as_object_mut() else {
            return;
        };
        if parts.len() < 2 {
            return;
        }
        let sizes: Vec<usize> = parts.values().map(chars_of).collect();
        let round = whole.saturating_sub(sizes.iter().sum());
        let share = fair_share(&sizes, size.saturating_sub(round));
        let stop = facts.stop.with_time(clock.ends());
        for ((id, part), now) in parts.iter_mut().zip(sizes) {
            // A refusal and a document are as long as they are, whatever size is asked for.
            if now <= share || part.get("error").is_some() || part.get("text").is_some() {
                continue;
            }
            if clock.spent() {
                return;
            }
            // The marks on a member's ids are put on after the tool has held its reply, so it is asked for less by them.
            let own = own_sizes.get(id).copied().unwrap_or(now);
            let mut again = call.clone();
            again.general.budget_chars = Some((share * own / now) as u64);
            again.beside = self.below.known(far, id);
            let answer = if own_sizes.contains_key(id) {
                let Ok(held) = facts.finder.find(id, Some(clock.ends())) else {
                    continue;
                };
                let mut facts = facts.on_a_member(id);
                facts.stop = stop.clone();
                let answer = self.run_on(held.design(), tool, again, &facts, trace);
                self.marked(answer, id, &BTreeSet::new(), held.design())
            } else {
                let mut facts = facts.clone();
                facts.stop = stop.clone();
                self.run_on(design, tool, again, &facts, trace)
            };
            if stop.time_stopped_it() {
                return;
            }
            if let Some(shorter) = answer.ok().and_then(|reply| reply.structured_content)
                && shorter.is_object()
                && chars_of(&shorter) < now
            {
                *part = shorter;
            }
        }
    }

    /// `search_design` on the design the call came to, then on each design it pins whose export reads, one after
    /// another and one held at a time, and the hits put in one list. The call's one clock bounds them, and no count: a
    /// design whose turn it ended is named, and one begun is searched to its end. A call that is stopped reads no more.
    fn on_every_pin(
        &self,
        design: &B::Design,
        tool: &Tool<B::Design>,
        call: &Checked,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
        pins: &Pins,
    ) -> Answered {
        let own = self.run_on(design, tool, call.clone(), facts, trace);
        let mut parts = vec![(pins.here.as_str(), part(own))];
        let mut searched: Vec<&Pinned> = Vec::new();
        let mut unsearched: Vec<NotSearched> = Vec::new();
        let clock = self.clock(call, None);
        for pin in &pins.pinned {
            let id = pin.design.as_str();
            if clock.spent() {
                let why = format!(
                    "the call's time ran out before its export was read; search it with `{MEMBER}: \"{id}\"`"
                );
                unsearched.push(pin.not_searched("not_read", why));
                continue;
            }
            match facts.finder.find(id, None) {
                Ok(held) => {
                    let facts = facts.on_a_member(id);
                    let call = call.clone().only_reading();
                    let answer = self.run_on(held.design(), tool, call, &facts, trace);
                    let answer = self.marked(answer, id, &BTreeSet::new(), held.design());
                    parts.push((id, part(answer)));
                    searched.push(pin);
                }
                Err(why) => {
                    let (state, why) = state_of(&why);
                    unsearched.push(pin.not_searched(state, why.to_string()));
                }
            }
        }
        let ids: Vec<String> = searched.iter().map(|pin| pin.design.clone()).collect();
        let members = Members {
            hub: pins.here.clone(),
            readable: ids.clone(),
            named: ids,
            not_readable: Vec::new(),
        };
        let mut answers = Answers::new(SEARCH, &members, clock);
        for (id, part) in parts {
            answers.answered(id, part);
        }
        let (reply, sentence) = answers.over_pins(pins, &searched, unsearched);
        Ok(of_every_design(reply, &sentence))
    }
}

/// A pinned design, read from its export and held; or the refusal of the call that was aimed at it.
fn pinned<D: Opened>(
    tool: &Tool<D>,
    id: &str,
    facts: &CallFacts<D>,
) -> Result<Box<dyn Held<D>>, ErrorData> {
    facts.finder.find(id, None).map_err(|why| {
        let (state, why) = state_of(&why);
        ErrorData::invalid_params(pinned_not_read(&tool.entry.name, id, state, why), None)
    })
}

/// reflow2's state for a pinned design that was not read, and why.
fn state_of(why: &NotFound) -> (&'static str, &str) {
    match why {
        NotFound::NotRead { state, why } => (state, why),
        other => ("unreadable", other.words()),
    }
}

impl<B: Below> Program<B> {
    /// The clock of a call that reads a hub's other designs, counted from when it arrived; `time` is the time it gave
    /// its own tool.
    fn clock(&self, call: &Checked, time: Option<u64>) -> Clock {
        let clock = Clock::start(call.arrived(), time);
        self.hub_time
            .map_or(clock, |allowed| clock.allowing(allowed))
    }
}

/// What a design's walk was carried into, for the call that runs on it; `None` when the call has none to carry; or the
/// failure of the walk, which is then the call's answer.
type Walked = Result<Option<Arc<Carried>>, ErrorData>;

/// A call as it runs on one design, with what was read of other designs for it; or the failure of its walk.
type Prepared = Result<Checked, ErrorData>;

/// A design held for the call, and the call as it runs on it.
type Found<D> = (Box<dyn Held<D>>, Prepared);

/// The tools whose answers say nothing of any reasoning: nothing is read of another design for one of them, though the
/// design rests on some.
const SAY_NOTHING_OF_REASONING: [&str; 5] = [
    "describe_schema",
    "find_tools",
    "get_instructions",
    "get_skill",
    SEARCH,
];

/// No clock: what stops the reading is the call's own signal.
fn unhurried(stop: &Stop) -> Until {
    Until {
        by: None,
        stop: stop.signal(),
    }
}

impl<B: Below> Program<B> {
    /// Nothing read of other designs yet, on a call that names none of theirs.
    fn nothing_read<'a>(&self, facts: &'a CallFacts<B::Design>) -> B::Far<'a> {
        self.below
            .far_ends(&*facts.finder, NamedElsewhere::default())
    }

    /// What the reasoning of `design`, which is held for the whole call, rests on in other designs.
    fn rests_on(
        &self,
        far: &mut B::Far<'_>,
        design: &B::Design,
        call: &Checked,
        until: &Until,
    ) -> Result<Option<Beside>, NotFound> {
        if SAY_NOTHING_OF_REASONING.contains(&call.tool_name()) {
            return Ok(None);
        }
        self.below
            .read_for_the_one_here(far, &design.identity().id, design, until)
    }

    /// What the design `on` rests on elsewhere, not read yet; for a write that may reach other designs, with what it names
    /// there, since its reply says what a claim reads once it is made.
    fn far_ends<'a>(
        &self,
        call: &mut Checked,
        on: &str,
        facts: &'a CallFacts<B::Design>,
        trace: &mut Trace,
    ) -> B::Far<'a> {
        if !call.writes_what_it_names() || facts.finder.may_read(on).is_none() {
            return self.nothing_read(facts);
        }
        let named = call
            .args
            .walk(4, trace, |args| NamedElsewhere::in_arguments(args));
        self.below.far_ends(&*facts.finder, named)
    }

    /// The call as it runs on the design it came to and on no other.
    fn here(
        &self,
        design: &B::Design,
        mut call: Checked,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
    ) -> Prepared {
        let id = design.identity().id;
        let mut far = self.far_ends(&mut call, &id, facts, trace);
        call.beside = self
            .rests_on(&mut far, design, &call, &unhurried(&facts.stop))
            .map_err(|why| not_found(&id, &why))?;
        Ok(call)
    }

    /// The walks of a call through a hub, for the tool that has one to carry: `propagate_from`.
    fn walks<'a>(
        &self,
        tool: &Tool<B::Design>,
        facts: &'a CallFacts<B::Design>,
        clock: Clock,
    ) -> Option<B::Walks<'a>> {
        if !matches!(tool.handler, Handler::ReadsCarried(_)) {
            return None;
        }
        let stop = facts.stop.with_time(clock.ends()).signal();
        self.below.walks(&*facts.finder, clock, stop)
    }

    /// The call's own walk of `design`, not carried on yet.
    fn set_out(
        &self,
        design: &B::Design,
        call: &Checked,
        stop: StopSignal,
    ) -> Result<Option<Carried>, ErrorData> {
        let view = design.seen(stop, call.beside.clone());
        let started = self
            .below
            .set_out(design, &view, &|name| call.args.get(name));
        started.or_else(|why| from_answer(Answer::Failure(why)).map(|_| None))
    }

    /// That walk, carried on into the hub's other designs.
    fn carried_on(
        &self,
        walks: &mut B::Walks<'_>,
        far: &mut B::Far<'_>,
        started: Result<Option<Carried>, ErrorData>,
    ) -> Walked {
        Ok(started?.map(|mut carried| {
            self.below.carry_on(walks, far, &mut carried);
            Arc::new(carried)
        }))
    }

    /// `member`, found and held for the call, and the call as it runs on it. Where its reasoning rests on other designs it is
    /// let go while they are read; and where the call has a walk to carry on, the member is held while it is walked, let go
    /// while the others are, and found again: one member is held at a time (choice H3).
    fn found(
        &self,
        member: &str,
        facts: &CallFacts<B::Design>,
        call: &Checked,
        far: &mut B::Far<'_>,
        walks: Option<&mut B::Walks<'_>>,
        until: &Until,
    ) -> Result<Found<B::Design>, NotFound> {
        let mut held = facts.finder.find(member, until.by)?;
        let mut call = call.clone();
        if !SAY_NOTHING_OF_REASONING.contains(&call.tool_name()) {
            held = self.below.read_for_one_held(far, member, held, until)?;
            call.beside = self.below.known(far, member);
        }
        let Some(walks) = walks else {
            return Ok((held, Ok(call)));
        };
        let started = self.set_out(held.design(), &call, until.stop.clone());
        drop(held);
        let carried = self.carried_on(walks, far, started);
        let held = facts.finder.find(member, until.by)?;
        Ok((held, carried.map(|carried| call.carrying(carried))))
    }

    /// A member's answer with its ids marked: in the data of a reply, and in the words of a refusal. The text beside a
    /// reply's data is a sentence, or a document, and is left.
    fn marked(
        &self,
        answer: Answered,
        member: &str,
        passed: &BTreeSet<String>,
        design: &B::Design,
    ) -> Answered {
        let view = design.seen(StopSignal::default(), None);
        let words = |words: &str| self.below.mark_words(member, &view, passed, words);
        match answer {
            Err(mut refused) => {
                refused.message = words(&refused.message).into();
                Err(refused)
            }
            Ok(mut reply) if reply.is_error == Some(true) => {
                for block in &mut reply.content {
                    if let Some(text) = block.as_text() {
                        *block = ContentBlock::text(words(&text.text));
                    }
                }
                Ok(reply)
            }
            Ok(mut reply) => {
                if let Some(data) = reply.structured_content.as_mut() {
                    self.below.mark(member, &view, passed, data);
                }
                Ok(reply)
            }
        }
    }
}

/// Why a member was not found, as the caller is told: reflow2's words for a member, which could not be "reached"
/// where a design named by an argument could not be "read".
fn not_found(member: &str, why: &NotFound) -> ErrorData {
    match why {
        NotFound::NotHere(words) | NotFound::NotRead { why: words, .. } => {
            ErrorData::invalid_params(words.clone(), None)
        }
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

/// A reading of other designs with a clock of its own, which starts now.
fn within<D>(facts: &CallFacts<D>, time: std::time::Duration) -> Until {
    let ends = std::time::Instant::now() + time;
    Until {
        by: Some(ends),
        stop: facts.stop.with_time(ends).signal(),
    }
}

/// `host` told that the call has run on a member; its failure is the answer, as it is for the design a call came to.
fn followed<D>(held: &dyn Held<D>, answer: Answered) -> Answered {
    held.follow_the_record()
        .map_err(|why| ErrorData::internal_error(why, None))?;
    answer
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

/// The size the reply of every design together is held to: the one the call named, or the one every reply is held to. A
/// tool that takes no size on one design has one here, for a hub's designs together have no end; and one that
/// answers a document whole unless a size is named does so here too.
fn size_of_every_design<D: Opened>(tool: &Tool<D>, call: &Checked) -> Option<usize> {
    let named = call.general.budget_chars.map(whole);
    match tool.entry.name.as_str() {
        WHOLE_UNLESS_A_SIZE_IS_NAMED => named,
        _ if crate::stages::declares(tool, "budget_chars") => {
            Some(named.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS))
        }
        _ => Some(EVERY_DESIGN_REPLY_CHARS),
    }
}

fn whole(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// How many characters of a reply's data its size is held to; `None` for a refusal, and for a reply that holds none.
fn size_of<D: Opened>(tool: &Tool<D>, answer: &Answered) -> Option<usize> {
    let reply = answer.as_ref().ok()?;
    if reply.is_error == Some(true) {
        return None;
    }
    let data = reply.structured_content.as_ref()?;
    Some(match tool.handler {
        Handler::ReadsCarried(_) => tools::on_checks::propagate::size_held(data),
        _ => chars_of(data),
    })
}

/// Stage 10 on a hub (choice P5): the call run by `run` on its one design, `note` put on its reply, and the whole,
/// what the hub adds counted, held to the size the call named, or the one every reply is held to. Over it, the design
/// is asked again at what it answered less what was over, at most four times, and the note says so. `run` answers the
/// reply with its ids marked, and how long the design's own was before that.
///
/// It is lowered from what the design answered and not from what it was asked: a design lists whole rows, so its reply
/// sits anywhere up to a row below what it was asked, and lowering the ask would spend that room first and change
/// nothing (reflow2's `within_budget`). A write is never run twice, and a tool that takes no size is not held to one.
fn within_its_size<D: Opened>(
    tool: &Tool<D>,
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
        let Some(over) = size_of(tool, &answer)
            .filter(|now| *now > size)
            .map(|n| n - size)
        else {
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
