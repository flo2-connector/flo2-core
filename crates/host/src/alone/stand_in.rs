//! The modules below `host`, made up: a store that is a folder with one file in it, a design that is what the file holds,
//! and a call path with seven tools. It counts and names what it is asked, fails an ask when a test tells it to, and
//! refuses to open a store twice, as the real one does.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use callpath::reply::refused_before_running;
use callpath::session::{CallFacts, Connection, Counts, Stop};
use callpath::{Joined, SkillOffer, Stage};
use hub::finder::Exported;
use hub::pins::{Pinned, Pins, ReadAt};
use hub::place::Says;
use rmcp::ErrorData;
use rmcp::model::{
    CallToolResult, ContentBlock, InitializeResult, ListToolsResult, ServerCapabilities, Tool,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use store::{Found, MemoryUse, OpenMode, Place, StoreError, StoreStats};

use crate::below::{Below, Design};

/// The one file of a store made up here.
const FILE: &str = "held.json";

/// The tools, and whether each writes. `import_graph` is the one name `host` itself knows, for `--import`.
const TOOLS: [(&str, bool); 7] = [
    ("read", false),
    ("write", true),
    ("import_graph", true),
    ("wait", false),
    ("find", false),
    ("who", false),
    ("loop_status", false),
];

/// What a design holds.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Held {
    pub graph_id: String,
    pub name: String,
    /// The version it is written under: over 1, `look_first` refuses it.
    pub version: u32,
    pub records: BTreeMap<String, String>,
    /// Each design it pins, with where its export is.
    pub pins: Vec<(String, String)>,
}

#[derive(Debug, Default)]
struct Shared {
    /// The stores open now, by place.
    open: Mutex<BTreeSet<PathBuf>>,
    /// Every open that may write, in order.
    for_writing: Mutex<Vec<PathBuf>>,
    /// The most stores open at one time.
    most_open: AtomicUsize,
    /// Every ask, in order.
    asks: Mutex<Vec<&'static str>>,
    /// The asks that fail, and with what words.
    fails: Mutex<BTreeMap<&'static str, String>>,
    /// How long an open takes.
    opening_takes: Mutex<Duration>,
    /// How long a close takes.
    closing_takes: Mutex<Duration>,
    /// The calls of `wait` that have begun.
    waiting: AtomicUsize,
    memory: AtomicUsize,
    /// The skills served, when not the one it starts with.
    skills: Mutex<Option<Vec<SkillOffer>>>,
}

fn the_skill(summary: &'static str) -> SkillOffer {
    SkillOffer {
        name: "gate",
        description: "Use when: a gate \"sticks\".",
        summary,
        commands: vec!["req"],
    }
}

/// The modules below, made up. A copy is the same ones.
#[derive(Debug, Clone, Default)]
pub struct StandIn(Arc<Shared>);

impl StandIn {
    /// Make every later ask of this name fail with `why`.
    pub fn fail(&self, ask: &'static str, why: &str) {
        self.0.fails.lock().unwrap().insert(ask, why.to_string());
    }

    /// Let asks of this name go through again.
    pub fn mend(&self, ask: &str) {
        self.0.fails.lock().unwrap().remove(ask);
    }

    /// Make every later open take this long.
    pub fn opening_takes(&self, long: Duration) {
        *self.0.opening_takes.lock().unwrap() = long;
    }

    /// Make every later close take this long, as a slow disk does.
    pub fn closing_takes(&self, long: Duration) {
        *self.0.closing_takes.lock().unwrap() = long;
    }

    /// Serve the one skill with this summary.
    pub fn says_of_its_skill(&self, summary: &'static str) {
        *self.0.skills.lock().unwrap() = Some(vec![the_skill(summary)]);
    }

    /// Serve no skill.
    pub fn serves_no_skill(&self) {
        *self.0.skills.lock().unwrap() = Some(Vec::new());
    }

    /// How many asks of this name there were.
    pub fn asked(&self, ask: &str) -> usize {
        let asks = self.0.asks.lock().unwrap();
        asks.iter().filter(|a| **a == ask).count()
    }

    /// Whether the store at `place` is open.
    pub fn is_open(&self, place: &Path) -> bool {
        self.0.open.lock().unwrap().contains(place)
    }

    /// How often the store at `place` was opened so that it may be written, which changes a real store's files.
    pub fn opened_for_writing(&self, place: &Path) -> usize {
        let opens = self.0.for_writing.lock().unwrap();
        opens.iter().filter(|at| *at == place).count()
    }

    /// The most stores that were open at one time.
    pub fn most_open(&self) -> usize {
        self.0.most_open.load(Ordering::SeqCst)
    }

