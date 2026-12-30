//! A repository set up for an agent, VS Code's where MCP is blocked or Claude Code, by the program a person runs, with the
//! skills that are served (detailed design 13, "Setting a repository up"): what the agent asks of each file, and the hook at
//! work beside a real design whose exported file falls behind.

#![cfg(feature = "rocksdb")]

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

struct Repository(PathBuf);

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Repository {
    fn new(name: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("flo2-core-set-up-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".git")).unwrap();
        Self(at)
    }

    fn run(&self, args: &[&str], input: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
            .current_dir(&self.0)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // One that does not read its input may have ended by now.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let out = child.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{args:?}: {said}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn hook(&self, event: &str) -> Value {
        let event = json!({"hook_event_name": event, "cwd": self.0, "stop_hook_active": false});
        serde_json::from_str(&self.run(&["--hook", "vscode"], &event.to_string())).unwrap()
    }
}

#[test]
fn each_skill_has_a_file_vs_code_takes_and_the_command_in_it_reads_the_skill() {
    let r = Repository::new("files");
    r.run(&["--set-up", "vscode-terminal"], "");
    let skills = r.0.join(".github/skills");
    let mut names: Vec<String> = std::fs::read_dir(&skills)
        .unwrap()
        .map(|folder| folder.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    for name in ["genesis", "root-cause", "req", "gaps", "where", "debt"] {
        assert!(names.iter().any(|n| n == name), "{name}: {names:?}");
    }
    for name in &names {
        let text = std::fs::read_to_string(skills.join(name).join("SKILL.md")).unwrap();
        // VS Code's rules for a skill (its reference, read 2026-12-30): the head at the very top, the name its folder's, in
        // small letters, digits and hyphens, and a description of 1 to 1024 characters.
        let head = text.strip_prefix("---\n").unwrap();
        let head = &head[..head.find("\n---\n").unwrap()];
        let field = |key: &str| head.lines().find_map(|l| l.strip_prefix(key)).unwrap();
        assert_eq!(field("name: "), name);
        assert!(
            name.len() <= 64
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        );
        let description: String = serde_json::from_str(field("description: ")).unwrap();
        let long = description.chars().count();
        assert!((1..=1024).contains(&long), "{name}: {long}");
        assert!(text.contains("flo2-core --call "), "{name}: {text}");
    }
    let hooks = std::fs::read_to_string(r.0.join(".github/hooks/flo2-core.json")).unwrap();
    let hooks: Value = serde_json::from_str(&hooks).unwrap();
    for event in ["SessionStart", "Stop"] {
        assert_eq!(
            hooks["hooks"][event][0]["command"],
            "flo2-core --hook vscode"
        );
    }
    r.run(&["--take-out", "vscode-terminal"], "");
    assert!(!r.0.join(".github").exists(), "nothing of it is left");
}

#[test]
fn the_hook_tells_an_agent_what_is_owed_and_that_its_exported_file_is_behind() {
    let r = Repository::new("hook");
    let add = |id: &str| {
        let args = json!({"id": id, "name": id, "statement": "The gate opens."}).to_string();
        r.run(&["--call", "add_requirement", "--args", &args], "");
    };
    let told = r.hook("SessionStart")["additionalContext"].to_string();
    assert!(
        told.contains("There is no design on this computer"),
        "{told}"
    );
    assert!(!r.0.join(".flo2").exists(), "a hook makes no design");

    add("req:one");
    r.run(
        &[
            "--call",
            "export_graph",
            "--args",
            r#"{"path":"design.json"}"#,
        ],
        "",
    );
    assert_eq!(r.hook("Stop"), json!({}));
    add("req:two");
    let held = r.hook("Stop");
    assert_eq!(held["decision"], "block", "{held}");
    // The command it is given is the one that mends it.
    let reason = held["reason"].as_str().unwrap();
    let args = reason
        .split("--args '")
        .nth(1)
        .unwrap()
        .trim_end_matches('\'');
    r.run(&["--call", "export_graph", "--args", args], "");
    assert_eq!(r.hook("Stop"), json!({}));
}

#[test]
fn claude_code_gets_a_command_for_each_skill_and_the_hook_it_is_given_answers() {
    let r = Repository::new("claude");
    r.run(&["--set-up", "claude-code"], "");
    let names: Vec<String> = std::fs::read_dir(r.0.join(".claude/skills"))
        .unwrap()
        .map(|folder| folder.unwrap().file_name().into_string().unwrap())
        .collect();
    for name in ["genesis", "root-cause", "req", "gaps", "where", "debt"] {
        assert!(names.iter().any(|n| n == name), "{name}: {names:?}");
    }
    for name in &names {
        let at = r.0.join(".claude/skills").join(name).join("SKILL.md");
        let text = std::fs::read_to_string(at).unwrap();
        assert!(text.starts_with(&format!("---\nname: {name}\n")), "{text}");
    }
    let read = |path: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(r.0.join(path)).unwrap()).unwrap()
    };
    assert_eq!(
        read(".mcp.json")["mcpServers"]["flo2-core"]["command"],
        "flo2-core"
    );
    // The line of the file itself, run by a shell as Claude Code runs it: with the program on the PATH, and without.
    let settings = read(".claude/settings.json");
    let line = settings["hooks"]["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    let program = std::path::Path::new(env!("CARGO_BIN_EXE_flo2-core"))
        .parent()
        .unwrap();
    let said = |path: String| {
        let mut child = Command::new("/bin/sh")
            .args(["-c", line])
            .env("PATH", path)
            .current_dir(&r.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let event = json!({"hook_event_name": "SessionStart", "cwd": r.0}).to_string();
        let _ = child.stdin.take().unwrap().write_all(event.as_bytes());
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let told = said(program.display().to_string());
    assert!(
        told.contains("There is no design on this computer yet"),
        "{told}"
    );
    assert_eq!(said(r.0.display().to_string()), "", "not installed: quiet");
    r.run(&["--take-out", "claude-code"], "");
    assert!(!r.0.join(".claude").exists() && !r.0.join(".mcp.json").exists());
}
