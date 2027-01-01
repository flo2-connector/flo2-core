//! A call: the stages in order (interface 7, section 4; detailed design 12, "A call: the stages"), each its own
//! function, each handing the next what it found.
//!
//! A stage does one thing and can be left out without changing another (interface 7, rule 9): of the stages marked
//! "step 4", the three built so far (3, 8 and 9) can be left out with `Program::leaving_out`, for the check of that
//! rule, and so can stage 12, flo2-core's own, which says on every write's reply which open increment is current and
//! whether the write touched it (detailed design 12, "Stage 12: the increment a write was for").
//! A stage walks a call's arguments only through `Arguments::walk`, which counts the pass (rule 11), and each call
//! can be run with a `Trace` of what it did: the stages run, the passes, the credits asked, the commits and what the
//! store read while the handler ran (interface 7, section 9; interface 13, section 8).
//!
//! Build 1 of 8 runs stages 1 to 8 on one design. Since build 8, step 1, the call's facts carry the finder, and
//! stage 6 hands it to the tools of `hub`; since its step 3, stage 1 asks `hub` where a call on a hub is aimed, and
//! stages 4 to 12 run on each design it names (`aim.rs`). Stage 4 refuses a write on a design served for reading only, and names nobody
//! as the writer, as reflow2 does on a person's own machine when nobody is named. Since build 6, step 4,
//! stage 4 also reads the end-of-batch hints held back from this caller, and stage 9 attaches the hints a
//! reply offers, as reflow2 does, and records what was offered (`offered.rs`). Stage 10 has nothing of its
//! own to hold: a handler holds its own reply to its size (detailed design 12, row 10), and stage 9 gives
//! the hints only the room the reply leaves, so they never push it over.

use std::time::Duration;

use graph::{Change, StopSignal};
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, InitializeResult, ListToolsResult};
use serde_json::{Map, Value};
use tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS;
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::as_read::AsRead;
use tools::held_elsewhere::Made;
use tools::increment::{Said, Wrote};
use tools::list::{Access, Entry};
use tools::served::{Files, Given, Handler, Opened, Session, Tool};

use crate::below::Below;
use crate::listing::Listing;
use crate::offered::{Caller, Table};
use crate::receipt::{Echo, echo_of, receipt};
use crate::reply::{from_answer, refused_before_running, unknown_tool, where_to_look};
use crate::session::{CallFacts, Connection, Counts, Established};

use crate::aim::To;
pub(crate) use passes::Arguments;

/// The program's version, as the shell and a connection name it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How long a write waits for the design before it answers "busy" (choice P1).
pub(crate) const WRITE_WAIT: Duration = Duration::from_secs(10);

/// reflow2's refusal of a write on a design served for reading only, a protocol error of the kind
/// "bad request" (interface 10, section 3), with the program's name in place of reflow2's.
pub(crate) const READ_ONLY: &str = "this flo2-core server is READ-ONLY and refuses every write. The design can be \
     read, searched and reported on; nothing can be created, changed or deleted. \
     That is deliberate: a read-only surface bounds the exposure to confidentiality, \
     which is what lets it be reached before any authentication exists. To write, \
     use a session against a server started without --read-only.";

/// A stage that can be left out (interface 7, rule 9): one marked "step 4" in interface 7 that is built, or stage
/// 12, flo2-core's own. Stage 10 has nothing of its own to hold (the module's note).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepFour {
    /// Stage 3: a write's text cleaned of hidden characters, and the note of what was cleaned.
    Clean,
    /// Stage 8: a write's reply cut to a receipt.
    Receipt,
    /// Stage 9: the hints a reply offers attached, and what was offered kept in the table of hints held back; with
    /// it the hints stage 4 reads from that table.
    Hints,
    /// Stage 12: a write's reply says which open increment is current and whether the write touched it. It is not
    /// one of reflow2's stages; it is left out the same way, for the same check.
    Increment,
}

/// What one call did, counted as it ran: for the checks of interfaces 7 and 13 (interface 7, section 9; interface
/// 13, section 8). No reply depends on it, and the program keeps none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trace {
    /// The stages that ran, by their numbers in interface 7, section 4, in order.
    pub stages: Vec<u8>,
    /// How many times each stage walked the call's arguments: stage 1 at index 0 (interface 7, rule 11). Handing
    /// the arguments to the handler, which decodes them, is stage 6's pass.
    pub argument_passes: [u32; 10],
    /// How many times the writer's credit was asked (interface 13, section 8).
    pub credits_asked: u32,
    /// How many times a batch was committed by the call path.
    pub commits: u32,
    /// How many times a batch was discarded by the call path.
    pub discards: u32,
    /// What the store read while the handler ran: the values it copied out and the keys it passed over. What a call
    /// reads outside its handler is what it read in all, less this (interface 7, section 9).
    pub handler_reads: u64,
    /// What the store read while stage 12 worked out what the reply says about the increment, counted the same way
    /// (detailed design 12, "Stage 12: the increment a write was for").
    pub increment_reads: u64,
    /// What stage 12's reading of what the write left unanswered took of its allowance of stored items
    /// (`tools::left_unanswered::ALLOWANCE`): what it counted for each ask, as the store counts what it reads, and
    /// the two kept back for a view's first looks when it read at all. It is the reading's own count, so it does not
    /// take in what the text index's follower reads on its own thread at the same moment. What a call reads outside
    /// its handler is held less this (detailed design 12, "Stage 12: what a write left unanswered").
    pub left_unanswered_reads: u64,
    /// How many records the call's commit made, changed or deleted, counted from its list of changes, not from its
    /// arguments; none for a call that wrote nothing, and none for an import, whose changes are not listed. What a
    /// call may read outside its handler is held to a bound that grows with this, and not with the design.
    pub records_written: u64,
}

impl Trace {
    fn ran(&mut self, stage: u8) {
        self.stages.push(stage);
    }
}

/// A call's arguments as the stages hand them on. A stage walks them only through `walk`, which counts the pass
/// for that stage; taking one argument out by its name, or looking at one, is not a walk (interface 7, rule 11).
mod passes {
    use serde_json::{Map, Value};

    use super::Trace;

    #[derive(Debug, Clone)]
    pub(crate) struct Arguments {
        map: Map<String, Value>,
    }

