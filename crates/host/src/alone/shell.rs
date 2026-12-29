//! One call and one import from the shell, and how the program starts: the ending each comes to.

use std::path::Path;
use std::process::ExitCode;

use serde_json::json;

use super::stand_in::{Held, StandIn, held_at};
use super::{Folder, named};
use crate::command::Command;
use crate::local::Making;
use crate::making::{place_key, store_real_path};
use crate::merging;
use crate::shell::{Design, Ending, import, run};

fn at(place: &Path) -> Design<'_> {
    Design {
        place,
        making: Making::AtFirstWrite,
        read_only: false,
    }
}

#[test]
fn a_call_ends_as_its_answer_says_and_lets_the_design_go() {
    let (below, folder) = (StandIn::default(), Folder::new("shell"));
    let place = folder.store("one");
    let ends = |tool: &str, given: Option<&str>| run(&below, at(&place), tool, given);
    assert_eq!(ends("nothing", None), Ending::Refused);
    assert_eq!(ends("read", Some("[]")), Ending::Refused);
    assert_eq!(below.asked("open"), 0, "refused before a store was opened");
    assert_eq!(ends("read", Some(r#"{"key": "a"}"#)), Ending::ErrorReply);
    assert!(!place.exists(), "a read makes no design");
    let write = r#"{"key": "a", "text": "It opens."}"#;
    assert_eq!(ends("write", Some(write)), Ending::Reply);
    assert_eq!(ends("read", Some(r#"{"key": "a"}"#)), Ending::Reply);
    assert_eq!(ends("write", Some(r#"{"key": "a"}"#)), Ending::Refused);
    assert!(!below.is_open(&place));
    below.fail("open", "the disk said no");
    assert_eq!(ends("read", None), Ending::Refused);
}

#[test]
fn an_import_makes_the_design_of_the_file_and_one_that_fails_is_refused() {
    let (below, folder) = (StandIn::default(), Folder::new("shell-import"));
    let (place, file) = (folder.store("one"), folder.at("export.json"));
    let export = Held {
        graph_id: "bbbbbbbbbbbbbbbb".to_string(),
        records: [("a".to_string(), "It opens.".to_string())].into(),
        ..Held::default()
    };
    std::fs::write(&file, json!(export).to_string()).unwrap();
    let file = file.to_str().unwrap();
    assert_eq!(import(&below, at(&place), file, false), Ending::Reply);
    assert_eq!(named(&place), "bbbbbbbbbbbbbbbb");
    assert_eq!(held_at(&place).unwrap().records, export.records);
    let missing = folder.at("nothing.json");
    let ends = import(&below, at(&place), missing.to_str().unwrap(), true);
    assert_eq!(ends, Ending::Refused);
}

/// The program from its command line on, up to the way it runs.
#[test]
fn the_program_makes_the_modules_below_once_and_says_when_it_cannot() {
    let (below, folder) = (StandIn::default(), Folder::new("program"));
    let place = folder.store("one");
    let start = |line: &[&str]| {
        let line = [&["flo2-core"], line].concat();
        crate::run(&Command::read_from(line).unwrap(), || Ok(below.clone()))
    };
    let place = place.to_str().unwrap();
    let write = r#"{"key": "a", "text": "It opens."}"#;
    let shell = ["--graph-path", place, "--call", "write", "--args", write];
    assert_eq!(start(&shell), ExitCode::SUCCESS);
    let reading = [&shell[..], &["--read-only"]].concat();
    assert_eq!(start(&reading), ExitCode::from(2));
    assert!(held_at(Path::new(place)).is_some());

    let command = Command::read_from([&["flo2-core"], &shell[..]].concat()).unwrap();
    let none = crate::run(&command, || Err::<StandIn, _>("no list".to_string()));
    assert_eq!(none, ExitCode::FAILURE);

    // Hosted, the memory is set before anything is opened, and a program that cannot set it serves nothing.
    below.fail("set_memory_limit", "a store is open");
    let root = folder.0.to_str().unwrap();
    let hosted = ["--registry-root", root, "--http", "127.0.0.1:0"];
    assert_eq!(start(&hosted), ExitCode::FAILURE);
    assert_eq!(below.asked("set_memory_limit"), 1);
}

/// One design has one place however it is named, by which its holder is met, and another design has another.
#[cfg(unix)]
#[test]
fn a_store_has_one_place_by_whatever_link_it_is_named() {
    let folder = Folder::new("places");
    std::fs::create_dir_all(folder.at("real")).unwrap();
    std::os::unix::fs::symlink(folder.at("real"), folder.at("link")).unwrap();
    let [real, link, other] = ["real", "link", "other"].map(|n| store_real_path(&folder.store(n)));
    assert_eq!(real, link, "though there is no store there yet");
    assert_eq!(place_key(&real), place_key(&link));
    assert_ne!(place_key(&real), place_key(&other));
}

#[test]
fn a_call_from_the_shell_in_the_plugins_own_folder_is_told_where_to_run_it() {
    let said = crate::roots::shell_refused(Path::new("/the/plugin"));
    assert!(said.contains("/the/plugin") && said.contains("--graph-path"));
}

/// git's merge driver: the result is written over the second file only when nothing is left to ask, and an answer settles
/// what was.
#[test]
fn a_merge_writes_ours_only_when_nothing_is_left_to_ask() {
    let (below, folder) = (StandIn::default(), Folder::new("shell-merge"));
    let files: Vec<String> = ["base", "ours", "theirs"]
        .iter()
        .map(|name| folder.at(name).display().to_string())
        .collect();
    let write = |texts: [&str; 3]| {
        for (file, text) in files.iter().zip(texts) {
            std::fs::write(file, text).unwrap();
        }
    };
    let ours = || std::fs::read_to_string(&files[1]).unwrap();
    let merge = |files: &[String], decided: &[&str]| {
        let decided: Vec<String> = decided.iter().map(|d| (*d).to_string()).collect();
        let merging = merging::Merging {
            files,
            decided: &decided,
        };
        merging::run(&below, merging)
    };
    write(["a", "a", "b"]);
    assert_eq!(
        (merge(&files, &[]), ours()),
        (Ending::Reply, "b".to_string())
    );
    write(["a", "b", "c"]);
    assert_eq!(
        (merge(&files, &[]), ours()),
        (Ending::Refused, "b".to_string())
    );
    assert_eq!(
        merge(&files, &["merge:1"]),
        Ending::Refused,
        "no side is named"
    );
    assert_eq!(
        (merge(&files, &["merge:1=theirs"]), ours()),
        (Ending::Reply, "c".to_string())
    );
    assert_eq!(merge(&files[..2], &[]), Ending::Refused);
    std::fs::remove_file(&files[2]).unwrap();
    assert_eq!(
        (merge(&files, &[]), ours()),
        (Ending::Refused, "c".to_string())
    );
    assert_eq!(below.asked("open"), 0, "no design is opened");
}
