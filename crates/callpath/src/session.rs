//! The session's shape (interface 9): the facts said once for a connection and with every call, each
//! with how it was established. `host` fills a session in; `callpath` decides what each fact allows
//! and hands on only the narrowed parts (interface 9, sections 1 and 4).

use std::sync::Arc;
use std::time::Instant;

use hub::finder::{Alone, Exports, Finder, Held, Members, NotFound};
use tools::served::Opened;

/// How the program is running (interface 9, section 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WayOfRunning {
    /// On a person's own machine, directly or through the holder; the caller's word is taken.
    OwnMachine,
    /// Hosted, served for others: only the trusted gateway names the caller, and with none named nobody can sign or
    /// settle (interface 12, section 4).
    Hosted {
        /// The trusted gateway's name, as the operator gave it (`--http-trusted-gateway`, or
        /// `REFLOW2_TRUSTED_GATEWAY`); `None` when none was named. The opening text says which (build 7 of 8, step 4).
        gateway: Option<String>,
    },
}

/// What the way of running allows (interface 9, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allows {
    /// A tool may open a file by a path.
    pub open_files: bool,
    /// A tool may reach out to another server.
    pub reach_out: bool,
    /// The design is served for reading only.
    pub read_only: bool,
}

/// The facts said once, for a connection.
#[derive(Debug, Clone)]
pub struct Connection {
    /// How the program is running.
    pub way: WayOfRunning,
    /// What that way allows.
    pub allows: Allows,
    /// The protocol version the client and the server settled, once settled.
    pub protocol_version: Option<String>,
    /// The client's name and version, as the client stated them: a statement, not a proof.
    pub client: Option<(String, String)>,
    /// The running program's version.
    pub program_version: &'static str,
    /// Whether the running program's file was replaced since it started, as `host` found it on this call: `None`
    /// when it could not look (interface 9; detailed design 7, choice C4).
    pub program_stale: Option<bool>,
    /// The call came through the shell's `--call` door, not a session: a refusal of an unknown argument
    /// then says the tool list cannot be stale (reflow2's two transports).
    pub through_shell: bool,
    /// The folder a relative path a tool is sent is read against: the working folder of the program the session was
    /// started as, when the holder serves it (detailed design 13, choice R7); `None` reads it against this program's
    /// own, as reflow2 does. Either way a path names on disk what it names to the program the caller started.
    pub working_folder: Option<std::path::PathBuf>,
    /// The design's own folder, on a person's own machine: the one that holds its store's folder, as `host` finds it for
    /// each call. A path in a pin is read from it first, and from the working folder after (interface 8, section 3).
    pub design_folder: Option<std::path::PathBuf>,
    /// Where the note of the file the design was last exported to is kept, on a person's own machine; `None` hosted.
    pub export_note: Option<std::path::PathBuf>,
    /// The process serving the call serves other sessions too: the holder, which every session on a person's own
    /// machine goes through (detailed design 13, choice R7), and a hosted program. `false` for a call from the shell
    /// that opened the design itself. A seat that process hands out cannot be followed by its process (reflow2's
    /// `serving_many_sessions`; `mint_seat`).
    pub serves_many: bool,
    /// This machine's name, as the system states it (reflow2's `machine`): what a seat `mint_seat` hands out starts
    /// with, so a later reader can tell a seat of this machine from one of another.
    pub machine: String,
}

/// How a fact about the caller was established (interface 9, rule 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Established {
    /// The trusted gateway said so, hosted: the gateway's name, as the operator gave it.
    Gateway(String),
    /// The caller said so, on a person's own machine.
    CallerSaid,
    /// Nobody was named, with why.
    Nobody(&'static str),
    /// Hosted, and nothing establishes who is calling: no gateway was named at start, or the gateway named nobody on
    /// this call. A name the call gave is credited and signs nothing, and no call can sign or settle intent; with
    /// why, in reflow2's words (build 7 of 8, step 4).
    NotEstablished(String),
}

/// A named contributor, and how the name was established.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// A contributor's id, or `None` when nobody was named.
    pub id: Option<String>,
    /// How it was established.
    pub established: Established,
}