    /// The calls of `wait` that have begun.
    pub fn waiting(&self) -> usize {
        self.0.waiting.load(Ordering::SeqCst)
    }

    fn ask(&self, ask: &'static str) -> Result<(), String> {
        self.0.asks.lock().unwrap().push(ask);
        match self.0.fails.lock().unwrap().get(ask) {
            Some(why) => Err(why.clone()),
            None => Ok(()),
        }
    }

    fn ask_store(&self, ask: &'static str) -> Result<(), StoreError> {
        self.ask(ask)
            .map_err(|message| StoreError::Storage { message })
    }
}

/// What the store at `place` holds; `None` when there is none.
pub fn held_at(place: &Path) -> Option<Held> {
    let text = std::fs::read_to_string(place.join(FILE)).ok()?;
    Some(serde_json::from_str(&text).expect("a store made up here"))
}

/// Make the store at `place` hold this, as another program would have written it.
pub fn put_at(place: &Path, held: &Held) {
    std::fs::create_dir_all(place).unwrap();
    std::fs::write(place.join(FILE), json!(held).to_string()).unwrap();
}

/// An open store. Dropped, it is let go, as a real one is.
#[derive(Debug)]
pub struct Store {
    below: StandIn,
    /// Its folder; `None` in memory.
    place: Option<PathBuf>,
    held: Option<Held>,
}

impl Drop for Store {
    fn drop(&mut self) {
        if let Some(place) = &self.place {
            self.below.0.open.lock().unwrap().remove(place);
        }
    }
}

/// An open design.
#[derive(Debug)]
pub struct Whole {
    store: Store,
    held: Mutex<Held>,
}

impl Whole {
    fn change(&self, change: impl FnOnce(&mut Held)) {
        let mut held = self.held.lock().unwrap();
        change(&mut held);
        if let Some(place) = &self.store.place {
            put_at(place, &held);
        }
    }
}

impl Design for Whole {
    fn id(&self) -> String {
        self.held.lock().unwrap().graph_id.clone()
    }

    fn name(&self) -> String {
        self.held.lock().unwrap().name.clone()
    }

    fn pins(&self) -> Result<Pins, String> {
        self.store.below.ask("pins")?;
        let pinned = self.held.lock().unwrap().pins.clone().into_iter();
        Ok(Pins {
            here: self.id(),
            pinned: pinned
                .map(|(design, export)| Pinned {
                    name: format!("the pin of {design}"),
                    dependency: format!("dep:{design}"),
                    read_at: ReadAt {
                        export: Some(export),
                        address: None,
                    },
                    design,
                })
                .collect(),
        })
    }

    /// Every design it pins is one it uses.
    fn says_of_others(&self, id: &str) -> Result<Says, String> {
        self.store.below.ask("says_of_others")?;
        let held = self.held.lock().unwrap();
        Ok(Says {
            design: id.to_string(),
            name: held.name.clone(),
            uses: held.pins.iter().map(|(design, _)| design.clone()).collect(),
            ..Says::default()
        })
    }

    fn stats(&self) -> StoreStats {
        StoreStats {
            views_held: 2,
            oldest_view_age: Some(Duration::from_secs(3)),
            values_copied_out: 0,
            keys_passed_over: 0,
        }
    }

    fn copy_while_open(&self, into: &Path) -> Result<(), String> {
        self.store.below.ask("copy_while_open")?;
        put_at(into, &self.held.lock().unwrap());
        Ok(())
    }
}

/// A call that is ready for a design.
#[derive(Debug)]
pub struct Ready {
    tool: String,
    args: Map<String, Value>,
}

/// An export: what a design holds.
#[derive(Debug)]
pub struct Export(Held);

impl Below for StandIn {
    type Store = Store;
    type Design = Whole;
    type Ready = Ready;
    type Export = Export;
    type ExportFiles = Held;

    fn look_first(&self, place: &Place) -> Result<(), String> {
        self.ask("look_first")?;
        let Place::Folder(place) = place else {
            return Ok(());
        };
        match held_at(place) {
            Some(held) if held.version > 1 => {
                Err(format!("it is written under version {}", held.version))
            }
            _ => Ok(()),
        }
    }

