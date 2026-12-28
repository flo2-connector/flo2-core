//! What `search` does when the design it follows fails, forgets or is gone, on the stand-ins `graph` and `views` ship:
//! asking for the lists fails, a record or a type cannot be read, a list is no longer kept, the counts are not what
//! the index holds, a take-in panics, the design is let go. A design in memory whose store does not fail can be asked
//! for few of these, so most were not tested through [`Search`] before 2026-12-23.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::{DESIGN_ID, OpenGate, definitions, ids, req, searched, wait_until};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{
    Bell, CommitNumber, CommitView, FollowerId, GraphError, Place, Properties, ReadKind,
    Reader as _, Reason, StopSignal, TellsFollowers,
};
use search::{BatchRecord, IndexPlace, Search, SearchError, SearchResult, Why};
use views::stand_in::StandInResults;
use views::{Derived, ViewsError};

const WORDS: &str = "the disk failed under the design";

fn storage() -> GraphError {
    GraphError::Storage(WORDS.to_string())
}

/// A design at commit 1 that holds `req:pump`, linked to `req:pipe`, and its index in memory, with the worker held
/// back: what is taken in is taken in by an ask.
fn followed() -> (StandInDesign, Search) {
    let holding = searched(StandInReader::new())
        .with_record("Requirement", "req:pump", req("Pump", "The pump starts."))
        .with_record(
            "Requirement",
            "req:pipe",
            req("Pipe", "The pipe holds water."),
        )
        .with_link("DEPENDS_ON", "req:pump", "req:pipe", Properties::new());
    let design = StandInDesign::new(DESIGN_ID, holding);
    let search = attached(&design, StandInResults::new());
    search.hold(true);
    (design, search)
}

fn attached(design: &StandInDesign, results: StandInResults) -> Search {
    Search::attach(design, definitions(), &IndexPlace::Memory, results).expect("attached")
}

fn write(design: &StandInDesign, id: &str, statement: &str) {
    design.commit(|d| d.with_record("Requirement", id, req(id, statement)));
}

fn asked(
    design: &StandInDesign,
    search: &Search,
    words: &str,
) -> Result<SearchResult, SearchError> {
    search.search(&*design.view(), words, None, 10, None)
}

fn whys(found: &SearchResult) -> Vec<Why> {
    found.rebuilt.iter().map(|r| r.why.clone()).collect()
}

#[test]
fn a_design_that_cannot_give_its_lists_fails_the_ask_and_the_next_replays_them_with_no_rebuild() {
    let (design, search) = followed();
    assert_eq!(whys(&asked(&design, &search, "pump").unwrap()), [Why::New]);
    write(&design, "req:valve", "The valve closes.");
    design.fail_lists(WORDS);
    let failed = asked(&design, &search, "valve").unwrap_err();
    assert_eq!(failed, SearchError::Read(storage()));
    assert_eq!(failed.to_string(), WORDS);
    // The near-match ask and the wait catch up by the same path. The index stands where it stood, trusted.
    let alike = search.read_alike(&*design.view(), "a valve", 5, &[]);
    assert_eq!(alike, Err(SearchError::Read(storage())));
    assert_eq!(search.wait_confirmed(), Err(SearchError::Read(storage())));
    assert_eq!(search.at(), Some(CommitNumber::new(1)));
    assert_eq!(design.confirmed("search"), Some(CommitNumber::new(1)));

    design.mend();
    let found = asked(&design, &search, "valve").unwrap();
    assert_eq!(ids(&found), ["req:valve"]);
    assert!(found.rebuilt.is_empty(), "{:?}", found.rebuilt);
    assert_eq!((search.rebuilds(), search.index_commits()), (1, 2));
    assert_eq!(search.wait_confirmed(), Ok(CommitNumber::new(2)));
    assert_eq!(design.confirmed("search"), Some(CommitNumber::new(2)));
}

#[test]
fn a_record_that_cannot_be_read_while_a_list_is_taken_in_leaves_the_index_as_it_was() {
    let (design, search) = followed();
    asked(&design, &search, "pump").unwrap();
    write(&design, "req:valve", "The valve closes.");
    design.fail(ReadKind::Record, Some("Requirement"), WORDS);
    assert_eq!(
        asked(&design, &search, "valve"),
        Err(SearchError::Read(storage()))
    );
    assert_eq!(
        (search.at(), search.index_commits()),
        (Some(CommitNumber::new(1)), 1)
    );
    design.mend();
    let found = asked(&design, &search, "valve").unwrap();
    assert_eq!(
        (ids(&found), found.rebuilt.len()),
        (vec!["req:valve".to_string()], 0)
    );
}