/// The facts said with every call (interface 9, section 2). The open design is held by `host` and
/// passed beside these facts, not looked into by `host`.
#[derive(Debug)]
pub struct CallFacts<D = crate::OpenDesign> {
    /// Who the call writes for.
    pub writes_for: Named,
    /// The agent making the call for that person, if one was named.
    pub acting_agent: Named,
    /// The host's short handle for the caller, if one was sent: at most 128 printing characters.
    pub seat: Option<String>,
    /// The design's owners as the host names them: information only (interface 9, rule 5). Read only behind the
    /// trusted gateway, and handed with the writer's facts to the advisory rule on who can give the owner's word.
    pub design_owners: Vec<String>,
    /// What this connection has said and been asked about the increment, for each design it has written to
    /// (interface 9, section 2). `host` makes one when a connection opens and hands it with every call; a call
    /// that is handed none of its own has an empty one, which ends with the call.
    pub increments: Increments,
    /// The call's stop signal (interface 9, section 2 and rule 7): `host` makes one for each call and raises it when
    /// the client cancels the call or its connection closes; `callpath` puts it around the call's view or batch.
    pub stop: Stop,
    /// How another design of the same hub is reached on this call (interface 8, section 2): made by `host` for this
    /// call, already narrowed to the designs the caller may read; the empty one on a person's own machine.
    /// `callpath` hands it to the tools of `hub`, and to no other (`CallFacts::others`), asks it where a call on a hub
    /// is aimed, and carries a change's spread through it into the hub's other designs (`aim.rs`).
    pub finder: Arc<dyn Finder<D>>,
    /// Why this program serves no hub, on a call that carried a list of a hub's members all the same: the call runs
    /// on the one design, and its reply says why (reflow2's `admitted`). `None` on a call that carried no such list,
    /// and on one whose list the finder gives.
    pub hub_not_served: Option<&'static str>,
}

impl<D> Clone for CallFacts<D> {
    fn clone(&self) -> Self {
        Self {
            writes_for: self.writes_for.clone(),
            acting_agent: self.acting_agent.clone(),
            seat: self.seat.clone(),
            design_owners: self.design_owners.clone(),
            increments: self.increments.clone(),
            stop: self.stop.clone(),
            finder: Arc::clone(&self.finder),
            hub_not_served: self.hub_not_served,
        }
    }
}

/// A call's stop signal (interface 9, section 2 and rule 7). Made not raised; a copy is the same signal. `host`
/// raises it when the client cancels the call or its connection closes; `callpath` puts it around the view or the
/// batch before the handler runs, so the next pull on a stream of either ends as "stopped", and a write whose
/// signal is raised before its commit is discarded, so nothing of it is written.
#[derive(Debug, Clone, Default)]
pub struct Stop(graph::StopSignal);

impl Stop {
    /// Raise it: the call stops reading at its next pull on a stream, and writes nothing it has not committed.
    pub fn raise(&self) {
        self.0.raise();
    }

    /// The same signal, raised of itself too once `ends` has passed: for one design's part of a call to every design
    /// of a hub, whose clock ends then. The call's own signal is not raised by it.
    pub(crate) fn with_time(&self, ends: Instant) -> Self {
        Self(self.0.with_time(ends))
    }

    /// Whether its time, and not the call's own signal, stopped a reader.
    pub(crate) fn time_stopped_it(&self) -> bool {
        self.0.time_stopped_it()
    }

    /// The signal `graph` is handed, around a view or a batch.
    pub fn signal(&self) -> graph::StopSignal {
        self.0.clone()
    }

    /// Whether it is raised. `host` asks it while a call waits for another design to open.
    pub fn is_raised(&self) -> bool {
        self.0.is_raised()
    }
}

impl<D: Opened> CallFacts<D> {
    /// A call on a person's own machine that names nobody.
    pub fn nobody_named() -> Self {
        let nobody = Named {
            id: None,
            established: Established::Nobody("no writer was named on this call"),
        };
        Self {
            writes_for: nobody.clone(),
            acting_agent: nobody,
            seat: None,
            design_owners: Vec::new(),
            increments: Increments::default(),
            stop: Stop::default(),
            finder: Arc::new(Alone),
            hub_not_served: None,
        }
    }

    /// The facts of the same call where it runs on `member`, a member of the hub it came to (interface 8, rule 3):
    /// the same writer, seat, memory of the increment and stop signal. The owners the host named are the hub's, and
    /// are not carried: the member's own record says who owns it. The finder is the call's own, on a design that is
    /// no hub: a design never serves a hub from inside another's.
    pub(crate) fn on_a_member(&self, member: &str) -> Self {
        Self {
            design_owners: Vec::new(),
            finder: Arc::new(OnAMember {
                finder: Arc::clone(&self.finder),
                member: member.to_string(),
            }),
            ..self.clone()
        }
    }

