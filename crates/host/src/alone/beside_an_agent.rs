//! A repository set up for an agent, what is left alone in it, and what the agent's hook answers.

use std::path::Path;
use std::process::ExitCode;

use serde_json::{Value, json};

use super::Folder;
use super::stand_in::StandIn;
use crate::command::Command;
use crate::hook::answer;
use crate::local::Making;
use crate::setting_up::{Agent, Asked, CLAUDE, VSCODE, run, what_is_yours};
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

    let first = run(&below, Agent::VsCode, top, Asked::SetUp, true).unwrap();
    assert!(
        !top.join(".github").exists(),
        "a preview wrote: {:?}",
        first.lines
    );
    let done = run(&below, Agent::VsCode, top, Asked::SetUp, false).unwrap();
    assert_eq!(done.lines, first.lines, "a preview says what is then done");
    // The instructions, the hooks, the skill, its command, the three that are one tool, and .gitignore.
    assert_eq!(done.lines.len(), 8, "{:?}", done.lines);
    assert_eq!(read(".gitignore"), "target\n.flo2/\n");
    assert!(read(REQ).contains(r#"get_skill --args '{"name":"gate"}'"#));
    // The person alone starts a command; the agent may pick the skill.
    assert!(read(REQ).contains("\ndisable-model-invocation: true\n"));
    assert!(!read(GATE).contains("disable-model-invocation"));

    let again = run(&below, Agent::VsCode, top, Asked::SetUp, false).unwrap();
    assert_eq!(
        (again.lines.len(), again.left.len(), again.same),
        (0, 0, 7),
        "{again:?}"
    );

    // Git on another system may give the lines another end: that is no edit.
    std::fs::write(top.join(REQ), read(REQ).replace('\n', "\r\n")).unwrap();
    assert_eq!(
        run(&below, Agent::VsCode, top, Asked::SetUp, false)
            .unwrap()
            .same,
        7
    );

    // A later flo2-core says something else, serves one more skill, and one fewer.
    std::fs::write(top.join(GATE), format!("{}mine\n", read(GATE))).unwrap();
    std::fs::write(top.join(HOOK), "{}").unwrap();
    below.says_of_its_skill("Another summary.");
    let later = run(&below, Agent::VsCode, top, Asked::SetUp, false).unwrap();
    assert_eq!(lines(&later.lines, "refresh"), 1, "{:?}", later.lines);
    assert!(read(REQ).contains("Another summary."));
    assert_eq!(later.left.len(), 2, "{:?}", later.left);
    assert!(read(GATE).ends_with("mine\n"));
    below.serves_no_skill();
    let none = run(&below, Agent::VsCode, top, Asked::SetUp, false).unwrap();
    assert_eq!(none.lines, [format!("remove   {REQ}")]);

    let out = run(&below, Agent::VsCode, top, Asked::TakeOut, false).unwrap();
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
    let why = run(&below, Agent::VsCode, &inside, Asked::SetUp, false).unwrap_err();
    assert!(why.contains("not the top of the repository"), "{why}");
    assert!(!inside.join(".github").exists());
    assert!(run(&below, Agent::VsCode, &folder.0, Asked::SetUp, true).is_ok());
}

/// The words with the rule hold it as VS Code's settings take it.
#[test]
fn what_a_person_does_is_said() {
    let said = what_is_yours(Agent::VsCode);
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
    assert_eq!(refused(&["--set-up", CLAUDE]), None);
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
        answer(&below, Agent::VsCode, place, &event.to_string())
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
    assert_eq!(answer(&below, Agent::VsCode, place, "not json"), json!({}));
}

/// From the command line on: the folder it is run in is this crate's own, so a preview is all it is asked.
#[test]
fn the_program_says_what_it_would_do() {
    let below = StandIn::default();
    let line = ["flo2-core", "--set-up", VSCODE, "--preview"];
    let ends = crate::run(&Command::read_from(line).unwrap(), || Ok(below));
    // In a checkout this crate is inside a repository, and not its top, which is refused. A copy of the source with no
    // repository above it is as good as a top, and the preview is given.
    let crate_folder = std::path::Path::new(".").canonicalize().unwrap();
    let mut above = crate_folder.ancestors().skip(1);
    let inside = above.any(|folder| folder.join(".git").exists());
    let expected = if inside {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };
    assert_eq!(ends, expected);
}

#[test]
fn claude_codes_two_json_files_are_never_rewritten() {
    let (below, folder) = (StandIn::default(), Folder::new("set-up-claude"));
    let top = folder.0.as_path();
    let asked = |asked| run(&below, Agent::ClaudeCode, top, asked, false).unwrap();
    let settings = top.join(".claude/settings.json");
    let read = |path: &str| std::fs::read_to_string(top.join(path)).unwrap();

    // The hooks, the server, the skill, its command, the three that are one tool, and .gitignore.
    assert_eq!(asked(Asked::SetUp).lines.len(), 8);
    // The person alone starts each: the agent is told of the skills as it connects.
    for name in ["gate", "req", "debt"] {
        let text = read(&format!(".claude/skills/{name}/SKILL.md"));
        assert!(
            text.contains("\ndisable-model-invocation: true\n"),
            "{text}"
        );
        assert!(!text.contains("--call"), "it calls tools: {text}");
    }
    let ours: Value = serde_json::from_str(&read(".claude/settings.json")).unwrap();

    // Among somebody's own lines, flo2-core's are found, and the file is as it should be.
    let mut among = ours.clone();
    among["permissions"] = json!({"allow": ["Bash(ls)"]});
    let own = json!({"hooks": [{"type": "command", "command": "true"}]});
    among["hooks"]["Stop"]
        .as_array_mut()
        .unwrap()
        .insert(0, own);
    std::fs::write(&settings, among.to_string()).unwrap();
    let again = asked(Asked::SetUp);
    assert_eq!((again.lines.len(), again.left.len(), again.same), (0, 0, 7));
    let out = asked(Asked::TakeOut);
    assert_eq!(out.left.len(), 1, "{:?}", out.left);
    assert!(
        out.left[0].contains("for you to take out"),
        "{:?}",
        out.left
    );
    assert_eq!(read(".claude/settings.json"), among.to_string());
    assert!(!top.join(".mcp.json").exists() && !top.join(".claude/skills").exists());

    // Without them, or not JSON, it is left as it is, and what to add is said.
    for held in ["{\"permissions\":{}}", "{ // mine\n}"] {
        std::fs::write(&settings, held).unwrap();
        let left = asked(Asked::SetUp).left;
        assert_eq!(left.len(), 1, "{left:?}");
        assert!(left[0].contains("--hook claude-code"), "{left:?}");
        assert_eq!(read(".claude/settings.json"), held);
        assert!(asked(Asked::TakeOut).left.is_empty());
    }
}

#[test]
fn claude_code_is_answered_in_its_own_form_and_told_of_tools() {
    let (below, folder) = (StandIn::default(), Folder::new("hook-claude"));
    let place = Path::new("one/graph");
    let ask = |event: &str| {
        let event = json!({"hook_event_name": event, "cwd": folder.0, "stop_hook_active": false});
        answer(&below, Agent::ClaudeCode, place, &event.to_string())
    };
    let file = json!({"path": "it's.json", "standing": "behind", "says": "So it stands."});
    let status = json!({"next": ["Thing."], "exported_file": file});
    owing(&below, &folder.at("one/graph"), &status);
    let told = ask("SessionStart");
    assert_eq!(told.as_object().unwrap().len(), 1, "{told}");
    let told = told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(
        told.contains("get_instructions") && told.contains("- Thing."),
        "{told}"
    );
    let held = ask("Stop");
    assert_eq!(held.as_object().unwrap().len(), 2, "{held}");
    assert_eq!(held["decision"], "block");
    let reason = held["reason"].as_str().unwrap();
    assert!(
        reason.contains("call `export_graph` with ") && !reason.contains("--call"),
        "{reason}"
    );
}