    impl Arguments {
        pub(crate) fn new(map: Map<String, Value>) -> Self {
            Self { map }
        }

        /// One pass over the arguments by `stage`, counted.
        pub(crate) fn walk<T>(
            &mut self,
            stage: u8,
            trace: &mut Trace,
            pass: impl FnOnce(&mut Map<String, Value>) -> T,
        ) -> T {
            trace.argument_passes[usize::from(stage - 1)] += 1;
            pass(&mut self.map)
        }

        /// Take one argument out, by its name.
        pub(crate) fn take(&mut self, name: &str) -> Option<Value> {
            self.map.remove(name)
        }

        /// Look at one argument, by its name.
        pub(crate) fn get(&self, name: &str) -> Option<&Value> {
            self.map.get(name)
        }

        /// Hand the arguments to the handler, which decodes them: stage 6's pass.
        pub(crate) fn hand_over(self, trace: &mut Trace) -> Map<String, Value> {
            trace.argument_passes[5] += 1;
            self.map
        }
    }
}

/// The call path, made once at start: the tool list in the protocol's types, the program's version, the stages
/// marked "step 4" that are left out (none, as the program runs), and the table of hints held back, one for the
/// program (detailed design 12, choice P2).
#[derive(Debug)]
pub struct Program<B: Below = crate::AsItRuns> {
    /// What the steps ask of the modules below, and who answers it.
    pub(crate) below: B,
    listing: Listing,
    version: &'static str,
    left_out: Vec<StepFour>,
    offered: Table,
    /// What a call to every design of a hub is allowed, in place of `hub`'s own time: for a check alone.
    pub(crate) hub_time: Option<Duration>,
}

impl<B: Below> Program<B> {
    /// Make the call path over `below`, for the tools it serves, with these stages left out. The program runs
    /// `Program::new`, over the real modules.
    pub fn over(below: B, version: &'static str, left_out: &[StepFour]) -> Result<Self, String> {
        Ok(Self {
            listing: Listing::new(below.served().iter().map(|t| t.entry))?,
            below,
            version,
            left_out: left_out.to_vec(),
            offered: Table::default(),
            hub_time: None,
        })
    }

    /// The call path with this much time for a call to every design of a hub, in place of `hub`'s own: for the check
    /// of what such a call answers once its time is over (interface 8, rule 5). The program runs `new`.
    pub fn allowing_every_design(self, time: Duration) -> Self {
        Self {
            hub_time: Some(time),
            ..self
        }
    }

    pub(crate) fn keeps(&self, stage: StepFour) -> bool {
        !self.left_out.contains(&stage)
    }

    /// The answer to a new connection, with the fixed part of the opening text `tools` hands over, and in front of
    /// it the lines that depend on how the program runs: a design held only in memory, and, hosted, who names the
    /// caller (`connection.way`).
    pub fn opening(&self, connection: &Connection, held_in_memory: bool) -> InitializeResult {
        crate::opening::answer(
            self.version,
            Some(self.below.fixed_text()),
            held_in_memory,
            &connection.way,
        )
    }

    /// The tool list.
    pub fn list_tools(&self) -> ListToolsResult {
        self.listing.result()
    }

    /// The tool list in a hub's form, with `member` on every tool (detailed design 11, choice L2): what a client is
    /// given on a hub's address, when the host sent the hub's members with the asking.
    pub fn list_tools_on_a_hub(&self) -> ListToolsResult {
        self.listing.result_on_a_hub()
    }

    /// Whether the tool of this name writes, when it is served.
    pub fn writes(&self, name: &str) -> Option<bool> {
        self.find(name).map(|t| t.access() == Access::Writes)
    }