    /// The finder as a tool of `hub` is handed it (interface 7, section 3; interface 9, rules 6 and 7): the same
    /// asks, and each design it gives is a read view with this call's stop signal around it, so no handler can
    /// write in another design, and a call that is stopped stops reading there too.
    pub fn others(&self) -> impl Finder<D::View> {
        ReadOnly {
            finder: Arc::clone(&self.finder),
            stop: self.stop.clone(),
        }
    }
}

/// What `host` puts among a call's facts, over whatever it holds open designs as.
impl<D> CallFacts<D> {
    /// The call with the finder `host` made for it, by which another design of the same hub is reached.
    pub fn with_finder(mut self, finder: Arc<dyn Finder<D>>) -> Self {
        self.finder = finder;
        self
    }

    /// The call as one of the connection that holds `increments`: what the connection said it is working on, and
    /// its count of writes outside the increments, go on from call to call (interface 9, section 2).
    pub fn with_increments(mut self, increments: Increments) -> Self {
        self.increments = increments;
        self
    }

    /// The seat as sent, kept only when it is at most 128 printing characters (interface 9).
    pub fn with_seat(mut self, seat: Option<&str>) -> Self {
        self.seat = seat
            .filter(|s| {
                !s.is_empty() && s.chars().count() <= 128 && s.chars().all(|c| !c.is_control())
            })
            .map(str::to_string);
        self
    }
}

/// The finder of a call where it runs on a member (`CallFacts::on_a_member`).
#[derive(Debug)]
struct OnAMember<D> {
    finder: Arc<dyn Finder<D>>,
    member: String,
}

impl<D: Opened> Finder<D> for OnAMember<D> {
    fn members(&self) -> Option<Members> {
        None
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound> {
        self.finder.find(id, by)
    }

    fn is_here(&self, id: &str) -> bool {
        id == self.member
    }

    fn may_read(&self, id: &str) -> Option<bool> {
        self.finder.may_read(id)
    }

    /// A pinned design may pin others by their exports, and says of those what this one says of its own. No call is
    /// aimed from it: it is asked for no pins.
    fn exports(&self) -> Option<&dyn Exports> {
        self.finder.exports()
    }
}

/// A call's finder, giving read views (`CallFacts::others`).
#[derive(Debug)]
struct ReadOnly<D> {
    finder: Arc<dyn Finder<D>>,
    stop: Stop,
}

/// A read view of a found design. The view goes first: nothing reads a design that is no longer held.
#[derive(Debug)]
struct HeldView<D: Opened> {
    view: D::View,
    _held: Box<dyn Held<D>>,
}

impl<D: Opened> Held<D::View> for HeldView<D> {
    fn design(&self) -> &D::View {
        &self.view
    }
}

impl<D: Opened> Finder<D::View> for ReadOnly<D> {
    fn members(&self) -> Option<Members> {
        self.finder.members()
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D::View>>, NotFound> {
        let held = self.finder.find(id, by)?;
        Ok(Box::new(HeldView {
            view: held.design().seen(self.stop.signal(), None),
            _held: held,
        }))
    }

    fn is_here(&self, id: &str) -> bool {
        self.finder.is_here(id)
    }

    fn may_read(&self, id: &str) -> Option<bool> {
        self.finder.may_read(id)
    }

    fn exports(&self) -> Option<&dyn Exports> {
        self.finder.exports()
    }
}

/// The most entries one connection's memory of the increment holds, each a caller on a design; past it, the one
/// written longest ago goes first, so a connection's memory does not grow with the designs it visits or the callers a
/// gateway sends over it (interface 9, section 7).
const REMEMBERED: usize = 1_024;

/// Who a caller is on a connection: the seat it sends, or its connection when it sends none (interface 9, rule 8;
/// detailed design 12, choice P3). A gateway sends the calls of many callers over one connection.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Seat {
    Seat(String),
    Connection(u64),
}

impl<D> CallFacts<D> {
    /// Who the caller is, to what is kept between its calls.
    pub(crate) fn caller(&self) -> Seat {
        match &self.seat {
            Some(seat) => Seat::Seat(seat.clone()),
            None => Seat::Connection(self.increments.connection()),
        }
    }
}

/// A session's memory of the increment (interface 9, section 2; detailed design 12, "Stage 12: the increment a
/// write was for"): for each caller on the connection and each design it has written to, what it said it is working on
/// and its count of writes outside the increments. It is the connection's, never the running program's or a thread's: `host` makes
/// an empty one when a connection opens, hands a copy of the handle with every call's facts, and drops it with the
/// connection. A copy shares the one memory. Nothing of it is written anywhere, and only stage 12 changes it; the
/// one other read of it copies out the increment the caller said, for the facts a handler is handed. What an
/// entry holds is `tools`' to work out, and this module does not look inside.
///
/// Since build 6, step 4, the handle also names its connection, by a number no other connection of the running
/// program is given: the table of hints held back remembers a caller that sends no seat by it (detailed design 12,
/// choice P3). A copy names the same connection.
///
/// Since build 7, step 6, the handle also holds the connection's seat in the program's register of the seats it
/// holds ([`seat_held`]) for as long as the connection lasts: when the last copy goes, the seat is let go.
#[derive(Debug, Clone)]
pub struct Increments {
    /// Each caller and design with what is held for them, the one written longest ago first.
    held: std::sync::Arc<std::sync::Mutex<Vec<(Seat, String, tools::increment::Held)>>>,
    /// The connection's number.
    connection: u64,
    /// The connection's hold on its seat in the register, let go when the last copy of the handle goes.
    _lease: std::sync::Arc<Lease>,
}

impl Default for Increments {
    /// An empty memory, for a new connection.
    fn default() -> Self {
        static CONNECTIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let connection = CONNECTIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            held: std::sync::Arc::default(),
            connection,
            _lease: std::sync::Arc::new(Lease(connection)),
        }
    }
}

