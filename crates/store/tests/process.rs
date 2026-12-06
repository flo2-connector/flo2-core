//! The checks that need a second process, RocksDB only:
//!
//! - interface 1, section 8: "a batch whose commit is cut off (the process is killed) leaves all of it or none of
//!   it";
//! - detailed design 1, section 8: "a second process's open fails as 'held by another process'".
//!
//! The second process is this test program run again on one ignored test, which does nothing unless the parent
//! names a folder for it.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::Duration;

use store::{
    Batch, Direction, Durability, KeyRange, KeySpace, OpenMode, Place, ReadBy, Store, StoreError,
    set_commit_durability,
};

const FOLDER: &str = "STORE_TEST_CHILD_FOLDER";
const DURABILITY: &str = "STORE_TEST_CHILD_DURABILITY";

/// Keys each batch writes, and the size of each value: a batch is about 400 KB, so a kill often lands inside one.
const KEYS_PER_BATCH: usize = 2000;
const VALUE_BYTES: usize = 200;

fn key_spaces() -> Vec<KeySpace> {
    vec![
        KeySpace::new("current", ReadBy::FixedPrefix(4)),
        KeySpace::new("meta", ReadBy::WholeKey),
    ]
}

fn place(folder: &Path) -> Place {
    Place::Folder(folder.join("store"))
}

/// Run one ignored test of this program in a second process, on `folder`.
fn second_process(test: &str, folder: &Path, durability: &str) -> Child {
    Command::new(std::env::current_exe().expect("this test program"))
        .args([
            "--exact",
            test,
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(FOLDER, folder)
        .env(DURABILITY, durability)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("a second process")
}

/// What marks a line the second process writes for the parent. The test harness may print on the same line before
/// it (`test name ... `), so the parent looks for the mark anywhere in a line.
const MARK: &str = "@@store-check: ";

/// The next line the second process wrote with this word first, and what follows the word.
fn next_said(
    lines: &mut impl Iterator<Item = std::io::Result<String>>,
    word: &str,
) -> Option<String> {
    lines.by_ref().map_while(Result::ok).find_map(|line| {
        line.split_once(&format!("{MARK}{word}"))
            .map(|(_, rest)| rest.trim().to_string())
    })
}

/// Write a marked line for the parent, and flush it before going on: the parent waits on it.
fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{MARK}{line}").expect("written");
    out.flush().expect("flushed");
}

fn value_of(commit: u64) -> Vec<u8> {
    format!("{commit:020}")
        .repeat(VALUE_BYTES / 20)
        .into_bytes()
}

/// The second process of the kill check: commit batch after batch until killed. Each batch deletes every key
/// under `cur/`, puts `KEYS_PER_BATCH` keys there whose values name the commit, and puts the commit number under
/// `meta`, so a part of a batch would show as a mix.
#[test]
#[ignore = "run by `a_batch_cut_off_by_killing_the_process_leaves_all_of_it_or_none`, in a second process"]
fn second_process_commits_until_killed() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return;
    };
    if std::env::var(DURABILITY).as_deref() == Ok("left") {
        set_commit_durability(Durability::LeftToSystem);
    }
    let store = Store::open(
        &place(Path::new(&folder)),
        &key_spaces(),
        OpenMode::OpenExisting,
    )
    .expect("opened");
    loop {
        let commit = store.last_commit_number().get() + 1;
        let mut batch = Batch::new();
        batch.delete_prefix("current", "cur/");
        for i in 0..KEYS_PER_BATCH {
            batch.put("current", format!("cur/{i:05}"), value_of(commit));
        }
        batch.put("meta", "commit", commit.to_be_bytes());
        let answered = store.commit(batch).expect("a commit");
        assert_eq!(answered.get(), commit);
        say(&format!("committed {commit}"));
    }
}

