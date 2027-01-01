//! What stands in for the modules below `callpath`: an open design, the tools served on it, the finder `host` makes, and
//! what the steps ask of `tools`, `kinds` and `hub` ([`Below`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use callpath::below::{Argument, Below};
use callpath::session::{Allows, CallFacts, Connection, Counts, WayOfRunning};
use callpath::{Program, Trace};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{
    Beside, ChangeList, GraphError, Identity, Reader, StopSignal, Value as Kept, WriterFacts, props,
};
use hub::clock::Clock;
use hub::far::{NamedElsewhere, Until};
use hub::finder::{Exported, Exports, Finder, Held, Members, NotFound, Unread};
use hub::picture::{Picture, Read, Shown};
use hub::pins::Pins;
use hub::place::{OpenAcross, Places};
use hub::tied::Tied;
use hub::twice::{HeldElsewhere, HeldIn};
use hub::walk::{Carried, Reached};
use kinds::common::held_elsewhere::{HeldAlike, Written};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use tools::answer::Answer;
use tools::answer::budget::chars_of;
use tools::as_read::AsRead;
use tools::held_elsewhere::Made;
use tools::hints::HeldBack;
use tools::increment::{Said, Wrote};
use tools::list::Entry;
use tools::served::{Given, Handler, Opened, Tool};

/// What happened, in order: each stand-in writes what it was asked.
pub type Log = Arc<Mutex<Vec<String>>>;

pub fn note(log: &Log, what: impl Into<String>) {
    log.lock().unwrap().push(what.into());
}

pub fn taken(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.lock().unwrap())
}

// ---- an open design ---------------------------------------------------------------------------------------------------