/// The seats this program made for its connections (reflow2's `SeatRegistry`): those of the connections that last
/// (`attached`, by connection), and every one it ever made (`ever`), so a seat it made and no longer holds reads
/// `gone`, and a seat it never made is not its to answer. Kept in the running program only, never written; `ever`
/// grows with the connections the program serves, as reflow2's does with its sessions, and goes with the program.
#[derive(Debug, Default)]
struct Seats {
    attached: std::collections::HashMap<u64, String>,
    ever: std::collections::HashSet<String>,
}

fn seats() -> &'static std::sync::Mutex<Seats> {
    static SEATS: std::sync::OnceLock<std::sync::Mutex<Seats>> = std::sync::OnceLock::new();
    SEATS.get_or_init(Default::default)
}

/// A connection's hold on its seat: let go when it is dropped, which is when the connection's last handle goes.
#[derive(Debug)]
struct Lease(u64);

impl Drop for Lease {
    fn drop(&mut self) {
        seats()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .attached
            .remove(&self.0);
    }
}

/// Keep `seat` as the seat of `connection` while the connection lasts (reflow2's `register_seat`).
pub(crate) fn hold_seat(connection: u64, seat: &str) {
    let mut seats = seats()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if seats.attached.get(&connection).map(String::as_str) != Some(seat) {
        seats.attached.insert(connection, seat.to_string());
        seats.ever.insert(seat.to_string());
    }
}

/// Whether a seat this program made for a connection is held still: `Some(true)` while its connection lasts,
/// `Some(false)` once it has gone, and `None` for a seat it never made (reflow2's `registry_verdict`).
pub(crate) fn seat_held(seat: &str) -> Option<bool> {
    let seats = seats()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !seats.ever.contains(seat) {
        return None;
    }
    Some(seats.attached.values().any(|held| held == seat))
}

impl Increments {
    /// The connection's number, which no other connection of the running program is given.
    pub(crate) fn connection(&self) -> u64 {
        self.connection
    }

    /// The open increment `caller` said it is working on, for `design`, if the memory holds one: read for the
    /// facts every handler is handed (detailed design 12, "What a handler is handed of the session's increment").
    /// Nothing is changed: the entry stays where it is in the memory's order and no count moves. The lock is held
    /// to copy the one id out.
    pub(crate) fn said_for(&self, caller: &Seat, design: &str) -> Option<String> {
        let held = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        held.iter()
            .find(|(who, id, _)| who == caller && id == design)
            .and_then(|(_, _, held)| held.said().map(str::to_string))
    }

    /// What is held for `caller` on `design`, as it stands; nothing is changed by the reading.
    pub(crate) fn held_for(&self, caller: &Seat, design: &str) -> tools::increment::Held {
        let held = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        held.iter()
            .find(|(who, id, _)| who == caller && id == design)
            .map(|(_, _, held)| held.clone())
            .unwrap_or_default()
    }