    fn open(&self, place: &Place, mode: OpenMode) -> Result<Store, StoreError> {
        self.ask_store("open")?;
        std::thread::sleep(*self.0.opening_takes.lock().unwrap());
        let Place::Folder(folder) = place else {
            return Ok(Store {
                below: self.clone(),
                place: None,
                held: None,
            });
        };
        let held = held_at(folder);
        let mismatch = |asked, found| StoreError::PlaceMismatch {
            place: folder.display().to_string(),
            asked,
            found,
        };
        match (mode, &held) {
            (OpenMode::MakeNew, Some(_)) => return Err(mismatch("make new", Found::AStore)),
            (OpenMode::OpenExisting | OpenMode::ReadOnly, None) => {
                return Err(mismatch("open what is there", Found::NoStore));
            }
            _ => {}
        }
        let mut open = self.0.open.lock().unwrap();
        if !open.insert(folder.clone()) {
            return Err(StoreError::HeldByAnotherProcess {
                place: folder.display().to_string(),
            });
        }
        if mode != OpenMode::ReadOnly {
            self.0.for_writing.lock().unwrap().push(folder.clone());
        }
        self.0.most_open.fetch_max(open.len(), Ordering::SeqCst);
        Ok(Store {
            below: self.clone(),
            place: Some(folder.clone()),
            held,
        })
    }

    fn never_written(&self, store: &Store) -> bool {
        store.held.as_ref().is_none_or(|h| h.graph_id.is_empty())
    }

    fn copy_store(&self, store: &Store, into: &Path) -> Result<(), StoreError> {
        self.ask_store("copy_store")?;
        put_at(into, &store.held.clone().unwrap_or_default());
        Ok(())
    }

    fn close(&self, store: Store) -> Result<(), StoreError> {
        let long = *self.0.closing_takes.lock().unwrap();
        std::thread::sleep(long);
        drop(store);
        self.ask_store("close")
    }

    fn set_memory_limit(&self, bytes: usize) -> Result<(), StoreError> {
        self.ask_store("set_memory_limit")?;
        self.0.memory.store(bytes, Ordering::SeqCst);
        Ok(())
    }

    fn memory_in_use(&self) -> MemoryUse {
        MemoryUse {
            in_use: 5 * 1024 * 1024,
            limit: self.0.memory.load(Ordering::SeqCst),
        }
    }

    fn put_together(
        &self,
        _place: &Place,
        store: Store,
        new: Option<(String, String)>,
    ) -> Result<Whole, String> {
        self.ask("put_together")?;
        let held = match (new, &store.held) {
            (Some((graph_id, name)), _) => Held {
                graph_id,
                name,
                version: 1,
                ..Held::default()
            },
            (None, Some(held)) => held.clone(),
            (None, None) => return Err("the store holds no design".to_string()),
        };
        let design = Whole {
            store,
            held: Mutex::new(held),
        };
        design.change(|_| {});
        Ok(design)
    }

    fn take_apart(&self, design: Whole) -> Result<Store, String> {
        self.ask("take_apart").map(|()| design.store)
    }

    fn read_export(&self, text: &str) -> Result<Export, String> {
        self.ask("read_export")?;
        serde_json::from_str(text)
            .map(Export)
            .map_err(|e| e.to_string())
    }