/// The kept results and the text index: `callpath` hands them on and looks into neither.
#[derive(Debug)]
pub struct Results(pub &'static str);
#[derive(Debug)]
pub struct Index(pub &'static str);

/// An open design over `graph`'s stand-in.
#[derive(Debug)]
pub struct Open {
    pub id: &'static str,
    pub holds: Arc<StandInDesign>,
    /// Another write holds it.
    pub busy: bool,
    pub log: Log,
    results: Results,
    index: Index,
}

/// Its write batch: the requirements put, written at the commit.
#[derive(Debug)]
pub struct Batch {
    design: Arc<StandInDesign>,
    puts: Vec<(String, String)>,
    pub facts: WriterFacts,
    pub stop: StopSignal,
    pub beside: Option<Beside>,
    log: Log,
}

impl Batch {
    pub fn put(&mut self, id: &str, text: &str) {
        self.puts.push((id.into(), text.into()));
    }
}

impl Open {
    /// The design `id` holding a requirement of each of these ids.
    pub fn holding(id: &'static str, requirements: &[&str], log: &Log) -> Self {
        let mut holds = StandInReader::new();
        for one in requirements {
            holds = holds.with_record("Requirement", one, props! {"text" => "as it was"});
        }
        Self {
            id,
            holds: Arc::new(StandInDesign::new(id, holds)),
            busy: false,
            log: Arc::clone(log),
            results: Results("the results"),
            index: Index("the index"),
        }
    }

    /// What the requirement `id` says; `None` when the design holds none.
    pub fn says(&self, id: &str) -> Option<String> {
        let record = self.holds.view().record("Requirement", id).unwrap()?;
        text_of(&record.properties)
    }
}

fn text_of(properties: &graph::Properties) -> Option<String> {
    let text = properties.get("text").and_then(Kept::as_str);
    text.map(str::to_string)
}

impl Opened for Open {
    type Design = StandInDesign;
    type View = StandInReader;
    type Batch = Batch;
    type Views = Results;
    type Search = Index;

    fn identity(&self) -> Identity {
        Identity::new(self.id, format!("the {}", self.id))
    }

    fn made_under(&self) -> Option<u32> {
        None
    }

    fn whole(&self) -> &StandInDesign {
        &self.holds
    }

    fn kept(&self) -> &Results {
        &self.results
    }

    fn index(&self) -> &Index {
        &self.index
    }

    fn seen(&self, stop: StopSignal, beside: Option<Beside>) -> StandInReader {
        let view = self.holds.view();
        // Put beside it first: the stand-in reader's copy with something beside it has a signal of its own.
        match beside {
            Some(beside) => view.with_beside(beside).with_stop(stop),
            None => view.with_stop(stop),
        }
    }

    fn write(
        &self,
        wait: Duration,
        facts: WriterFacts,
        stop: StopSignal,
        beside: Option<Beside>,
    ) -> Result<Batch, GraphError> {
        note(&self.log, "a batch");
        if self.busy {
            return Err(busy(wait));
        }
        Ok(Batch {
            design: Arc::clone(&self.holds),
            puts: Vec::new(),
            facts,
            stop,
            beside,
            log: Arc::clone(&self.log),
        })
    }

    fn commit(batch: Batch) -> Result<ChangeList, GraphError> {
        note(&batch.log, "commit");
        let receipt = batch.design.commit(|mut holds| {
            for (id, text) in batch.puts {
                holds = holds.with_record("Requirement", &id, props! {"text" => text.as_str()});
            }
            holds
        });
        Ok(receipt.changes)
    }

    fn discard(batch: Batch) {
        note(&batch.log, "discard");
    }

    fn reads(&self) -> u64 {
        self.holds.counter().total()
    }
}

// ---- the tools served on it -------------------------------------------------------------------------------------------

/// What was put beside a view or a batch, by the stand-in for `hub`.
fn put_beside(beside: Option<&Beside>) -> Value {
    json!(beside.and_then(|b| b.get::<String>()))
}

/// Reads: every requirement, as many as go in the size it was given, and what it was handed.
fn look(given: &Given<'_, Open>, view: &StandInReader) -> Answer {
    let mut rows = Vec::new();
    for record in view.records_of_type("Requirement").unwrap() {
        match record {
            Ok(record) => {
                rows.push(json!({"id": record.id, "text": text_of(&record.properties)}));
            }
            Err(why) => return Answer::Failure(why.to_string()),
        }
    }
    let mut reply = json!({
        "here": given.design.id,
        "size": given.budget_chars,
        "read_only": given.session.read_only,
        "seat": given.session.own_seat,
        "calls_before": [given.session.reads, given.session.writes],
        "beside": put_beside(view.beside()),
        "handed": [given.views.0, given.search.0],
        "rows": rows,
    });
    while given
        .budget_chars
        .is_some_and(|size| chars_of(&reply) as u64 > size)
        && reply["rows"].as_array_mut().unwrap().pop().is_some()
    {}
    Answer::data(reply)
}

/// Writes one requirement, and says what it was handed. `no` is refused, once it has been put in the batch.
fn write(given: &Given<'_, Open>, batch: &mut Batch) -> Answer {
    let text = |name: &str| given.args.get(name).and_then(Value::as_str).unwrap_or("");
    let (id, says) = (text("id"), text("text"));
    note(&batch.log, format!("write {id}"));
    batch.put(id, says);
    if says == "no" {
        return Answer::Refusal(format!("{id} may not say no"));
    }
    if says == "cancelled meanwhile" {
        batch.stop.raise();
    }
    Answer::data(json!({
        "node_id": id,
        "node_type": "Requirement",
        "properties": {"text": says},
        "for": batch.facts.writes_for,
        "by": format!("{:?}", batch.facts.established),
        "beside": put_beside(batch.beside.as_ref()),
        "held_back": given.session.held_back != HeldBack::default(),
        "loop_hint": "when the batch is done, run detect_gaps",
    }))
}

/// Reads until it is stopped, for five seconds at most.
fn read_on(_given: &Given<'_, Open>, view: &StandInReader) -> Answer {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(5) {
        let stopped = view
            .records_of_type("Requirement")
            .unwrap()
            .any(|r| r.is_err());
        if stopped {
            return Answer::Failure("stopped".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Answer::Refusal("nobody stopped it".into())
}

/// A search: a hit for each requirement, scored by its id's length.
fn search(given: &Given<'_, Open>, view: &StandInReader) -> Answer {
    let hits: Vec<Value> = view
        .records_of_type("Requirement")
        .unwrap()
        .map(|r| r.unwrap().id)
        .map(|id| json!({"node_id": id, "score": id.len()}))
        .collect();
    Answer::data(json!({"searched": hits.len(), "hits": hits, "limit": given.args.get("limit")}))
}

/// Answers with what a walk was carried into, when one was.
fn walk(given: &Given<'_, Open>, view: &StandInReader, carried: Option<&Carried>) -> Answer {
    Answer::data(json!({
        "here": given.design.id,
        "beside": put_beside(view.beside()),
        "crossings": carried.map(|c| c.across.crossings.clone()),
    }))
}

/// What was read of the designs of the hub, as the handler that is handed it says.
fn stands(given: &Given<'_, Open>, _view: &StandInReader, places: Option<&Places>) -> Answer {
    let mut said = json!({
        "here": given.design.id,
        "hub": places.map(|p| p.hub.clone()),
    });
    let the_hub = |p: &&Places| p.hub.as_deref() == Some(given.design.id.as_str());
    if places.filter(the_hub).is_some_and(|p| p.open.is_some()) {
        said["open_now"] = json!("of every design");
    }
    Answer::data(said)
}

/// What a page is drawn from, asked for only when the call says `id`.
fn draw(
    given: &Given<'_, Open>,
    _view: &StandInReader,
    picture: tools::served::AsksForAPicture<'_>,
) -> Answer {
    if !given.args.contains_key("id") {
        return Answer::BadArguments("nothing to draw".into());
    }
    match picture(given.args["id"] == "how it stands") {
        Ok(picture) => Answer::data(json!({"drawn": picture.designs[0].design})),
        Err(why) => Answer::Failure(why),
    }
}

/// How many requirements the design `other` holds.
fn others(given: &Given<'_, Open>, finder: &dyn Finder<StandInReader>) -> Result<usize, NotFound> {
    let other = given.args.get("other").and_then(Value::as_str).unwrap();
    let held = finder.find(other, None)?;
    Ok(held
        .design()
        .records_of_type("Requirement")
        .unwrap()
        .count())
}

/// A tool of `hub` that reads: the count of another design.
fn compare(
    given: &Given<'_, Open>,
    _view: &StandInReader,
    finder: &dyn Finder<StandInReader>,
) -> Answer {
    match others(given, finder) {
        Ok(n) => Answer::data(json!({"there": n})),
        Err(why) => Answer::Refusal(why.words().into()),
    }
}

/// A tool of `hub` that writes: that count, kept here.
fn keep_count(
    given: &Given<'_, Open>,
    batch: &mut Batch,
    finder: &dyn Finder<StandInReader>,
) -> Answer {
    match others(given, finder) {
        Ok(n) => {
            batch.put("req:count", &n.to_string());
            Answer::data(json!({"there": n}))
        }
        Err(why) => Answer::Refusal(why.words().into()),
    }
}

/// The import, which is handed the whole design and commits for itself.
fn take_in(
    given: &Given<'_, Open>,
    design: &StandInDesign,
    facts: WriterFacts,
    stop: StopSignal,
) -> Result<Answer, GraphError> {
    if stop.is_raised() {
        return Err(GraphError::Stopped);
    }
    match given.args.get("document").and_then(Value::as_str) {
        Some("busy") => Err(busy(Duration::from_secs(10))),
        Some("broken") => Err(GraphError::Storage("the disk".into())),
        _ => {
            design.commit(|holds| {
                holds.with_record("Requirement", "req:taken-in", props! {"text" => "new"})
            });
            Ok(Answer::data(json!({"for": facts.writes_for})))
        }
    }
}

fn document(_given: &Given<'_, Open>, _view: &StandInReader) -> Answer {
    Answer::Reply(tools::answer::Reply::Prose("# A document".into()))
}

/// One served tool: its arguments beside the general ones of its kind.
fn tool(name: &str, handler: Handler<Open>, arguments: &[&str]) -> Tool<Open> {
    let reads = matches!(
        handler,
        Handler::Reads(_)
            | Handler::ReadsCarried(_)
            | Handler::ReadsPlaced(_)
            | Handler::ReadsPictured(_)
            | Handler::ReadsAcross(_)
    );
    let mut takes = Map::new();
    for argument in arguments {
        takes.insert((*argument).into(), json!({"type": "string"}));
    }
    if !reads {
        for (argument, kind) in [
            ("check_only", "boolean"),
            ("echo", "string"),
            ("working_on", "string"),
            ("as_read", "object"),
        ] {
            takes.insert(argument.into(), json!({"type": kind}));
        }
    }
    for (argument, kind) in [
        ("budget_chars", "integer"),
        ("limit", "integer"),
        ("time_budget_ms", "integer"),
        ("tracked_designs", "boolean"),
        ("links", "array"),
    ] {
        if takes.contains_key(argument) {
            takes.insert(argument.into(), json!({"type": kind}));
        }
    }
    let entry: Entry = serde_json::from_value(json!({
        "name": name,
        "description": format!("{name}, for a test"),
        "annotations": {"readOnlyHint": reads},
        "inputSchema": {"type": "object", "properties": takes, "additionalProperties": false},
    }))
    .unwrap();
    Tool {
        entry: Box::leak(Box::new(entry)),
        handler,
    }
}

/// Every tool of these tests. Those whose names `hub` and `callpath` know bear reflow2's.
pub fn served() -> &'static [Tool<Open>] {
    static SERVED: OnceLock<Vec<Tool<Open>>> = OnceLock::new();
    SERVED.get_or_init(|| {
        vec![
            tool("look", Handler::Reads(look), &["id", "budget_chars"]),
            tool("write", Handler::Writes(write), &["id", "text", "links"]),
            tool("read_on", Handler::Reads(read_on), &["time_budget_ms"]),
            tool(
                "search_design",
                Handler::Reads(search),
                &["query", "limit", "budget_chars", "tracked_designs"],
            ),
            tool(
                "propagate_from",
                Handler::ReadsCarried(walk),
                &["seeds", "budget_chars"],
            ),
            tool(
                "loop_status",
                Handler::ReadsPlaced(stands),
                &["budget_chars"],
            ),
            tool("draw", Handler::ReadsPictured(draw), &["id"]),
            tool("compare", Handler::ReadsAcross(compare), &["other"]),
            tool("keep_count", Handler::WritesAcross(keep_count), &["other"]),
            tool("import_graph", Handler::Imports(take_in), &["document"]),
            tool("document", Handler::Reads(document), &[]),
            tool("find_tools", Handler::Reads(look), &[]),
        ]
    })
}

// ---- the finder -------------------------------------------------------------------------------------------------------

/// The finder: the designs a call may find, each by its id, and why another is not found.
#[derive(Debug, Default)]
pub struct Finds {
    pub designs: BTreeMap<&'static str, Arc<Open>>,
    pub not_found: BTreeMap<&'static str, NotFound>,
    pub members: Option<Members>,
    pub here: &'static str,
    pub may_read: Option<BTreeSet<&'static str>>,
    pub pins: Option<Result<Pins, String>>,
    pub files: Option<NoFiles>,
    pub log: Log,
    pub held: Arc<Mutex<usize>>,
}

impl Finds {
    /// The hub `H` with these members, all of which the caller may read.
    pub fn hub(members: impl IntoIterator<Item = Open>, log: &Log) -> Self {
        let designs: BTreeMap<_, _> = members.into_iter().map(|m| (m.id, Arc::new(m))).collect();
        let named: Vec<String> = designs.keys().map(ToString::to_string).collect();
        Self {
            may_read: Some(designs.keys().copied().chain(["H"]).collect()),
            designs,
            here: "H",
            members: Some(Members {
                hub: "H".into(),
                readable: named.clone(),
                named,
                not_readable: Vec::new(),
            }),
            log: Arc::clone(log),
            ..Self::default()
        }
    }

    /// The facts of a call that names nobody, with this finder.
    pub fn facts(self) -> CallFacts<Open> {
        CallFacts::nobody_named().with_finder(Arc::new(self))
    }
}

/// A found design. No second one is held while it is: letting it go is noted.
#[derive(Debug)]
struct Holding {
    design: Arc<Open>,
    held: Arc<Mutex<usize>>,
    log: Log,
}

impl Held<Open> for Holding {
    fn design(&self) -> &Open {
        &self.design
    }

    fn follow_the_record(&self) -> Result<(), String> {
        note(&self.log, format!("followed {}", self.design.id));
        Ok(())
    }
}

impl Drop for Holding {
    fn drop(&mut self) {
        *self.held.lock().unwrap() -= 1;
        note(&self.log, format!("let go {}", self.design.id));
    }
}

impl Finder<Open> for Finds {
    fn members(&self) -> Option<Members> {
        self.members.clone()
    }

    fn find(&self, id: &str, _by: Option<Instant>) -> Result<Box<dyn Held<Open>>, NotFound> {
        note(&self.log, format!("find {id}"));
        if let Some(why) = self.not_found.get(id) {
            return Err(why.clone());
        }
        let Some(design) = self.designs.get(id) else {
            return Err(NotFound::NotHere(format!("{id} is not here")));
        };
        let mut held = self.held.lock().unwrap();
        *held += 1;
        assert_eq!(*held, 1, "{id} is asked for while another is held");
        Ok(Box::new(Holding {
            design: Arc::clone(design),
            held: Arc::clone(&self.held),
            log: Arc::clone(&self.log),
        }))
    }

    fn is_here(&self, id: &str) -> bool {
        self.here == id
    }

    fn may_read(&self, id: &str) -> Option<bool> {
        Some(self.may_read.as_ref()?.contains(id))
    }

    fn pins(&self) -> Option<Result<Pins, String>> {
        self.pins.clone()
    }

    fn exports(&self) -> Option<&dyn Exports> {
        self.files.as_ref().map(|files| files as &dyn Exports)
    }
}

/// The export files of a person's own machine, where none is ever there.
#[derive(Debug, Default)]
pub struct NoFiles;

impl Exports for NoFiles {
    fn read(&self, _path: &str) -> Result<Arc<Exported>, Unread> {
        Err(Unread::Missing)
    }
}

// ---- what the steps ask of the modules below --------------------------------------------------------------------------

/// The modules below, as a test sets them.
#[derive(Debug)]
pub struct Stands {
    pub served: &'static [Tool<Open>],
    pub log: Log,
    /// Why no writer is taken.
    pub refuses_the_writer: Option<&'static str>,
    /// The writer's credit cannot be written.
    pub no_credit: bool,
    /// The designs whose reasoning rests on others.
    pub rest_on_others: Vec<&'static str>,
}

impl Stands {
    pub fn new(log: &Log) -> Self {
        Self {
            served: served(),
            log: Arc::clone(log),
            refuses_the_writer: None,
            no_credit: false,
            rest_on_others: Vec::new(),
        }
    }

    pub fn program(self) -> Program<Stands> {
        Program::over(self, "9.9.9", &[]).unwrap()
    }

    fn read_for(&self, far: &mut Far<'_>, id: &str) -> Option<Beside> {
        if !self.rest_on_others.contains(&id) {
            return None;
        }
        note(&self.log, format!("read for {id}"));
        let beside = Beside::of(format!("read for {id}"));
        far.read.insert(id.into(), beside.clone());
        Some(beside)
    }
}

/// What was read of other designs, for each design it was read for.
pub struct Far<'a> {
    finder: &'a dyn Finder<Open>,
    read: BTreeMap<String, Beside>,
}

/// The walks of one call: carried on into every member the finder gives.
pub struct Walks<'a>(&'a dyn Finder<Open>);

/// The answer to a call that says it goes on to `epoch:too-soon`, with where that was asked.
fn too_soon(said: &Said, asked: &str) -> Option<Answer> {
    matches!(said, Said::Id(to) if to == "epoch:too-soon")
        .then(|| Answer::Refusal(format!("too soon, {asked}")))
}

impl Below for Stands {
    type Design = Open;
    type Far<'a> = Far<'a>;
    type Walks<'a> = Walks<'a>;

    fn served(&self) -> &'static [Tool<Open>] {
        self.served
    }

    fn fixed_text(&self) -> &'static str {
        "The fixed text."
    }

    fn not_served(&self, name: &str) -> String {
        format!("no `{name}` here.")
    }

    fn read_since(&self, batch: &Batch, sent: &AsRead) -> Result<Option<String>, GraphError> {
        note(&self.log, "as read?");
        let as_it_was = AsRead::of(Some(&json!({"req:new": "as it was"})));
        let _ = batch;
        Ok((*sent != as_it_was).then(|| format!("not as read: {sent:?}")))
    }

    fn written(&self, batch: &Batch) -> Result<Option<Value>, GraphError> {
        Ok((!batch.puts.is_empty()).then(|| json!(batch.puts.len())))
    }

    fn worked_out_again(&self, _batch: &Batch, answer: Answer) -> Answer {
        note(&self.log, "worked out again?");
        answer
    }

    fn now_refuted(&self, _batch: &Batch, answer: Answer) -> Answer {
        note(&self.log, "refuted?");
        answer
    }

    fn goes_on(
        &self,
        _batch: &Batch,
        said: &Said,
        _held: &tools::increment::Held,
    ) -> Option<Answer> {
        too_soon(said, "in its batch")
    }

    fn goes_on_as_it_is(
        &self,
        _view: &StandInReader,
        said: &Said,
        _held: &tools::increment::Held,
    ) -> Option<Answer> {
        too_soon(said, "as it is")
    }

    fn increment(
        &self,
        _view: &StandInReader,
        found: Option<&StandInReader>,
        tool: &str,
        wrote: &Wrote,
        said: &Said,
        held: &tools::increment::Held,
    ) -> (Option<Map<String, Value>>, tools::increment::Held) {
        let changed = match wrote {
            Wrote::Nothing => json!("nothing"),
            Wrote::Changes(list) => json!(list.entries.len()),
            Wrote::NotRead => json!("not read"),
        };
        let field = json!({"after": tool, "found": found.is_some(), "changed": changed, "said": format!("{said:?}")});
        (field.as_object().cloned(), held.clone())
    }

    fn left_unanswered(&self, _view: &StandInReader, _wrote: &Wrote) -> (Option<Value>, u64) {
        (Some(json!("left")), 7)
    }

    fn may_belong_lower(&self, _view: &StandInReader, _wrote: &Wrote) -> Option<Value> {
        Some(json!("may go lower"))
    }

    fn with_no_module(&self, _view: &StandInReader, _wrote: &Wrote) -> Option<Value> {
        Some(json!("homeless"))
    }

    fn written_once(&self, _view: &StandInReader, made: &Made) -> Vec<Written> {
        let of = |(record_type, id): &(String, String)| Written {
            id: id.clone(),
            record_type: record_type.clone(),
            ..Written::default()
        };
        made.0.iter().map(of).collect()
    }

    fn set_out(
        &self,
        design: &Open,
        view: &StandInReader,
        argument: Argument<'_, '_>,
    ) -> Result<Option<Carried>, String> {
        let beside = put_beside(view.beside());
        note(
            &self.log,
            format!("set out in {} beside {beside}", design.id),
        );
        match argument("seeds").and_then(Value::as_str) {
            Some("broken") => Err("the walk broke".into()),
            Some(_) => Ok(Some(Carried::starting(Reached::default()))),
            None => Ok(None),
        }
    }

    fn check_writer(
        &self,
        _view: &StandInReader,
        facts: &WriterFacts,
    ) -> Result<Result<(), String>, GraphError> {
        note(&self.log, format!("who writes? {:?}", facts.writes_for));
        Ok(self
            .refuses_the_writer
            .map_or(Ok(()), |why| Err(why.into())))
    }

    fn credit(&self, _batch: &mut Batch) -> Result<(), GraphError> {
        note(&self.log, "credit");
        if self.no_credit {
            return Err(GraphError::Storage("no credit was written".into()));
        }
        Ok(())
    }

    fn far_ends<'a>(&self, finder: &'a dyn Finder<Open>, named: NamedElsewhere) -> Far<'a> {
        if format!("{named:?}") != format!("{:?}", NamedElsewhere::default()) {
            note(&self.log, "the write names others");
        }
        Far {
            finder,
            read: BTreeMap::new(),
        }
    }

    fn known(&self, far: &Far<'_>, id: &str) -> Option<Beside> {
        far.read.get(id).cloned()
    }

    fn read_for_the_one_here(
        &self,
        far: &mut Far<'_>,
        id: &str,
        design: &Open,
        until: &Until,
    ) -> Result<Option<Beside>, NotFound> {
        assert_eq!(id, design.id);
        assert!(until.by.is_none() || far.finder.members().is_some());
        Ok(self.read_for(far, id))
    }

    fn read_for_one_held(
        &self,
        far: &mut Far<'_>,
        id: &str,
        held: Box<dyn Held<Open>>,
        until: &Until,
    ) -> Result<Box<dyn Held<Open>>, NotFound> {
        // Let go while the others are read, and found again.
        drop(held);
        self.read_for(far, id);
        far.finder.find(id, until.by)
    }

    fn walks<'a>(
        &self,
        finder: &'a dyn Finder<Open>,
        _clock: Clock,
        _stop: StopSignal,
    ) -> Option<Walks<'a>> {
        finder.members().map(|_| Walks(finder))
    }

    fn carry_on(&self, walks: &mut Walks<'_>, _far: &mut Far<'_>, carried: &mut Carried) {
        for member in walks.0.members().unwrap().readable {
            // The finder of these tests holds one design at a time, so none may be held while a walk goes on.
            if walks.0.find(&member, None).is_ok() {
                carried.across.crossings.push(member);
            }
        }
    }

    fn places(&self, finder: &dyn Finder<Open>, here: &str, until: &Until) -> Option<Places> {
        assert!(until.by.is_some(), "the reading has a clock");
        let members = finder.members()?;
        note(&self.log, format!("places, asked from {here}"));
        Some(Places {
            hub: Some(members.hub),
            ..Places::default()
        })
    }

    fn picture(
        &self,
        _finder: &dyn Finder<Open>,
        here: &str,
        standing: bool,
        until: &Until,
    ) -> Result<Picture, String> {
        assert!(until.by.is_some(), "the reading has a clock");
        note(
            &self.log,
            format!("a picture of {here}, standing {standing}"),
        );
        Ok(Picture {
            designs: vec![Shown {
                design: here.into(),
                name: here.into(),
                row: Some(0),
                belongs_to_nothing: false,
                read: Read::No("a stand-in".into()),
                stands: None,
            }],
        })
    }

    fn open_across(&self, finder: &dyn Finder<Open>, until: &Until) -> Option<OpenAcross> {
        assert!(until.by.is_some(), "the reading has a clock");
        finder.members()?;
        note(&self.log, "open across");
        Some(OpenAcross::default())
    }

    fn tied(&self, finder: &dyn Finder<Open>, here: &str, until: &Until) -> Option<Tied> {
        assert!(until.by.is_some(), "the reading has a clock");
        finder.members()?;
        note(&self.log, format!("tied, asked from {here}"));
        Some(Tied::default())
    }

    fn held_elsewhere(
        &self,
        _finder: &dyn Finder<Open>,
        here: &str,
        of: &str,
        written: &[Written],
        until: &Until,
    ) -> HeldElsewhere {
        assert!(until.by.is_some(), "the reading has a clock");
        note(
            &self.log,
            format!("what others than {of} hold, from {here}"),
        );
        let held = written.iter().map(|w| HeldIn {
            design: "dam".into(),
            called: "the dam".into(),
            alike: HeldAlike {
                written: w.id.clone(),
                node_id: "req:same".into(),
                node_type: "Requirement".into(),
                name: "The same".into(),
                status: None,
                close: 0.9,
            },
        });
        HeldElsewhere {
            held: held.collect(),
            not_read: Vec::new(),
        }
    }

    fn links_to_nothing(
        &self,
        design: &Open,
        _exports: &dyn Exports,
        argument: Argument<'_, '_>,
    ) -> Result<Option<String>, GraphError> {
        Ok(argument("links").map(|_| format!("{} pins none that holds it", design.id)))
    }

    fn mark(
        &self,
        member: &str,
        _view: &StandInReader,
        _passed: &BTreeSet<String>,
        reply: &mut Value,
    ) {
        mark_ids(member, reply);
    }

    fn mark_words(
        &self,
        member: &str,
        _view: &StandInReader,
        passed: &BTreeSet<String>,
        words: &str,
    ) -> String {
        let mut words = words.to_string();
        for id in passed {
            words = words.replace(id, &format!("{member}:{id}"));
        }
        words
    }
}

