//! The copy of every design: which way each is copied, and that one that fails below is named and holds up no other.

use std::path::Path;

use tokio::sync::watch;

use super::stand_in::{Held, StandIn, held_at, put_at};
use super::{Folder, named};
use crate::backup::{Backup, CheckpointRun, Set, free_at};
use crate::designs::{Designs, Settings};

fn backup(
    below: &StandIn,
    folder: &Folder,
    read_only: bool,
) -> (Backup<StandIn>, watch::Sender<bool>) {
    let (tell, stop) = watch::channel(false);
    let root = folder.at("designs");
    let settings = Settings {
        read_only,
        max_open: 8,
        idle: None,
    };
    let backup = Backup {
        designs: Designs::new(below.clone(), root.clone(), settings),
        root,
        read_only,
        dir: Some(folder.at("copies")),
        free: |_: &Path| Ok(u64::MAX),
        stop,
    };
    (backup, tell)
}

async fn whole(backup: &Backup<StandIn>) -> (std::path::PathBuf, CheckpointRun) {
    match backup.one_set(backup.dir.as_deref().unwrap()).await {
        Ok(Set::Whole(at, run)) => (at, run),
        other => panic!("{other:?}"),
    }
}

/// Of the design `id`: whether it was copied, and why not.
fn of<'a>(run: &'a CheckpointRun, id: &str) -> (bool, &'a str) {
    let one = run.designs.iter().find(|one| one.graph_id == id).unwrap();
    (one.ok, one.error.as_deref().unwrap_or(""))
}

#[tokio::test(flavor = "multi_thread")]
async fn an_open_design_is_copied_as_it_is_and_a_closed_one_is_opened_for_it_and_closed() {
    let (below, folder) = (StandIn::default(), Folder::new("copies"));
    let [a, b, later] = ["a", "b", "later"].map(|n| folder.design(&below, &format!("designs/{n}")));
    let of_later = folder.store("designs/later");
    let version = Held {
        version: 2,
        ..held_at(&of_later).unwrap()
    };
    put_at(&of_later, &version);
    let before = below.opened_for_writing(&of_later);
    let (backup, _tell) = backup(&below, &folder, false);
    assert!(backup.at_start().contains("--checkpoint-dir"));
    drop(backup.designs.hold(&a).await.unwrap());
    let (at, run) = whole(&backup).await;
    assert_eq!((run.copied, run.failed), (3, 0), "{run:?}");
    for (name, id) in [("a", &a), ("b", &b), ("later", &later)] {
        let copy = at.join(name).join("graph");
        assert_eq!(&held_at(&copy).unwrap().graph_id, id);
        assert_eq!(&named(&copy), id);
        let one = run.designs.iter().find(|one| one.graph_id == *id).unwrap();
        assert_eq!((one.folder.as_str(), one.was_open), (name, name == "a"));
    }
    assert_eq!(
        below.opened_for_writing(&of_later),
        before,
        "one under a version not known is copied with no file of it changed"
    );
    assert_eq!(below.asked("copy_while_open"), 1);
    assert_eq!(below.asked("copy_store"), 2);
    assert!(below.is_open(&folder.store("designs/a")));
    assert!(!below.is_open(&folder.store("designs/b")));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_copy_that_fails_below_is_named_and_the_others_are_copied() {
    let (below, folder) = (StandIn::default(), Folder::new("copies-fail"));
    let [open, closed] = ["open", "closed"].map(|n| folder.design(&below, &format!("designs/{n}")));
    let (backup, _tell) = backup(&below, &folder, false);
    drop(backup.designs.hold(&open).await.unwrap());
    for (ask, fails, copied) in [
        ("copy_while_open", &open, &closed),
        ("open", &closed, &open),
        ("copy_store", &closed, &open),
        ("close", &closed, &open),
    ] {
        below.fail(ask, "the disk said no");
        let (at, run) = whole(&backup).await;
        below.mend(ask);
        let (ok, why) = of(&run, fails);
        assert!(!ok && why.contains("the disk said no"), "{ask}: {run:?}");
        assert!(of(&run, copied).0, "{ask}: {run:?}");
        let folder_of_it = if *fails == open { "open" } else { "closed" };
        assert!(!at.join(folder_of_it).exists(), "{ask} left a part of it");
        assert!(!below.is_open(&folder.store("designs/closed")), "{ask}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_ends_the_set_without_its_name_and_a_folder_with_no_room_is_not_written() {
    let (below, folder) = (StandIn::default(), Folder::new("copies-stop"));
    let id = folder.design(&below, "designs/one");
    let (mut backup, tell) = backup(&below, &folder, true);
    assert!(free_at(&folder.0).unwrap() > 1);
    backup.free = |_: &Path| Ok(1);
    let (_, run) = whole(&backup).await;
    let (ok, why) = of(&run, &id);
    assert!(!ok && why.contains("has 1 free"), "{why}");
    assert_eq!(below.asked("copy_store"), 0);
    tell.send_replace(true);
    let dir = backup.dir.clone().unwrap();
    assert!(matches!(backup.one_set(&dir).await, Ok(Set::Stopped)));
    let sets = std::fs::read_dir(&dir).unwrap();
    let names: Vec<String> = sets
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names.iter().filter(|n| n.ends_with(".partial")).count(), 1);
}
