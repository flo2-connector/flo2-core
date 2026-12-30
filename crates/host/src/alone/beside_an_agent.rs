//! A repository set up for an agent, what is left alone in it, and what the agent's hook answers.

use std::path::Path;
use std::process::ExitCode;

use serde_json::{Value, json};

use super::Folder;
use super::stand_in::StandIn;
use crate::command::Command;
use crate::hook::answer;
use crate::local::Making;
use crate::setting_up::{Asked, VSCODE, run, what_is_yours};
use crate::shell::{Design, Ending};

const REQ: &str = ".github/skills/req/SKILL.md";
const GATE: &str = ".github/skills/gate/SKILL.md";
const HOOK: &str = ".github/hooks/flo2-core.json";

fn lines(done: &[String], word: &str) -> usize {
    done.iter().filter(|line| line.starts_with(word)).count()
}

#[test]
fn it_writes_its_files_refreshes_its_own_and_leaves_what_somebody_changed() {
    let (below, folder) = (StandIn::default(), Folder::new("set-up"));
    let top = folder.0.as_path();
    let read = |path: &str| std::fs::read_to_string(top.join(path)).unwrap();
    std::fs::write(top.join(".gitignore"), "target").unwrap();

    let first = run(&below, top, Asked::SetUp, true).unwrap();
    assert!(
        !top.join(".github").exists(),
        "a preview wrote: {:?}",
        first.lines
    );
    let done = run(&below, top, Asked::SetUp, false).unwrap();
    assert_eq!(done.lines, first.lines, "a preview says what is then done");
    // The instructions, the hooks, the skill, its command, the three that are one tool, and .gitignore.
    assert_eq!(done.lines.len(), 8, "{:?}", done.lines);
    assert_eq!(read(".gitignore"), "target\n.flo2/\n");
    assert!(read(REQ).contains(r#"get_skill --args '{"name":"gate"}'"#));
    // The person alone starts a command; the agent may pick the skill.
    assert!(read(REQ).contains("\ndisable-model-invocation: true\n"));
    assert!(!read(GATE).contains("disable-model-invocation"));

    let again = run(&below, top, Asked::SetUp, false).unwrap();
    assert_eq!(
        (again.lines.len(), again.left.len(), again.same),
        (0, 0, 7),
        "{again:?}"
    );

    // Git on another system may give the lines another end: that is no edit.
    std::fs::write(top.join(REQ), read(REQ).replace('\n', "\r\n")).unwrap();
    assert_eq!(run(&below, top, Asked::SetUp, false).unwrap().same, 7);

    // A later flo2-core says something else, serves one more skill, and one fewer.
    std::fs::write(top.join(GATE), format!("{}mine\n", read(GATE))).unwrap();
    std::fs::write(top.join(HOOK), "{}").unwrap();
    below.says_of_its_skill("Another summary.");
    let later = run(&below, top, Asked::SetUp, false).unwrap();
    assert_eq!(lines(&later.lines, "refresh"), 1, "{:?}", later.lines);
    assert!(read(REQ).contains("Another summary."));
    assert_eq!(later.left.len(), 2, "{:?}", later.left);
    assert!(read(GATE).ends_with("mine\n"));
    below.serves_no_skill();
    let none = run(&below, top, Asked::SetUp, false).unwrap();
    assert_eq!(none.lines, [format!("remove   {REQ}")]);

    let out = run(&below, top, Asked::TakeOut, false).unwrap();
    assert_eq!(lines(&out.lines, "remove"), 4, "{:?}", out.lines);
    assert!(top.join(GATE).exists() && top.join(HOOK).exists());
    assert!(!top.join(".github/instructions").exists());
}

#[test]
fn it_is_run_at_the_top_of_the_repository() {
    let (below, folder) = (StandIn::default(), Folder::new("set-up-below"));
    let inside = folder.at("inside");
    std::fs::create_dir_all(folder.at(".git")).unwrap();
    std::fs::create_dir_all(&inside).unwrap();
    let why = run(&below, &inside, Asked::SetUp, false).unwrap_err();
    assert!(why.contains("not the top of the repository"), "{why}");
    assert!(!inside.join(".github").exists());
    assert!(run(&below, &folder.0, Asked::SetUp, true).is_ok());
}

/// The words with the rule hold it as VS Code's settings take it.
#[test]
fn what_a_person_does_is_said() {
    let said = what_is_yours();
    let rule = said
        .lines()
        .find(|line| line.contains("autoApprove"))
        .unwrap();
    let settings: Value = serde_json::from_str(&format!("{{{rule}}}")).unwrap();
    let rules = settings["chat.tools.terminal.autoApprove"]
        .as_object()
        .unwrap();
    assert_eq!(rules.keys().collect::<Vec<_>>(), [r"/^flo2-core(\s|$)/"]);
}

#[test]
fn a_command_line_asks_for_one_of_them() {
    let refused = |line: &[&str]| {
        let line = [&["flo2-core"], line].concat();
        Command::read_from(line).unwrap().refused()
    };
    assert_eq!(refused(&["--set-up", VSCODE, "--preview"]), None);
    assert_eq!(refused(&["--take-out", VSCODE]), None);
    let both = refused(&["--set-up", VSCODE, "--take-out", VSCODE]).unwrap();
    assert!(both.contains("pass one of them"), "{both}");
    let alone = refused(&["--preview"]).unwrap();
    assert!(alone.contains("--set-up or --take-out would do"), "{alone}");
    assert!(refused(&["--set-up", VSCODE, "--call", "read"]).is_some());
    assert!(Command::read_from(["flo2-core", "--set-up", "another"]).is_err());
}

/// The design at `place` with this for its `loop_status`.
fn owing(below: &StandIn, place: &Path, status: &Value) {
    let design = Design {
        place,
        making: Making::AtFirstWrite,
        read_only: false,
    };
    let write = json!({"key": "loop_status", "text": status.to_string()}).to_string();
    assert_eq!(
        crate::shell::run(below, design, "write", Some(&write)),
        Ending::Reply
    );
}

#[test]
fn a_session_starts_with_what_is_owed_and_stops_once_for_a_file_that_is_behind() {
    let (below, folder) = (StandIn::default(), Folder::new("hook"));
    let place = Path::new("one/graph");
    let ask = |event: Value| {
        let mut event = event;
        event["cwd"] = json!(folder.0);
        answer(&below, place, &event.to_string())
    };
    let start = || ask(json!({"hook_event_name": "SessionStart", "source": "new"}));
    let stop = |again: bool| ask(json!({"hook_event_name": "Stop", "stop_hook_active": again}));

    let told = start()["additionalContext"].to_string();
    assert!(
        told.contains("There is no design on this computer yet"),
        "{told}"
    );
    assert_eq!(stop(false), json!({}));
    assert_eq!(below.asked("open"), 0, "no design is looked for in a store");

    let at = folder.at("one/graph");
    let next: Vec<String> = (0..20).map(|n| format!("Thing {n}.")).collect();
    owing(&below, &at, &json!({"next": next}));
    let told = start();
    // One runtime of VS Code reads it at the top, and the other below.
    assert_eq!(
        told["additionalContext"],
        told["hookSpecificOutput"]["additionalContext"]
    );
    let told = told["additionalContext"].as_str().unwrap();
    assert!(
        told.contains("20 in all") && told.contains("- Thing 0."),
        "{told}"
    );
    assert!(!told.contains("Thing 19."), "{told}");
    assert!(told.contains("never exported to a file"), "{told}");
    assert_eq!(stop(false), json!({}));

    let file = |standing: &str| json!({"next": [], "exported_file": {"path": "it's.json", "standing": standing, "says": "So it stands."}});
    owing(&below, &at, &file("current"));
    assert!(start().to_string().contains("it's.json: So it stands."));
    assert_eq!(stop(false), json!({}));
    owing(&below, &at, &file("behind"));
    let held = stop(false);
    assert_eq!(held["decision"], "block");
    assert_eq!(held["hookSpecificOutput"]["decision"], "block");
    assert_eq!(held["reason"], held["hookSpecificOutput"]["reason"]);
    let reason = held["reason"].as_str().unwrap();
    assert!(reason.contains(r#""path":"it'\''s.json"}'"#), "{reason}");
    assert_eq!(stop(true), json!({}), "an agent is held once");
    owing(&below, &at, &file("changed_and_behind"));
    assert!(stop(false).to_string().contains("So it stands."));

    // What cannot be read is said at the start, and holds nobody.
    below.fail("open", "the disk said no");
    assert!(start().to_string().contains("the disk said no"));
    assert_eq!(stop(false), json!({}));
    assert_eq!(ask(json!({"hook_event_name": "PreToolUse"})), json!({}));
    assert_eq!(answer(&below, place, "not json"), json!({}));
}

/// From the command line on: the folder it is run in is this crate's own, so a preview is all it is asked.
#[test]
fn the_program_says_what_it_would_do() {
    let below = StandIn::default();
    let line = ["flo2-core", "--set-up", VSCODE, "--preview"];
    let ends = crate::run(&Command::read_from(line).unwrap(), || Ok(below));
    // This crate is inside a repository, and not its top.
    assert_eq!(ends, ExitCode::FAILURE);
}