    /// The served tool of this name.
    pub(crate) fn find(&self, name: &str) -> Option<&'static Tool<B::Design>> {
        self.below.served().iter().find(|t| t.entry.name == name)
    }

    /// That no tool has this name, and what the name was near, in reflow2's words (interface 10, section 8). `host` says
    /// the same of a name asked for from the shell.
    pub fn not_served(&self, name: &str) -> String {
        self.below.not_served(name)
    }

    /// What a refusal of an unknown tool says to do next: `find_tools` where that is served, else the served tools.
    pub fn where_to_look(&self) -> String {
        where_to_look(self.below.served().iter().map(|t| t.entry.name.as_str()))
    }

    /// Run one call on one open design, stage by stage.
    pub fn run_call(
        &self,
        design: &B::Design,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts<B::Design>,
        counts: &Counts,
    ) -> Result<CallToolResult, ErrorData> {
        let mut trace = Trace::default();
        match self.prepare_traced(name, args, connection, facts, counts, &mut trace) {
            Stage::Ready(ready) => self.run_traced(design, ready, facts, &mut trace),
            Stage::Answered(answer) => answer,
        }
    }

    /// Stages 1 to 4, which need no design: find the tool, check and clean its arguments, and refuse a write the
    /// connection does not allow. `host` runs these before it makes a design at the first write, so a write that
    /// is refused makes nothing (detailed design 13, choice R2). Stage 1 asks the call's finder, among its facts,
    /// whether the design is a hub.
    pub fn prepare(
        &self,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts<B::Design>,
        counts: &Counts,
    ) -> Stage<Ready<B::Design>> {
        self.prepare_traced(name, args, connection, facts, counts, &mut Trace::default())
    }

    /// `prepare`, with what it did added to `trace`.
    pub fn prepare_traced(
        &self,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts<B::Design>,
        counts: &Counts,
        trace: &mut Trace,
    ) -> Stage<Ready<B::Design>> {
        let args = Arguments::new(args.unwrap_or_default());
        let (tool, to, args) = match self.stage_one(name, args, connection, facts, counts, trace) {
            Ok(found) => found,
            Err(answer) => return Stage::Answered(answer),
        };
        let call = self
            .stages_two_to_four(tool, args, connection, facts.seat.as_deref(), counts, trace)
            .map_err(Box::new);
        // A call refused here names no design, and the table of hints counts it with the caller's next call that
        // does, as reflow2 counts every call of a session (stage 9).
        if call.is_err() {
            counts.count_refused(facts.seat.as_deref());
        }
        match call {
            // A call aimed at a member, or at a pinned design, is that design's to refuse: it is found first, and it
            // marks its ids.
            Err(answer) if !matches!(to, To::Member { .. } | To::Pinned { .. }) => {
                Stage::Answered(*answer)
            }
            call => Stage::Ready(Box::new(Ready { tool, to, call })),
        }
    }

    /// Stage 1: the tool, and where the call runs, with what aims it taken out of its arguments. A call refused
    /// because of where it is aimed ran nowhere, and is not counted, as in reflow2.
    fn stage_one(
        &self,
        name: &str,
        mut args: Arguments,
        connection: &Connection,
        facts: &CallFacts<B::Design>,
        counts: &Counts,
        trace: &mut Trace,
    ) -> Result<(&'static Tool<B::Design>, To, Arguments), Answered> {
        trace.ran(1);
        let sent = self.take_member(name, &mut args, connection, facts)?;
        // An unknown tool is counted as a read, as reflow2 counts it.
        let Some(tool) = self.find(name) else {
            counts.count(facts.seat.as_deref(), false);
            counts.count_refused(facts.seat.as_deref());
            return Err(Err(unknown_tool(
                &self.not_served(name),
                &self.where_to_look(),
            )));
        };
        let to = crate::aim::where_to(sent, tool, &mut args, facts, trace)?;
        Ok((tool, to, args))
    }

    /// Stages 2 to 4, as far as they need no design, for [`Program::prepare_traced`].
    fn stages_two_to_four(
        &self,
        tool: &'static Tool<B::Design>,
        mut args: Arguments,
        connection: &Connection,
        seat: Option<&str>,
        counts: &Counts,
        trace: &mut Trace,
    ) -> Result<Checked, Answered> {
        // When the call arrived: the day and the instant, read once here, so no handler reads the clock (interface
        // 7, rule 7).
        let today = graph::dates::today_utc();
        let arrived = std::time::Instant::now();
        // The caller's calls before this one, for `loop_status`' session block: reflow2 counts a call once it is
        // answered.
        let (reads, writes) = counts.read(seat);
        counts.count(seat, tool.access() == Access::Writes);
        // And the program serving it.
        let session = Session {
            arrived,
            reads,
            writes,
            read_only: connection.allows.read_only,
            seat: None,
            working_on: None,
            made_under: None,
            held_back: Default::default(),
            program_version: connection.program_version,
            program_stale: connection.program_stale,
            working_folder: connection.working_folder.clone(),
            design_folder: connection.design_folder.clone(),
            export_note: connection.export_note.clone(),
            serves_many: connection.serves_many,
            machine: connection.machine.clone(),
            own_seat: None,
            seat_held: |_| None,
        };
        let transport = if connection.through_shell {
            Transport::CallDoor
        } else {
            Transport::Session
        };
        let general = check_the_arguments(tool, &mut args, transport, trace)?;
        let sanitized = if self.keeps(StepFour::Clean) {
            clean_the_text(tool, &mut args, trace)?
        } else {
            None
        };
        let files = may_it_write(tool, connection, trace)?;
        Ok(Checked {
            entry: tool.entry,
            imports: matches!(tool.handler, Handler::Imports(_)),
            args,
            general,
            sanitized,
            files,
            today,
            transport,
            session,
            refused_before: counts.refused(seat),
            stands_alone: stands_alone(connection),
            carried: None,
            places: None,
            beside: None,
        })
    }

    /// Stages 4 to 12, on the open design the call came to, or on the designs of the hub it is.
    pub fn run(
        &self,
        design: &B::Design,
        ready: Box<Ready<B::Design>>,
        facts: &CallFacts<B::Design>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run_traced(design, ready, facts, &mut Trace::default())
    }

    /// `run`, with what it did added to `trace`.
    pub fn run_traced(
        &self,
        design: &B::Design,
        ready: Box<Ready<B::Design>>,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
    ) -> Result<CallToolResult, ErrorData> {
        self.run_where_aimed(design, *ready, facts, trace)
    }

    /// Stages 4 to 12 on one open design. Whatever the call answers, stage 9 then records it in the table of hints
    /// held back, with the hints its reply offered: every call of a caller on a design counts, as reflow2 counts
    /// every line of a session.
    pub(crate) fn run_on(
        &self,
        design: &B::Design,
        tool: &Tool<B::Design>,
        ready: Checked,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
    ) -> Answered {
        let mut made = Made::default();
        self.run_on_telling(design, tool, ready, facts, trace, &mut made)
    }

    /// `run_on`, telling in `made` what a write made that the hub's other designs may hold already: those are asked where
    /// the call is aimed, once this design is let go.
    pub(crate) fn run_on_telling(
        &self,
        design: &B::Design,
        tool: &Tool<B::Design>,
        ready: Checked,
        facts: &CallFacts<B::Design>,
        trace: &mut Trace,
        made: &mut Made,
    ) -> Answered {
        if !self.keeps(StepFour::Hints) {
            let ran = self.run_stages(design, tool, ready, facts, None, trace, made);
            return ran.0;
        }
        let key = Caller::of(design.identity().id, facts, ready.refused_before);
        let name = tool.entry.name.as_str();
        // The skill `get_skill` asks for, which reading acts on a hint that names it: looked at, not walked.
        let skill = (name == "get_skill")
            .then(|| ready.args.get("name").and_then(Value::as_str))
            .flatten()
            .map(str::to_string);
        let (answer, offered) =
            self.run_stages(design, tool, ready, facts, Some(&key), trace, made);
        self.offered.record(
            key,
            name,
            skill.as_deref(),
            &offered,
            std::time::Instant::now(),
        );
        answer
    }

    /// Stages 4 to 12 on the open design: the answer, and the names of the hints it offered. `key` is the caller,
    /// when stage 9 is kept.
    #[allow(clippy::too_many_arguments)]
    fn run_stages(
        &self,
        design: &B::Design,
        tool: &Tool<B::Design>,
        ready: Checked,
        facts: &CallFacts<B::Design>,
        key: Option<&Caller>,
        trace: &mut Trace,
        made: &mut Made,
    ) -> (Result<CallToolResult, ErrorData>, Vec<String>) {
        let Checked {
            entry: _,
            imports: _,
            args,
            general,
            sanitized,
            files,
            today,
            transport,
            mut session,
            refused_before: _,
            stands_alone,
            carried,
            places,
            beside,
        } = ready;
        let on = On {
            design,
            facts,
            beside: beside.as_ref(),
        };
        session.seat = facts.seat.clone();
        // This session's own seat, made once for the connection, as reflow2 makes one for each session; none where
        // each call stands alone.
        session.own_seat = (!stands_alone).then(|| own_seat(&session, &facts.increments));
        if let Some(seat) = &session.own_seat {
            crate::session::hold_seat(facts.increments.connection(), seat);
        }
        session.seat_held = crate::session::seat_held;
        // What the caller said it is working on, as it stands when the call arrives: read, and not changed.
        let identity = design.identity();
        session.working_on = facts.increments.said_for(&facts.caller(), &identity.id);
        session.made_under = design.made_under();
        let writes = tool.access() == Access::Writes;
        // The end-of-batch hints held back from this caller, which a write words its hint by (stage 4; reflow2
        // reads them for a write alone).
        if writes && let Some(key) = key {
            session.held_back = self.offered.held_back(key, std::time::Instant::now());
        }
        if writes && let Err(answer) = self.check_the_writer(design, facts) {
            return (answer, Vec::new());
        }
        if writes && let Err(answer) = self.check_the_far_ends(design, &args, facts) {
            return (answer, Vec::new());
        }
        let given = Given {
            args: args.hand_over(trace),
            design: &identity,
            views: design.kept(),
            search: design.index(),
            budget_chars: general.budget_chars,
            files,
            today,
            transport,
            session,
        };
        let asked = Asked {
            check_only: general.check_only,
            as_read: &general.as_read,
            going_on: match &general.working_on {
                said @ Said::Id(_) if self.keeps(StepFour::Increment) => Some(said),
                _ => None,
            },
        };
        let of_others = OfOthers {
            carried: carried.as_deref(),
            places: places.as_deref(),
        };
        let ran = self.run_the_handler(on, tool, &given, of_others, asked, trace);
        let Ran {
            answer,
            wrote,
            written,
            found,
        } = match ran {
            Ok(answered) => answered,
            Err(answer) => return (answer, Vec::new()),
        };
        trace.records_written += records_in(&wrote);
        *made = Made::by(&wrote);
        // The hints the reply offers, read off it as the handler built it, before any stage changes it (stage 9).
        let offers = match (&answer, key) {
            (Answer::Reply(Reply::Data(reply)), Some(_)) => {
                tools::hints::offers(reply, &tool.entry.name)
            }
            _ => Vec::new(),
        };
        let answer = if writes && self.keeps(StepFour::Receipt) {
            trace.ran(8);
            as_a_receipt(answer, general.echo)
        } else {
            answer
        };
        let answer = match (answer, written) {
            (Answer::Reply(Reply::Data(mut reply)), Some(written)) => {
                reply.insert(tools::as_read::FIELD.into(), written);
                Answer::Reply(Reply::Data(reply))
            }
            (answer, _) => answer,
        };
        let answer = if writes && self.keeps(StepFour::Increment) {
            let said = &general.working_on;
            self.the_increment(on, tool, answer, (found.as_ref(), &wrote), said, trace)
        } else {
            answer
        };
        let answer = with_the_cleaned_note(answer, sanitized);
        let budget = general
            .budget_chars
            .map_or(DEFAULT_REPLY_BUDGET_CHARS, |n| {
                usize::try_from(n).unwrap_or(usize::MAX)
            });
        offer_the_hints(answer, &offers, budget, key.is_some(), trace)
    }
}