/// Every requirement id in a reply, under the design it came from.
fn mark_ids(member: &str, reply: &mut Value) {
    match reply {
        Value::String(text) if text.starts_with("req:") => *text = format!("{member}:{text}"),
        Value::Array(items) => items.iter_mut().for_each(|item| mark_ids(member, item)),
        Value::Object(map) => map.values_mut().for_each(|value| mark_ids(member, value)),
        _ => {}
    }
}

// ---- a call -----------------------------------------------------------------------------------------------------------

/// A connection on a person's own machine.
pub fn own_machine() -> Connection {
    Connection {
        way: WayOfRunning::OwnMachine,
        allows: Allows {
            open_files: true,
            reach_out: true,
            read_only: false,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        program_stale: Some(false),
        through_shell: false,
        working_folder: None,
        design_folder: None,
        export_note: None,
        serves_many: false,
        machine: "box".into(),
    }
}

/// A connection to a hosted program behind a gateway.
pub fn hosted() -> Connection {
    Connection {
        way: WayOfRunning::Hosted {
            gateway: Some("the gateway".into()),
        },
        allows: Allows {
            open_files: false,
            reach_out: false,
            read_only: false,
        },
        serves_many: true,
        ..own_machine()
    }
}

pub fn args(v: Value) -> Option<Map<String, Value>> {
    v.as_object().cloned()
}

pub type Answered = Result<CallToolResult, ErrorData>;

/// One call, and what it did.
pub fn call(
    program: &Program<Stands>,
    design: &Open,
    (name, arguments): (&str, Value),
    connection: &Connection,
    facts: &CallFacts<Open>,
) -> (Answered, Trace) {
    let (mut trace, counts) = (Trace::default(), Counts::default());
    let answer = match program.prepare_traced(
        name,
        args(arguments),
        connection,
        facts,
        &counts,
        &mut trace,
    ) {
        callpath::Stage::Ready(ready) => program.run_traced(design, ready, facts, &mut trace),
        callpath::Stage::Answered(answer) => answer,
    };
    (answer, trace)
}

/// The data of a reply that is no refusal.
pub fn data(answer: Answered) -> Value {
    let reply = answer.unwrap();
    assert_ne!(reply.is_error, Some(true), "{reply:?}");
    reply.structured_content.unwrap()
}

/// The words of a refusal, of either shape.
pub fn refused(answer: Answered) -> String {
    match answer {
        Err(why) => why.message.into_owned(),
        Ok(reply) => {
            assert_eq!(reply.is_error, Some(true), "{reply:?}");
            reply.content[0].as_text().unwrap().text.clone()
        }
    }
}

/// That another write held the design this long, in the words a design says it in.
fn busy(waited: Duration) -> GraphError {
    GraphError::Busy {
        waited,
        words: format!(
            "another write held the design for {} ms; nothing was written",
            waited.as_millis()
        ),
    }
}