    /// Stage 12, for one caller on one design: `ask` is handed what is held for them and answers the field with what is
    /// held from now on. The connection's lock is held from the reading of the entry to the keeping of the next
    /// one, so two writes of one connection are counted one after the other. `ask` only reads, through a view, so
    /// no writer and no other connection waits on it.
    pub(crate) fn on_design<T>(
        &self,
        caller: Seat,
        design: &str,
        ask: impl FnOnce(&tools::increment::Held) -> (T, tools::increment::Held),
    ) -> T {
        let mut held = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let before = match held
            .iter()
            .position(|(who, id, _)| *who == caller && id == design)
        {
            Some(at) => held.remove(at).2,
            None => tools::increment::Held::default(),
        };
        let (answer, after) = ask(&before);
        if held.len() >= REMEMBERED {
            held.remove(0);
        }
        held.push((caller, design.to_string(), after));
        answer
    }
}

/// The counts of reads and writes of a connection's callers, where a connection lasts (interface 9, section 7): each
/// seat's apart, and the connection's own for the calls that name none, since a gateway sends the calls of many callers
/// over one connection (rule 8).
#[derive(Debug, Default)]
pub struct Counts {
    /// Each caller's counts, the one that called longest ago first; at most [`REMEMBERED`].
    callers: std::sync::Mutex<Vec<(Option<String>, Count)>>,
}

/// One caller's calls so far.
#[derive(Debug, Clone, Copy, Default)]
struct Count {
    reads: u64,
    writes: u64,
    /// The calls refused before a design was named for them, which the table of hints counts (detailed design 12,
    /// "The table of hints held back").
    refused: u64,
}

impl Counts {
    /// What `ask` answers of the counts of the caller `seat` names; the caller is then the one that called last.
    fn of<T>(&self, seat: Option<&str>, ask: impl FnOnce(&mut Count) -> T) -> T {
        let mut callers = self
            .callers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut caller = match callers.iter().position(|(who, _)| who.as_deref() == seat) {
            Some(at) => callers.remove(at),
            None => (seat.map(str::to_string), Count::default()),
        };
        let answer = ask(&mut caller.1);
        if callers.len() >= REMEMBERED {
            callers.remove(0);
        }
        callers.push(caller);
        answer
    }

    /// Count one call of the caller `seat` names, or of the connection when it names none: a read or a write.
    pub fn count(&self, seat: Option<&str>, wrote: bool) {
        self.of(seat, |count| match wrote {
            true => count.writes += 1,
            false => count.reads += 1,
        });
    }

    /// The reads and writes of that caller counted so far.
    pub fn read(&self, seat: Option<&str>) -> (u64, u64) {
        self.of(seat, |count| (count.reads, count.writes))
    }

    /// Count one call of that caller refused before a design was named for it.
    pub(crate) fn count_refused(&self, seat: Option<&str>) {
        self.of(seat, |count| count.refused += 1);
    }