/// Stage 9: the hints a reply offers, attached last, on the reply the client will get: the block of at most three,
/// in what is left of the reply's size (`budget`), and the names of every hint offered in the notes beside the
/// content, under reflow2's name for them. A refusal, a prose document and a list reply carry no block; nothing is
/// added to a reply that offers no hint. Answers the reply and the names offered, which the table records.
fn offer_the_hints(
    answer: Answer,
    offers: &[tools::hints::Offer],
    budget: usize,
    kept: bool,
    trace: &mut Trace,
) -> (Result<CallToolResult, ErrorData>, Vec<String>) {
    if !kept {
        return (from_answer(answer), Vec::new());
    }
    trace.ran(9);
    let answer = match answer {
        Answer::Reply(Reply::Data(mut reply)) => {
            tools::hints::put_block(&mut reply, offers, budget);
            Answer::Reply(Reply::Data(reply))
        }
        other => other,
    };
    let ids = tools::hints::ids(offers);
    let mut result = from_answer(answer);
    if let Ok(result) = result.as_mut()
        && !ids.is_empty()
    {
        let mut meta = result.meta.take().unwrap_or_default();
        meta.0.insert(
            tools::hints::NOTES_KEY.to_string(),
            Value::Array(ids.iter().cloned().map(Value::String).collect()),
        );
        result.meta = Some(meta);
    }
    (result, ids)
}

/// The general arguments stage 2 takes: `echo`, `budget_chars`, `working_on` and `as_read` taken out, `check_only` looked at
/// and left for the handler, which words its reply by it.
#[derive(Debug, Clone)]
pub(crate) struct General {
    echo: Echo,
    pub(crate) budget_chars: Option<u64>,
    check_only: bool,
    /// What a write sent for `working_on`, flo2-core's own argument on every write: read by stage 12, and seen by
    /// neither stage 3 nor the handler.
    working_on: Said,
    /// What a write sent for `as_read`, the marks of the records it read: asked of its batch before the handler runs. An
    /// import's is left among its arguments, since it asks in a batch of its own.
    as_read: AsRead,
}

/// What a stage answers when the call goes no further.
pub(crate) type Answered = Result<CallToolResult, ErrorData>;