#[test]
fn a_rebuild_whose_reading_fails_keeps_nothing_and_the_next_ask_builds_it_and_says_so_once() {
    let (design, search) = followed();
    design.fail(ReadKind::RecordsOfType, Some("Requirement"), WORDS);
    for _ in 0..2 {
        assert_eq!(
            asked(&design, &search, "pump"),
            Err(SearchError::Read(storage()))
        );
        assert_eq!(
            (search.at(), search.rebuilds(), search.index_commits()),
            (None, 0, 0)
        );
    }
    assert_eq!(design.confirmed("search"), None);
    design.mend();
    let found = asked(&design, &search, "pump").unwrap();
    assert_eq!(
        (ids(&found), whys(&found)),
        (vec!["req:pump".to_string()], vec![Why::New])
    );
    assert_eq!(found.rebuilt[0].records, 2);
    assert!(asked(&design, &search, "pump").unwrap().rebuilt.is_empty());
}

#[test]
fn a_list_no_longer_kept_or_handed_on_as_everything_has_the_index_built_again() {
    let (design, search) = followed();
    asked(&design, &search, "pump").unwrap();
    write(&design, "req:valve", "The valve closes.");
    write(&design, "req:alarm", "The alarm sounds.");
    design.forget_lists_through(CommitNumber::new(2));
    let found = asked(&design, &search, "valve").unwrap();
    assert_eq!(
        (ids(&found), whys(&found)),
        (vec!["req:valve".to_string()], vec![Why::ListsNotKept])
    );
    assert_eq!(found.rebuilt[0].at, CommitNumber::new(3));

    design.commit_with_no_list(|d| {
        d.with_record("Requirement", "req:door", req("Door", "The door opens."))
            .without_record("Requirement", "req:valve")
    });
    let found = asked(&design, &search, "door").unwrap();
    assert_eq!(
        (ids(&found), whys(&found)),
        (vec!["req:door".to_string()], vec![Why::ListsNotKept])
    );
    assert!(asked(&design, &search, "valve").unwrap().hits.is_empty());
    assert_eq!(search.rebuilds(), 3);
}

/// The counts an empty search compares are `views`', whatever the design holds; and they, or a hit's links, failing
/// fails the search in `views`' own words.
#[test]
fn what_views_answers_decides_an_empty_search_and_what_it_cannot_answer_fails_the_ask() {
    let (design, _) = followed();
    let search = attached(&design.reopened(), StandInResults::new());
    drop(search);
    let design = design.reopened();
    let given = StandInResults::new().with_records("Requirement", 40);
    let search = attached(&design, given);
    let found = asked(&design, &search, "zulu").unwrap();
    assert!(found.hits.is_empty());
    let differed = Why::CountsDiffered {
        indexed: 2,
        searchable: 40,
    };
    assert_eq!(whys(&found), [Why::New, differed]);

    let (design, search) = followed();
    asked(&design, &search, "pump").unwrap();
    design.fail(ReadKind::CountRecords, None, WORDS);
    assert_eq!(
        asked(&design, &search, "zulu"),
        Err(SearchError::Views(ViewsError::NotBuilt {
            result: Derived::Counts,
            failure: storage(),
        }))
    );
    design.fail(ReadKind::LinksOut, Some("DEPENDS_ON"), WORDS);
    let failed = asked(&design, &search, "pump").unwrap_err();
    assert_eq!(failed, SearchError::Views(ViewsError::Read(storage())));
    assert!(failed.to_string().ends_with(WORDS));
    design.mend();
    let found = asked(&design, &search, "pump").unwrap();
    assert_eq!(found.hits[0].linked[0].other(), "req:pipe");
}

/// A commit whose list has no entry (only a record's times changed) is taken in like any other: the index confirms it,
/// and reads no record for it.
#[test]
fn a_commit_that_names_no_record_is_taken_in_and_confirmed() {
    let (design, search) = followed();
    asked(&design, &search, "pump").unwrap();
    let mut times = design
        .view()
        .stamps("Requirement", "req:pump")
        .unwrap()
        .unwrap();
    times.answered = Some("2026-12-23T09:00:00.000000Z".into());
    let receipt = design.commit(|d| d.with_stamps("Requirement", "req:pump", times));
    assert!(receipt.committed && receipt.changes.is_empty());
    let read = design.counter().get(ReadKind::Record);
    assert_eq!(search.wait_confirmed(), Ok(CommitNumber::new(2)));
    assert_eq!(design.counter().get(ReadKind::Record), read);
    assert_eq!((search.rebuilds(), search.index_commits()), (1, 2));
}

/// A rebuild whose call runs past its time after the last record is read, and before the index commits, keeps nothing
/// either: stopped at the gate, told to stop, and let on.
#[test]
fn a_rebuild_stopped_after_its_reading_commits_nothing() {
    let (design, search) = followed();
    let (stop, view) = (StopSignal::new(), design.view());
    search.gate(true);
    std::thread::scope(|scope| {
        let opened_again = OpenGate(&search);
        let ask = scope.spawn(|| search.search(&*view, "pump", None, 10, Some(&stop)));
        wait_until("the rebuild at the gate", || search.at_the_gate() == 1);
        stop.raise();
        drop(opened_again);
        let answered = ask.join().expect("the ask ends");
        assert_eq!(answered, Err(SearchError::Read(GraphError::Stopped)));
    });
    assert_eq!((search.rebuilds(), search.index_commits()), (0, 0));
    assert_eq!(whys(&asked(&design, &search, "pump").unwrap()), [Why::New]);
}