    /// That caller's calls refused before a design was named for them, so far.
    pub(crate) fn refused(&self, seat: Option<&str>) -> u64 {
        self.of(seat, |count| count.refused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OpenDesign;

    #[test]
    fn each_caller_on_a_connection_is_counted_apart_and_so_many_are_remembered() {
        let counts = Counts::default();
        counts.count(Some("a"), false);
        counts.count(Some("a"), true);
        counts.count(Some("b"), false);
        counts.count(None, true);
        counts.count_refused(Some("b"));
        assert_eq!(counts.read(Some("a")), (1, 1));
        assert_eq!(counts.read(Some("b")), (1, 0));
        assert_eq!(counts.read(None), (0, 1));
        assert_eq!(counts.read(Some("c")), (0, 0));
        let refused = [Some("a"), Some("b"), None].map(|seat| counts.refused(seat));
        assert_eq!(refused, [0, 1, 0]);
        // Past the most that are remembered, the caller that called longest ago starts again; one that called since does
        // not.
        counts.count(Some("a"), false);
        for n in 0..REMEMBERED - 1 {
            counts.count(Some(&format!("n{n}")), false);
        }
        assert_eq!(counts.callers.lock().unwrap().len(), REMEMBERED);
        assert_eq!(counts.read(Some("a")), (2, 1));
        assert_eq!(counts.read(Some("b")), (0, 0));
    }

    #[test]
    fn a_seat_over_128_characters_or_with_a_control_character_is_treated_as_not_sent() {
        let long = "a".repeat(129);
        assert_eq!(
            <CallFacts>::nobody_named().with_seat(Some(&long)).seat,
            None
        );
        assert_eq!(
            <CallFacts>::nobody_named().with_seat(Some("a\nb")).seat,
            None
        );
        assert_eq!(
            <CallFacts>::nobody_named()
                .with_seat(Some("agent-1"))
                .seat
                .as_deref(),
            Some("agent-1")
        );
    }

    #[test]
    fn a_connections_memory_of_the_increment_is_kept_for_each_design_and_has_a_most() {
        let increments = Increments::default();
        let me = || Seat::Connection(0);
        let designs = |i: &Increments| -> Vec<String> {
            i.held
                .lock()
                .unwrap()
                .iter()
                .map(|(_, id, _)| id.clone())
                .collect()
        };
        for n in 0..REMEMBERED {
            increments.on_design(me(), &format!("design-{n}"), |held| ((), held.clone()));
        }
        assert_eq!(designs(&increments).len(), REMEMBERED);
        // A design written to again is the one written last, and is not held twice.
        increments.on_design(me(), "design-0", |held| ((), held.clone()));
        assert_eq!(designs(&increments).len(), REMEMBERED);
        assert_eq!(
            designs(&increments).last().map(String::as_str),
            Some("design-0")
        );
        // One more design, and the one written longest ago goes: no longer the first, which was written again.
        increments.on_design(me(), "one-more", |held| ((), held.clone()));
        let kept = designs(&increments);
        assert_eq!(kept.len(), REMEMBERED);
        assert!(!kept.contains(&"design-1".to_string()));
        assert!(kept.contains(&"design-0".to_string()));
        assert!(kept.contains(&"one-more".to_string()));
        // A copy of the handle is the same memory; a new one is another connection's.
        assert_eq!(designs(&increments.clone()), kept);
        assert!(designs(&Increments::default()).is_empty());
        // A call that names nobody and is handed no memory has an empty one of its own.
        assert!(designs(&<CallFacts>::nobody_named().increments).is_empty());
        assert_eq!(
            designs(
                &<CallFacts>::nobody_named()
                    .with_increments(increments)
                    .increments
            ),
            kept
        );
    }

    /// Interface 8, rule 3: where a call runs on a member, its facts are the call's own, but the owners the host named,
    /// who are the hub's, are left out, and the finder says that the design is no hub: it is the member's, and finds
    /// still what the call may read.
    #[test]
    fn on_a_member_a_calls_facts_are_its_own_without_the_hubs_owners_or_its_members() {
        #[derive(Debug)]
        struct OfAHub;
        impl Finder<OpenDesign> for OfAHub {
            fn members(&self) -> Option<Members> {
                Some(Members::default())
            }
            fn find(
                &self,
                id: &str,
                _by: Option<Instant>,
            ) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
                Err(NotFound::NotNow(format!("{id} was asked for")))
            }
            fn is_here(&self, id: &str) -> bool {
                id == "hub"
            }
        }
        let call = CallFacts {
            design_owners: vec!["who:owner".into()],
            ..<CallFacts>::nobody_named()
        }
        .with_seat(Some("s-1"))
        .with_finder(Arc::new(OfAHub));
        let there = call.on_a_member("member");
        assert!(there.design_owners.is_empty());
        let (hub, member) = (call.others(), there.others());
        assert!(hub.members().is_some() && hub.is_here("hub"));
        assert_eq!(member.members(), None);
        assert!(member.is_here("member") && !member.is_here("hub"));
        assert_eq!(
            member.find("x", None).unwrap_err().words(),
            "x was asked for"
        );
        assert_eq!(there.seat.as_deref(), Some("s-1"));
        assert_eq!(there.increments.connection(), call.increments.connection());
        call.stop.raise();
        assert!(there.stop.is_raised(), "the stop signal is the call's own");
    }

    /// A connection's seat is held while a handle on the connection lasts, and read as gone once the last goes; a
    /// seat the program never made is not its to answer.
    #[test]
    fn a_connections_seat_is_held_while_the_connection_lasts() {
        let increments = Increments::default();
        let copy = increments.clone();
        hold_seat(increments.connection(), "box:1:held-seat");
        assert_eq!(seat_held("box:1:held-seat"), Some(true));
        assert_eq!(seat_held("box:1:never-made"), None);
        drop(increments);
        assert_eq!(
            seat_held("box:1:held-seat"),
            Some(true),
            "a copy still holds it"
        );
        drop(copy);
        assert_eq!(seat_held("box:1:held-seat"), Some(false));
    }
}