/// Stage 2: check the arguments against the form the tool served, then take out the general arguments that are
/// `callpath`'s own.
fn check_the_arguments<D: Opened>(
    tool: &Tool<D>,
    args: &mut Arguments,
    transport: Transport,
    trace: &mut Trace,
) -> Result<General, Answered> {
    trace.ran(2);
    let name = tool.entry.name.as_str();
    let violations = args.walk(2, trace, |args| check(&tool.entry.input_schema, args));
    if !violations.is_empty() {
        return Err(Ok(refused_before_running(refusal(
            name,
            &violations,
            transport,
        ))));
    }
    let writes = tool.access() == Access::Writes;
    let echo = if writes {
        match echo_of(args.take(crate::receipt::ECHO)) {
            Ok(echo) => echo,
            Err(words) => return Err(Ok(refused_before_running(words))),
        }
    } else {
        Echo::Node
    };
    let budget_chars = if declares(tool, "budget_chars") {
        args.take("budget_chars").and_then(|v| v.as_u64())
    } else {
        None
    };
    let check_only = declares(tool, "check_only")
        && args.get("check_only").and_then(Value::as_bool) == Some(true);
    let working_on = if writes {
        Said::of(args.take(tools::increment::ARGUMENT).as_ref())
    } else {
        Said::Nothing
    };
    let as_read = if writes && !matches!(tool.handler, Handler::Imports(_)) {
        AsRead::of(args.take(tools::as_read::ARGUMENT).as_ref())
    } else {
        AsRead::default()
    };
    Ok(General {
        echo,
        budget_chars,
        check_only,
        working_on,
        as_read,
    })
}

/// Stage 3: clean a write's text; an id holding a hidden character is refused. The document of `import_graph` is cleaned
/// as it is read, by `exchange`, inside or outside the call's arguments alike: its reply says what was taken out.
fn clean_the_text<D: Opened>(
    tool: &Tool<D>,
    args: &mut Arguments,
    trace: &mut Trace,
) -> Result<Option<Value>, Answered> {
    trace.ran(3);
    let name = tool.entry.name.as_str();
    if tool.access() != Access::Writes || crate::clean::NOT_CLEANED.contains(&name) {
        return Ok(None);
    }
    args.walk(3, trace, crate::clean::clean_arguments)
        .map_err(|words| Ok(refused_before_running(format!("{name} refused: {words}"))))
}

/// Stage 4, its part that needs no design: may this call write? And may a tool open a file a path names?
fn may_it_write<D: Opened>(
    tool: &Tool<D>,
    connection: &Connection,
    trace: &mut Trace,
) -> Result<Files, Answered> {
    trace.ran(4);
    if tool.access() == Access::Writes && connection.allows.read_only {
        return Err(Err(ErrorData::invalid_request(READ_ONLY, None)));
    }
    Ok(if !connection.allows.open_files {
        Files::NotServed
    } else if connection.allows.read_only {
        Files::ReadOnly
    } else {
        Files::Served
    })
}

/// The open design a call runs on, what was read of other designs for it before it ran, when its reasoning rests on any,
/// and the call's facts.
struct On<'a, D> {
    design: &'a D,
    facts: &'a CallFacts<D>,
    beside: Option<&'a graph::Beside>,
}

impl<D> Clone for On<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for On<'_, D> {}

impl<D: Opened> On<'_, D> {
    /// The design as it stands, with what was read of others beside it.
    fn view(&self) -> D::View {
        self.design
            .seen(StopSignal::default(), self.beside.cloned())
    }
}