#[test]
fn a_batch_cut_off_by_killing_the_process_leaves_all_of_it_or_none() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    Store::open(&place(folder.path()), &key_spaces(), OpenMode::MakeNew)
        .unwrap()
        .close()
        .unwrap();
    let mut rounds = 0;
    for durability in ["forced", "left"] {
        for round in 0..3u64 {
            let mut child = second_process(
                "second_process_commits_until_killed",
                folder.path(),
                durability,
            );
            let stdout: ChildStdout = child.stdout.take().expect("its output");
            let mut lines = BufReader::new(stdout).lines();
            let mut seen = 0;
            for _ in 0..(3 + round * 2) {
                let said = next_said(&mut lines, "committed").expect("the second process commits");
                seen = said.parse::<u64>().expect("a commit number");
            }
            // Let it run on into the middle of some later batch, then kill it (SIGKILL on Unix).
            std::thread::sleep(Duration::from_millis(3 + round * 7));
            child.kill().expect("killed");
            child.wait().expect("ended");

            let store = Store::open(&place(folder.path()), &key_spaces(), OpenMode::OpenExisting)
                .expect("reopened");
            let commit = store.last_commit_number().get();
            assert!(
                commit >= seen,
                "{durability} {round}: commit {commit} was answered as {seen} before the kill"
            );
            let view = store.view().unwrap();
            assert_eq!(view.commit_number().get(), commit);
            assert_eq!(
                view.get("meta", b"commit").unwrap(),
                Some(commit.to_be_bytes().to_vec())
            );
            assert_eq!(
                view.count("current", b"cur/").unwrap(),
                KEYS_PER_BATCH as u64,
                "{durability} {round}"
            );
            let expected = value_of(commit);
            for pair in view
                .scan("current", KeyRange::prefix("cur/"), Direction::Forwards)
                .unwrap()
            {
                let (key, value) = pair.unwrap();
                assert_eq!(
                    value, expected,
                    "{durability} {round}: key {key:?} is from another commit than {commit}"
                );
            }
            drop(view);
            store.close().unwrap();
            rounds += 1;
        }
    }
    assert_eq!(rounds, 6);
}

/// The second process of the lock check: open the store, say so, and hold it until its input closes.
#[test]
#[ignore = "run by `a_second_process_open_fails_as_held_by_another_process`, in a second process"]
fn second_process_holds_the_store_open() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return;
    };
    let store = Store::open(
        &place(Path::new(&folder)),
        &key_spaces(),
        OpenMode::OpenExisting,
    )
    .expect("opened");
    say("open");
    let mut line = String::new();
    while std::io::stdin()
        .read_line(&mut line)
        .map(|read| read > 0)
        .unwrap_or(false)
    {}
    store.close().unwrap();
}

#[test]
fn a_second_process_open_fails_as_held_by_another_process() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let store = Store::open(&place(folder.path()), &key_spaces(), OpenMode::MakeNew).unwrap();
    let mut batch = Batch::new();
    batch.put("meta", "k", "v");
    store.commit(batch).unwrap();
    store.close().unwrap();

    let mut child = second_process(
        "second_process_holds_the_store_open",
        folder.path(),
        "forced",
    );
    let stdout = child.stdout.take().expect("its output");
    let mut lines = BufReader::new(stdout).lines();
    assert!(
        next_said(&mut lines, "open").is_some(),
        "the second process opened the store"
    );

    for mode in [OpenMode::OpenExisting, OpenMode::MakeNew] {
        let refused = Store::open(&place(folder.path()), &key_spaces(), mode).expect_err("held");
        match (mode, &refused) {
            (OpenMode::OpenExisting, StoreError::HeldByAnotherProcess { place }) => {
                assert!(place.ends_with("store"), "{place}");
            }
            // "Make new" is refused before RocksDB is asked: a store is there.
            (OpenMode::MakeNew, StoreError::PlaceMismatch { .. }) => {}
            _ => panic!("{mode:?}: {refused:?}"),
        }
    }
    // RocksDB's read-only open takes no lock, so it reads while the other process holds the store.
    let read_only =
        Store::open(&place(folder.path()), &key_spaces(), OpenMode::ReadOnly).expect("read-only");
    assert_eq!(
        read_only.view().unwrap().get("meta", b"k").unwrap(),
        Some(b"v".to_vec())
    );
    read_only.close().unwrap();

    drop(child.stdin.take());
    assert!(child.wait().expect("ended").success());
    Store::open(&place(folder.path()), &key_spaces(), OpenMode::OpenExisting)
        .expect("opened once the other process let go")
        .close()
        .unwrap();
}