    fn name_export(&self, files: &mut Held, stamp: &[u8]) -> Result<(), String> {
        *files = serde_json::from_slice(stamp).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn add_to_export(&self, files: &mut Held, place: &str, content: &[u8]) -> Result<(), String> {
        let text: String = serde_json::from_slice(content).map_err(|e| format!("{place}: {e}"))?;
        files.records.insert(place.to_string(), text);
        Ok(())
    }

    fn export_of(&self, files: Held) -> Result<Export, String> {
        self.ask("export_of").map(|()| Export(files))
    }

    /// One value a file: the side that left it as it was gives way, and two that both changed it are asked.
    fn join_exports(
        &self,
        [base, ours, theirs]: [&str; 3],
        decided: &[(String, String)],
    ) -> Result<Joined, String> {
        self.ask("join_exports")?;
        let answer = decided.iter().find(|(id, _)| id == "merge:1");
        let text = match answer.map(|(_, side)| side.as_str()) {
            Some("theirs") => theirs,
            Some(_) => ours,
            None if ours == base => theirs,
            None if theirs == base => ours,
            None => {
                return Ok(Joined {
                    conflicts: vec![("merge:1".to_string(), "Which?".to_string())],
                    ..Joined::default()
                });
            }
        };
        Ok(Joined {
            text: Some(text.to_string()),
            taken: 1,
            ..Joined::default()
        })
    }

    fn says(&self, export: &Export) -> Exported {
        Exported {
            graph_id: export.0.graph_id.clone(),
            content_hash: json!(export.0).to_string(),
            ids: export.0.records.keys().cloned().collect(),
            ..Exported::default()
        }
    }

    fn put_into(&self, export: &Export, design: &Whole, stop: &Stop) -> Result<(), String> {
        self.ask("put_into")?;
        if stop.is_raised() {
            return Err("the import was stopped".to_string());
        }
        design.change(|held| held.clone_from(&export.0));
        Ok(())
    }

    /// One skill, with one command, whose summary a test may set.
    fn skills(&self) -> Vec<SkillOffer> {
        let set = self.0.skills.lock().unwrap().clone();
        set.unwrap_or_else(|| vec![the_skill("Frees a gate.")])
    }

    fn opening(&self, connection: &Connection) -> InitializeResult {
        InitializeResult::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(format!("for reading only: {}", connection.allows.read_only))
    }

    fn list_tools(&self) -> ListToolsResult {
        let tools = TOOLS.map(|(name, _)| Tool::new(name, "made up", Arc::new(Map::new())));
        ListToolsResult::with_all_items(tools.to_vec())
    }

    fn list_tools_on_a_hub(&self) -> ListToolsResult {
        let of_a_hub = Tool::new("on_a_hub", "made up", Arc::new(Map::new()));
        ListToolsResult::with_all_items(vec![of_a_hub])
    }

    fn writes(&self, name: &str) -> Option<bool> {
        let found = TOOLS.iter().find(|(tool, _)| *tool == name);
        found.map(|(_, writes)| *writes)
    }

    fn not_served(&self, name: &str) -> String {
        format!("no tool here is called {name}")
    }

    fn where_to_look(&self) -> String {
        ". Look at the list.".to_string()
    }

    fn prepare(
        &self,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts<Whole>,
        counts: &Counts,
    ) -> Stage<Ready> {
        let Some(writes) = self.writes(name) else {
            let refused = ErrorData::invalid_params(self.not_served(name), None);
            return Stage::Answered(Err(refused));
        };
        counts.count(facts.seat.as_deref(), writes);
        let args = args.unwrap_or_default();
        if args.contains_key("typo") {
            let words = "no argument is called typo".to_string();
            return Stage::Answered(Ok(refused_before_running(words)));
        }
        if writes && connection.allows.read_only {
            let words = "this connection is for reading only".to_string();
            return Stage::Answered(Ok(refused_before_running(words)));
        }
        Stage::Ready(Box::new(Ready {
            tool: name.to_string(),
            args,
        }))
    }

    fn ready_writes(&self, ready: &Ready) -> bool {
        self.writes(&ready.tool) == Some(true)
    }

    fn run(
        &self,
        design: &Whole,
        ready: Box<Ready>,
        facts: &CallFacts<Whole>,
    ) -> Result<CallToolResult, ErrorData> {
        let said = |name: &str| ready.args.get(name).and_then(Value::as_str).unwrap_or("");
        let not = |words: &str| CallToolResult::error(vec![ContentBlock::text(words)]);
        let answer = match ready.tool.as_str() {
            "read" => {
                let text = design
                    .held
                    .lock()
                    .unwrap()
                    .records
                    .get(said("key"))
                    .cloned();
                match text {
                    Some(text) => json!({"id": design.id(), "text": text}),
                    None => return Ok(not("there is no such record")),
                }
            }
            // What a test put there for it.
            "loop_status" => {
                let held = design.held.lock().unwrap();
                let status = held.records.get("loop_status").map(String::as_str);
                serde_json::from_str(status.unwrap_or("{}")).unwrap()
            }
            "write" => {
                if said("text").is_empty() {
                    return Err(ErrorData::invalid_params("a record says something", None));
                }
                let (key, text) = (said("key").to_string(), said("text").to_string());
                design.change(|held| drop(held.records.insert(key, text)));
                json!({"id": design.id()})
            }
            "import_graph" => {
                let text = match ready.args.get("document") {
                    Some(document) => document.to_string(),
                    None => std::fs::read_to_string(said("path"))
                        .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?,
                };
                let export = self
                    .read_export(&text)
                    .map_err(|e| ErrorData::invalid_params(e, None))?;
                let nodes = export.0.records.len();
                design.change(|held| held.clone_from(&export.0));
                json!({"adopted_identity": design.name(), "nodes_written": nodes, "edges_written": 0})
            }
            "wait" => {
                self.0.waiting.fetch_add(1, Ordering::SeqCst);
                let until = Instant::now() + Duration::from_secs(20);
                while !facts.stop.is_raised() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(5));
                }
                json!({"stopped": facts.stop.is_raised()})
            }
            "find" => match facts.finder.find(said("design"), None) {
                Ok(found) => json!({"found": found.design().id()}),
                Err(why) => return Ok(not(why.words())),
            },
            _ => json!({
                "for": facts.writes_for.id,
                "seat": facts.seat,
                "members": facts.finder.members().map(|m| m.readable),
                "no_hub": facts.hub_not_served.is_some(),
            }),
        };
        Ok(CallToolResult::structured(answer))
    }
}