impl<B: Below> Program<B> {
    /// Stage 4, its part on the design: a write's writer and acting agent must be contributors the design holds, checked
    /// by `kinds` on a read view before any batch is opened, and refused in reflow2's words in a reply marked as an
    /// error (detailed design 12, "Checking and crediting the writer"). Behind the trusted gateway, a caller it names and
    /// the design does not know is refused in the same words, as reflow2 refuses it there: its own words for that case
    /// (`unknown_caller_refusal`) are its check of signed tokens', which is not carried (interface 12).
    fn check_the_writer(
        &self,
        design: &B::Design,
        facts: &CallFacts<B::Design>,
    ) -> Result<(), Answered> {
        let view = design.seen(StopSignal::default(), None);
        match self.below.check_writer(&view, &writer_facts(facts)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(words)) => Err(Ok(refused_before_running(words))),
            Err(e) => Err(Err(ErrorData::internal_error(e.to_string(), None))),
        }
    }

    /// Stage 4, on a person's own machine: a write's link into a design this one pins must name a record that design's
    /// export holds, or nothing is written (reflow2's `far_nodes_not_in_their_export`; interface 8, section 5). Looked at
    /// before the batch is opened, so no other writer waits for a file. Hosted, no path is opened, and nothing is looked at.
    fn check_the_far_ends(
        &self,
        design: &B::Design,
        args: &Arguments,
        facts: &CallFacts<B::Design>,
    ) -> Result<(), Answered> {
        let Some(exports) = facts.finder.exports() else {
            return Ok(());
        };
        match self
            .below
            .links_to_nothing(design, exports, &|name| args.get(name))
        {
            Ok(None) => Ok(()),
            Ok(Some(words)) => Err(Err(ErrorData::invalid_params(words, None))),
            Err(e) => Err(Err(ErrorData::internal_error(e.to_string(), None))),
        }
    }

    /// Stages 5 to 7: a view or a batch, the handler, then the credit and the commit, or the discard. A check-only call
    /// is always discarded (interface 7, rule 5). With the answer comes what a write changed, for stage 12: the list of
    /// changes of its commit, nothing for a discard or a read, and "not read" for an import, whose commit is
    /// `exchange`'s own.
    fn run_the_handler(
        &self,
        on: On<'_, B::Design>,
        tool: &Tool<B::Design>,
        given: &Given<'_, B::Design>,
        of_others: OfOthers<'_>,
        asked: Asked<'_>,
        trace: &mut Trace,
    ) -> Result<Ran<<B::Design as Opened>::View>, Answered> {
        let name = tool.entry.name.as_str();
        match tool.handler {
            Handler::Reads(handler) => Ok(a_read(on, trace, |view| handler(given, view))),
            Handler::Writes(handler) => {
                self.a_write(on, name, asked, trace, |batch| handler(given, batch))
            }
            // A change's walk is handed what it was carried into, found before it ran (build 8, step 4).
            Handler::ReadsCarried(handler) => Ok(a_read(on, trace, |view| {
                handler(given, view, of_others.carried)
            })),
            // The loop's reading is handed what the other designs say of one another, read before it ran.
            Handler::ReadsPlaced(handler) => Ok(a_read(on, trace, |view| {
                handler(given, view, of_others.places)
            })),
            // A page's picture is read when the handler asks for it, and under the clock of a whole call from then.
            Handler::ReadsPictured(handler) => Ok(a_read(on, trace, |view| {
                handler(given, view, &|standing| {
                    let ends = std::time::Instant::now() + hub::finder::CALL_TIME;
                    let until = hub::far::Until {
                        by: Some(ends),
                        stop: on.facts.stop.with_time(ends).signal(),
                    };
                    let here = on.design.identity().id;
                    self.below
                        .picture(&*on.facts.finder, &here, standing, &until)
                })
            })),
            // The tools of `hub` are handed the call's finder beside the view or the batch, and no other tool is
            // (interface 7, section 3; build 8, step 1).
            Handler::ReadsAcross(handler) => Ok(a_read(on, trace, |view| {
                handler(given, view, &on.facts.others())
            })),
            Handler::WritesAcross(handler) => self.a_write(on, name, asked, trace, |batch| {
                handler(given, batch, &on.facts.others())
            }),
            // An import opens its own batch, in `exchange`, and commits or lets it go there. It credits nobody
            // (detailed design 8, choice X1). The call's stop signal goes with it, and `exchange` puts it around that
            // batch and the view it writes over: stopped before its commit, an import or a check writes nothing and
            // ends as "stopped" (interface 9, rule 7).
            //
            // An import that says the session goes on to another increment is asked before it runs, for the same reason.
            Handler::Imports(handler) => {
                if let Some(answer) = self.goes_on(on, &on.view(), None, asked.going_on, trace) {
                    return Ok(Ran::of_nothing_written(answer));
                }
                trace.ran(6);
                match measured(on.design, trace, || {
                    handler(
                        given,
                        on.design.whole(),
                        writer_facts(on.facts),
                        on.facts.stop.signal(),
                    )
                }) {
                    Ok(answer) => Ok(Ran {
                        answer,
                        wrote: Wrote::NotRead,
                        written: None,
                        found: None,
                    }),
                    Err(graph::GraphError::Stopped) => Err(stopped_before_it_wrote(name)),
                    Err(e @ graph::GraphError::Busy { .. }) => Err(busy(name, &e)),
                    Err(e) => Err(Err(ErrorData::internal_error(e.to_string(), None))),
                }
            }
        }
    }

    /// Stages 5 to 7 of a tool that writes: a batch, the handler run on it, then the credit and the commit, or the
    /// discard.
    fn a_write(
        &self,
        on: On<'_, B::Design>,
        name: &str,
        asked: Asked<'_>,
        trace: &mut Trace,
        handler: impl FnOnce(&mut <B::Design as Opened>::Batch) -> Answer,
    ) -> Result<Ran<<B::Design as Opened>::View>, Answered> {
        let check_only = asked.check_only;
        trace.ran(5);
        // The call's stop signal goes around its batch, and the view the batch writes over (interface 9, rule 7).
        let (stop, beside) = (on.facts.stop.signal(), on.beside.cloned());
        let opened = on
            .design
            .write(WRITE_WAIT, writer_facts(on.facts), stop, beside);
        let mut batch = match opened {
            Ok(batch) => batch,
            Err(e @ graph::GraphError::Busy { .. }) => return Err(busy(name, &e)),
            Err(e) => return Err(Err(ErrorData::internal_error(e.to_string(), None))),
        };
        // The design as this write finds it, read by stage 12 when the write moved work sooner. Nobody else writes while the
        // batch is open, so this is what the write begins from.
        let found = on.view();
        // What the call says it read, asked in the batch, so that nobody writes between this and the write.
        if !asked.as_read.is_empty() {
            let refused = match self.below.read_since(&batch, asked.as_read) {
                Ok(None) => None,
                Ok(Some(words)) => Some(Ok(Ran::of_nothing_written(Answer::Refusal(words)))),
                Err(e) => Some(Err(Err(ErrorData::internal_error(e.to_string(), None)))),
            };
            if let Some(refused) = refused {
                trace.discards += 1;
                B::Design::discard(batch);
                return refused;
            }
        }
        trace.ran(6);
        let answer = measured(on.design, trace, || {
            let answer = handler(&mut batch);
            // The numbers the write set off and what it turned refuted, asked here of every tool that writes. A check only
            // writes nothing.
            if check_only || !answer.commits() {
                answer
            } else {
                let answer = self.below.worked_out_again(&batch, answer);
                self.below.now_refuted(&batch, answer)
            }
        });
        trace.ran(7);
        // A call stopped before its commit writes nothing: the client has cancelled it or gone, and is not
        // there to be told what a commit made (interface 9, section 8).
        if on.facts.stop.is_raised() {
            trace.discards += 1;
            B::Design::discard(batch);
            return Err(stopped_before_it_wrote(name));
        }
        // The session goes on from an increment that is finished and not marked: refused, unless this write marks it.
        if matches!(answer, Answer::Reply(_)) {
            let kept = (answer.commits() && !check_only).then_some(&batch);
            if let Some(answer) = self.goes_on(on, &found, kept, asked.going_on, trace) {
                trace.discards += 1;
                B::Design::discard(batch);
                return Ok(Ran::of_nothing_written(answer));
            }
        }
        let mut written = None;
        let wrote = if answer.commits() && !check_only {
            match self.below.written(&batch) {
                Ok(records) => written = records,
                Err(e) => {
                    trace.discards += 1;
                    B::Design::discard(batch);
                    return Err(Err(ErrorData::internal_error(e.to_string(), None)));
                }
            }
            // The writer's credit, then the commit. A failed credit fails the batch, and nothing is written
            // (decided on 2026-12-05; interface 13).
            trace.credits_asked += 1;
            if let Err(e) = self.below.credit(&mut batch) {
                trace.discards += 1;
                B::Design::discard(batch);
                return Err(Err(ErrorData::internal_error(e.to_string(), None)));
            }
            trace.commits += 1;
            match B::Design::commit(batch) {
                Ok(changes) => Wrote::Changes(changes),
                Err(e) => return Err(Err(ErrorData::internal_error(e.to_string(), None))),
            }
        } else {
            trace.discards += 1;
            B::Design::discard(batch);
            Wrote::Nothing
        };
        Ok(Ran {
            answer,
            wrote,
            written,
            found: Some(found),
        })
    }

    /// The answer in place of a write that says the session goes on to another increment, when the one it leaves is finished
    /// and not marked: asked after the handler and before the commit, so a write that marks the one may go on to the other
    /// (interface 10, section 11, "Every write: the argument `working_on`"). `batch` is the write's own where it is to be
    /// kept. What it reads is counted with the increment's.
    fn goes_on(
        &self,
        on: On<'_, B::Design>,
        view: &<B::Design as Opened>::View,
        batch: Option<&<B::Design as Opened>::Batch>,
        said: Option<&Said>,
        trace: &mut Trace,
    ) -> Option<Answer> {
        let said = said?;
        let caller = on.facts.caller();
        let held = on
            .facts
            .increments
            .held_for(&caller, &on.design.identity().id);
        let before = on.design.reads();
        let answer = match batch {
            Some(batch) => self.below.goes_on(batch, said, &held),
            None => self.below.goes_on_as_it_is(view, said, &held),
        };
        trace.increment_reads += on.design.reads().saturating_sub(before);
        answer
    }

    /// Stage 12: what a write's reply says about the increment, and what the write left unanswered (interface 10,
    /// section 11). It runs for a write whose handler answered with a reply, after the commit and after the receipt,
    /// so the receipt never sees either field. `tools` is asked, since `callpath` may not use `checks`: handed a view
    /// taken after the commit and the one taken before the handler ran, the name of the tool that ran, what the write changed, what the call sent for
    /// `working_on` and what the session holds for this design, it answers the field `increment` and what the session
    /// holds from now on; handed a view and what the write changed, it answers the field `left_unanswered`, read
    /// within an allowance of stored items of its own, which the trace counts apart; and handed the same, the field
    /// `with_no_module`, read within the bound on what a call reads outside its handler (2026-12-18), and after it
    /// `may_belong_lower`, within the same bound (2026-12-28). No write fails
    /// here: a reading that fails is said in its field.
    fn the_increment(
        &self,
        on: On<'_, B::Design>,
        tool: &Tool<B::Design>,
        answer: Answer,
        (found, wrote): (Option<&<B::Design as Opened>::View>, &Wrote),
        said: &Said,
        trace: &mut Trace,
    ) -> Answer {
        let Answer::Reply(Reply::Data(mut reply)) = answer else {
            return answer;
        };
        trace.ran(12);
        let before = on.design.reads();
        let field =
            on.facts
                .increments
                .on_design(on.facts.caller(), &on.design.identity().id, |held| {
                    let view = on.view();
                    self.below
                        .increment(&view, found, &tool.entry.name, wrote, said, held)
                });
        trace.increment_reads += on.design.reads().saturating_sub(before);
        if let Some(field) = field {
            reply.insert(tools::increment::FIELD.into(), Value::Object(field));
        }
        // What the write left unanswered, read within an allowance of its own and counted apart, by what it took.
        let (left, took) = {
            let view = on.view();
            self.below.left_unanswered(&view, wrote)
        };
        trace.left_unanswered_reads += took;
        if let Some(left) = left {
            reply.insert(tools::left_unanswered::FIELD.into(), left);
        }
        // A function the write left with no module delivering it, read within the bound on what a call reads outside
        // its handler, and not apart.
        let with_no_module = {
            let view = on.view();
            self.below.with_no_module(&view, wrote)
        };
        if let Some(with_no_module) = with_no_module {
            reply.insert(tools::with_no_module::FIELD.into(), with_no_module);
        }
        // What the write made that may belong to one design below, within the same bound.
        let lower = {
            let view = on.view();
            self.below.may_belong_lower(&view, wrote)
        };
        if let Some(lower) = lower {
            reply.insert(tools::may_belong_lower::FIELD.into(), lower);
        }
        Answer::Reply(Reply::Data(reply))
    }
}