/// With nobody holding it back, the worker takes a commit in by itself: the design rings, and the index confirms.
#[test]
fn the_bell_has_the_worker_take_a_commit_in_with_nobody_asking() {
    let (design, search) = followed();
    asked(&design, &search, "pump").unwrap();
    search.hold(false);
    write(&design, "req:valve", "The valve closes.");
    wait_until("the worker took the list in", || {
        search.at() == Some(CommitNumber::new(2))
    });
    assert_eq!(design.confirmed("search"), Some(CommitNumber::new(2)));
    assert_eq!(search.rebuilds(), 1);
}

/// A design whose view cannot be had while it is told to panic.
#[derive(Clone)]
struct Panics {
    design: StandInDesign,
    now: Arc<AtomicBool>,
}

impl TellsFollowers for Panics {
    fn design_id(&self) -> String {
        self.design.design_id()
    }

    fn register_follower(&self, name: &str, bell: Bell) -> Result<FollowerId, GraphError> {
        self.design.register_follower(name, bell)
    }

    fn newest(&self) -> Arc<dyn CommitView> {
        assert!(!self.now.load(Ordering::SeqCst), "told to panic");
        self.design.newest()
    }

    fn confirm(&self, follower: FollowerId, through: CommitNumber) {
        self.design.confirm(follower, through);
    }
}

/// A take-in that panics on the worker's thread ends neither the worker nor the design: the index is marked, and the
/// next ask builds it again and says what happened.
#[test]
fn a_take_in_that_panics_has_the_index_built_again_by_the_next_ask() {
    let design = Panics {
        design: StandInDesign::new(DESIGN_ID, searched(StandInReader::new())),
        now: Arc::default(),
    };
    let results = StandInResults::new();
    let search = Search::attach(&design, definitions(), &IndexPlace::Memory, results).unwrap();
    write(&design.design, "req:pump", "The pump starts.");
    search.wait_confirmed().unwrap();
    design.now.store(true, Ordering::SeqCst);
    write(&design.design, "req:valve", "The valve closes.");
    wait_until("the worker panicked", || search.at().is_none());
    design.now.store(false, Ordering::SeqCst);
    let found = asked(&design.design, &search, "valve").unwrap();
    assert_eq!(ids(&found), ["req:valve"]);
    let why = found.rebuilt.last().expect("built again").why.to_string();
    assert!(why.ends_with("it panicked: told to panic"), "{why}");
}

#[test]
fn a_design_let_go_answers_closed_and_one_already_put_together_is_refused() {
    let (design, search) = followed();
    asked(&design, &search, "pump").unwrap();
    // A batch's own record is scored beside the committed ones; it reads as the pump does, and comes after it.
    let own = BatchRecord {
        record_type: "Requirement".into(),
        id: "req:new".into(),
        values: vec!["Pump".into(), "The pump stops.".into()],
    };
    let alike = search
        .read_alike(&*design.view(), "pump", 5, &[own])
        .unwrap()
        .alike;
    let named: Vec<(&str, bool)> = alike
        .iter()
        .map(|a| (a.id.as_str(), a.from_batch))
        .collect();
    assert_eq!(named, [("req:pump", false), ("req:new", true)]);

    write(&design, "req:valve", "The valve closes.");
    search.let_go();
    assert_eq!(asked(&design, &search, "valve"), Err(SearchError::Closed));
    assert_eq!(search.wait_confirmed(), Err(SearchError::Closed));
    let alike = search.read_alike(&*design.view(), "valve", 5, &[]);
    assert_eq!(alike, Err(SearchError::Closed));

    let late = Search::attach(
        &design,
        definitions(),
        &IndexPlace::Memory,
        StandInResults::new(),
    );
    let Err(SearchError::Read(late)) = late else {
        panic!("registered after the design was put together");
    };
    assert_eq!(
        late.reason(),
        Some(&Reason::RegisteredTooLate {
            what: "the follower `search`".into()
        })
    );
}

#[test]
fn the_index_of_a_design_is_kept_beside_its_store_or_in_memory_with_it() {
    assert_eq!(IndexPlace::beside(&Place::Memory), IndexPlace::Memory);
    assert_eq!(
        IndexPlace::beside(&Place::Folder(".flo2/graph".into())),
        IndexPlace::Folder(".flo2/graph.search".into())
    );
    let (design, _search) = followed();
    assert_eq!(design.view().commit_number(), CommitNumber::new(1));
}