/// What stages 5 to 7 are asked of a write beside its handler's arguments: whether it only checks, what it says it read, and
/// the increment it says it goes on to.
#[derive(Debug, Clone, Copy)]
struct Asked<'a> {
    check_only: bool,
    as_read: &'a AsRead,
    /// The increment the call says the session goes on to, when it says one.
    going_on: Option<&'a Said>,
}

/// What stages 5 to 7 answer: the handler's answer, what the write changed, and what its reply says of the records it
/// wrote.
struct Ran<V> {
    answer: Answer,
    wrote: Wrote,
    written: Option<Value>,
    /// The design as a write found it.
    found: Option<V>,
}

impl<V> Ran<V> {
    /// An answer of a call that wrote nothing.
    fn of_nothing_written(answer: Answer) -> Self {
        Self {
            answer,
            wrote: Wrote::Nothing,
            written: None,
            found: None,
        }
    }
}

/// Stages 5 and 6 of a tool that reads: a view, and the handler run on it.
fn a_read<D: Opened>(
    on: On<'_, D>,
    trace: &mut Trace,
    handler: impl FnOnce(&D::View) -> Answer,
) -> Ran<D::View> {
    trace.ran(5);
    // The call's stop signal around its view: once raised, the next pull on any of its streams ends as
    // "stopped" (interface 9, rule 7).
    let view = on.design.seen(on.facts.stop.signal(), on.beside.cloned());
    trace.ran(6);
    Ran::of_nothing_written(measured(on.design, trace, || handler(&view)))
}

/// The refusal of a write that did not get its batch in time (choice P1).
fn busy(name: &str, e: &graph::GraphError) -> Answered {
    Ok(refused_before_running(format!(
        "`{name}` was not run: {e}. Send the call again."
    )))
}

/// The refusal of a call stopped before it wrote: the client has cancelled it or gone, or, hosted, its time is over,
/// and its batch was let go (interface 9, rule 7).
fn stopped_before_it_wrote(name: &str) -> Answered {
    Err(ErrorData::internal_error(
        format!(
            "`{name}` was stopped before it wrote: the call was cancelled, its connection closed, or its time ran \
             out. Nothing was written."
        ),
        None,
    ))
}

/// Run the handler, adding what the store read meanwhile to the trace.
fn measured<D: Opened, T>(design: &D, trace: &mut Trace, handler: impl FnOnce() -> T) -> T {
    let before = design.reads();
    let answer = handler();
    trace.handler_reads += design.reads().saturating_sub(before);
    answer
}

/// How many records a write's list of changes says its commit made, changed or deleted; none when it wrote nothing
/// or its changes are not listed.
fn records_in(wrote: &Wrote) -> u64 {
    let Wrote::Changes(list) = wrote else {
        return 0;
    };
    list.entries
        .iter()
        .filter(|change| {
            matches!(
                change,
                Change::RecordCreated { .. }
                    | Change::RecordChanged { .. }
                    | Change::RecordDeleted { .. }
            )
        })
        .count() as u64
}

/// Stage 8: a write's reply as a receipt, unless `echo` asks for the record.
fn as_a_receipt(answer: Answer, echo: Echo) -> Answer {
    match answer {
        Answer::Reply(Reply::Data(map)) => {
            let shaped = match echo {
                Echo::Receipt => receipt(Value::Object(map)),
                Echo::Node => Value::Object(map),
            };
            Answer::Reply(Reply::Data(match shaped {
                Value::Object(map) => map,
                other => Map::from_iter([("value".to_string(), other)]),
            }))
        }
        other => other,
    }
}

/// Stage 3's note, at the end of a reply: what the cleaning removed, so nothing is stripped silently.
fn with_the_cleaned_note(answer: Answer, sanitized: Option<Value>) -> Answer {
    match (answer, sanitized) {
        (Answer::Reply(Reply::Data(mut map)), Some(block)) => {
            map.insert("sanitized".into(), block);
            Answer::Reply(Reply::Data(map))
        }
        (answer, _) => answer,
    }
}

/// Where a call stands after the stages that need no design: `R` is a call that is ready for one.
#[derive(Debug)]
pub enum Stage<R = Ready> {
    /// Ready for the design. Boxed: it carries the call's arguments, files and session, several times the size of
    /// an answer.
    Ready(Box<R>),
    /// Answered already: refused, or an unknown tool.
    Answered(Result<CallToolResult, ErrorData>),
}

/// A call through stages 1 to 4, as far as they need no design: its tool, where it runs, and its arguments checked and
/// cleaned, or why it was refused before it ran, which waits only for a member it is aimed at.
#[derive(Debug)]
pub struct Ready<D: Opened = crate::OpenDesign> {
    pub(crate) tool: &'static Tool<D>,
    pub(crate) to: To,
    pub(crate) call: Result<Checked, Box<Answered>>,
}

/// A call checked, ready for a design: for one, or for each of a hub's in turn.
#[derive(Debug, Clone)]
pub(crate) struct Checked {
    entry: &'static Entry,
    /// Whether its tool is the one that imports.
    imports: bool,
    pub(crate) args: Arguments,
    pub(crate) general: General,
    sanitized: Option<Value>,
    files: Files,
    today: String,
    transport: Transport,
    session: Session,
    /// The calls of this connection refused before a design was named for them, before this one.
    refused_before: u64,
    /// Each call stands alone: the protocol version settled is one with no sessions.
    stands_alone: bool,
    /// On a call through a hub, for the one tool whose walk goes on into its other designs: the walk of this design and
    /// what it was carried into (`aim.rs`).
    pub(crate) carried: Option<std::sync::Arc<hub::walk::Carried>>,
    /// For the one tool that says how a design stands to the others: what those the call may read say of one another
    /// (`aim.rs`).
    pub(crate) places: Option<std::sync::Arc<hub::place::Places>>,
    /// What the design's reasoning rests on in other designs, read before the call runs (`aim.rs`): put beside each view
    /// and batch the call reads through, and gone with the call.
    pub(crate) beside: Option<graph::Beside>,
}

/// What was read of other designs before the call ran, for the handler that is handed it.
#[derive(Debug, Clone, Copy)]
struct OfOthers<'a> {
    carried: Option<&'a hub::walk::Carried>,
    places: Option<&'a hub::place::Places>,
}

impl Checked {
    /// The same call as it runs on a pinned design read from its export: nothing it reaches there may write.
    pub(crate) fn only_reading(mut self) -> Self {
        self.session.read_only = true;
        self.files = Files::ReadOnly;
        self
    }

    /// The same call, with what its walk was carried into.
    pub(crate) fn carrying(self, carried: Option<std::sync::Arc<hub::walk::Carried>>) -> Self {
        Self { carried, ..self }
    }

    /// The name of the tool.
    pub(crate) fn tool_name(&self) -> &'static str {
        &self.entry.name
    }

    /// Whether its arguments are what a write writes. An import's are a whole document, and its reply says of no claim how
    /// it reads.
    pub(crate) fn writes_what_it_names(&self) -> bool {
        self.entry.access() == Access::Writes && !self.imports
    }

    /// When the call arrived.
    pub(crate) fn arrived(&self) -> std::time::Instant {
        self.session.arrived
    }
}

/// Whether each call of the connection stands alone: the protocol version settled is 2026-07-28 or later, where the
/// transport keeps no session (reflow2's `identity_is_per_request`, the versions compared as text, as rmcp and
/// reflow2 compare them).
fn stands_alone(connection: &Connection) -> bool {
    connection
        .protocol_version
        .as_deref()
        .is_some_and(|v| v >= rmcp::model::ProtocolVersion::STANDARD_HEADERS.as_str())
}

/// This session's own seat: one for the connection, made from the machine's name, this process's number and the
/// connection's number, so every call over the connection carries the same one and no other connection's is the
/// same (reflow2's seat lease, minted once for each session).
fn own_seat(session: &Session, increments: &crate::session::Increments) -> String {
    kinds::claims::mint_seat(
        &session.machine,
        std::process::id(),
        &format!("connection {}", increments.connection()),
        session.serves_many,
    )
    .seat
}

impl<D: Opened> Ready<D> {
    /// Whether the call writes.
    pub fn writes(&self) -> bool {
        self.tool.access() == Access::Writes
    }
}

/// Whether the tool's entry declares this argument.
pub(crate) fn declares<D: Opened>(tool: &Tool<D>, name: &str) -> bool {
    tool.entry
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .is_some_and(|p| p.contains_key(name))
}

/// The writer's facts `graph` keeps with a batch, from the call's facts.
fn writer_facts<D>(facts: &CallFacts<D>) -> graph::WriterFacts {
    graph::WriterFacts {
        writes_for: facts.writes_for.id.clone(),
        established: match &facts.writes_for.established {
            Established::Gateway(name) => graph::Established::Gateway {
                name: name.clone(),
                owners: facts.design_owners.clone(),
            },
            Established::CallerSaid => graph::Established::CallerSaid,
            Established::Nobody(why) => graph::Established::Nobody((*why).to_string()),
            Established::NotEstablished(why) => graph::Established::NotEstablished(why.clone()),
        },
        acting_agent: facts.acting_agent.id.clone(),
    }
}
