//! Two people change one design in two branches of one repository, and git joins their exports with `--merge-driver`
//! (F-003, reported from use on 2026-12-29; interface 11, section 6a). Asked of git itself, with the driver set up as a
//! person sets it up, and the result is read back by an import.

#![cfg(feature = "rocksdb")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

struct Repository(PathBuf);

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

impl Repository {
    /// A repository with a design's export in it, in a folder whose name has a space, and the driver named for it.
    fn new(name: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("flo2-core-merge-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join("the design")).unwrap();
        let r = Self(at);
        r.git(&["init", "-q", "-b", "main"]);
        let driver = format!(
            "'{}' --merge-driver %O %A %B %P",
            env!("CARGO_BIN_EXE_flo2-core")
        );
        r.git(&["config", "merge.flo2-core.driver", &driver]);
        std::fs::write(r.0.join(".gitattributes"), "design.json merge=flo2-core\n").unwrap();
        std::fs::write(r.0.join(".gitignore"), "store-*\n").unwrap();
        r
    }

    fn git_said(&self, args: &[&str]) -> Output {
        Command::new("git")
            .current_dir(&self.0)
            .args([
                "-c",
                "user.name=a",
                "-c",
                "user.email=a@example.org",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap()
    }

    fn git(&self, args: &[&str]) {
        let out = self.git_said(args);
        assert!(
            out.status.success(),
            "git {args:?}: {}{}",
            text(&out.stdout),
            text(&out.stderr)
        );
    }

    fn file(&self) -> PathBuf {
        self.0.join("the design/design.json")
    }

    /// The export with `change` made to it, committed.
    fn commit(&self, change: impl FnOnce(&mut Value)) {
        let mut document = self.document();
        change(&mut document);
        document.as_object_mut().unwrap().remove("content_hash");
        // git takes an empty folder away with the last file in it.
        std::fs::create_dir_all(self.0.join("the design")).unwrap();
        std::fs::write(
            self.file(),
            serde_json::to_string_pretty(&document).unwrap() + "\n",
        )
        .unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "a change"]);
    }

    fn document(&self) -> Value {
        let start = json!({"graph_id": "abcdabcdabcdabcd", "nodes": [need("req:a", "A"), need("req:b", "B")], "edges": []});
        std::fs::read_to_string(self.file()).map_or(start, |t| serde_json::from_str(&t).unwrap())
    }

    /// Bring the file into a new design, and answer what it holds of `id`.
    fn imported(&self, id: &str) -> Value {
        let store = self.0.join("store-check");
        let _ = std::fs::remove_dir_all(&store);
        let call = |args: &[&str]| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
            c.current_dir(&self.0)
                .arg("--graph-path")
                .arg(store.join("graph"))
                .args(args);
            let out = c.output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
            out.stdout
        };
        call(&["--import", self.file().to_str().unwrap()]);
        serde_json::from_slice(&call(&[
            "--call",
            "get_node",
            "--args",
            &json!({"id": id}).to_string(),
        ]))
        .unwrap()
    }
}

fn need(id: &str, statement: &str) -> Value {
    json!({"node_type": "Requirement", "node_id": id, "properties": {"name": id, "statement": statement}})
}

fn says(document: &Value, id: &str) -> Value {
    let nodes = document["nodes"].as_array().unwrap();
    nodes
        .iter()
        .find(|n| n["node_id"] == id)
        .map_or(Value::Null, |n| n["properties"]["statement"].clone())
}

fn set(document: &mut Value, id: &str, to: &str) {
    let nodes = document["nodes"].as_array_mut().unwrap();
    nodes.iter_mut().find(|n| n["node_id"] == id).unwrap()["properties"]["statement"] = json!(to);
}

#[test]
fn work_on_different_parts_joins_itself_where_git_alone_would_stop() {
    let r = Repository::new("joins");
    r.commit(|_| ());
    r.git(&["checkout", "-q", "-b", "theirs"]);
    r.commit(|d| {
        set(d, "req:b", "B, as they have it");
        d["nodes"]
            .as_array_mut()
            .unwrap()
            .push(need("req:theirs", "New"));
    });
    r.git(&["checkout", "-q", "main"]);
    r.commit(|d| {
        set(d, "req:a", "A, as we have it");
        d["nodes"]
            .as_array_mut()
            .unwrap()
            .push(need("req:ours", "New"));
    });

    r.git(&["config", "merge.flo2-core.driver", "false"]);
    assert!(
        !r.git_said(&["merge", "-q", "theirs"]).status.success(),
        "with no driver it stops"
    );
    r.git(&["merge", "--abort"]);
    let driver = format!(
        "'{}' --merge-driver %O %A %B %P",
        env!("CARGO_BIN_EXE_flo2-core")
    );
    r.git(&["config", "merge.flo2-core.driver", &driver]);

    r.git(&["merge", "-q", "--no-edit", "theirs"]);
    let joined = r.document();
    assert_eq!(says(&joined, "req:a"), "A, as we have it");
    assert_eq!(says(&joined, "req:b"), "B, as they have it");
    assert_eq!(
        (says(&joined, "req:ours"), says(&joined, "req:theirs")),
        (json!("New"), json!("New"))
    );
    assert!(r.imported("req:theirs").to_string().contains("New"));
}

#[test]
fn one_thing_changed_on_both_sides_is_asked_and_finished_by_the_printed_commands() {
    let r = Repository::new("asks");
    r.commit(|_| ());
    r.git(&["checkout", "-q", "-b", "theirs"]);
    r.commit(|d| set(d, "req:a", "It is theirs"));
    r.git(&["checkout", "-q", "main"]);
    r.commit(|d| set(d, "req:a", "It's ours"));
    let before = std::fs::read(r.file()).unwrap();

    let out = r.git_said(&["merge", "theirs"]);
    let said = text(&out.stderr) + &text(&out.stdout);
    assert!(!out.status.success(), "{said}");
    assert!(
        said.contains("It's ours") && said.contains("It is theirs"),
        "{said}"
    );
    assert_eq!(
        std::fs::read(r.file()).unwrap(),
        before,
        "ours stays as it was"
    );
    assert!(
        text(&r.git_said(&["status", "--short"]).stdout).starts_with("UU"),
        "and unmerged"
    );

    // The commands as printed, with the one answer changed, run by a shell that finds this program.
    let (_, commands) = said.split_once("right:\n\n").unwrap();
    let commands = commands
        .split("\n\n")
        .next()
        .unwrap()
        .replace("=ours", "=theirs");
    let commands: String = commands
        .lines()
        .filter(|l| l.starts_with("  "))
        .map(|l| format!("{l}\n"))
        .collect();
    let bin = Path::new(env!("CARGO_BIN_EXE_flo2-core")).parent().unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = Command::new("sh")
        .current_dir(&r.0)
        .env("PATH", path)
        .args(["-e", "-c", &commands])
        .output()
        .unwrap();
    assert!(out.status.success(), "{commands}\n{}", text(&out.stderr));
    r.git(&["commit", "-q", "--no-edit"]);
    assert_eq!(says(&r.document(), "req:a"), "It is theirs");
}

#[test]
fn a_file_new_on_both_sides_and_one_that_is_no_export() {
    let r = Repository::new("new");
    std::fs::write(r.0.join("other"), "x").unwrap();
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "no design yet"]);
    r.git(&["checkout", "-q", "-b", "theirs"]);
    r.commit(|d| {
        d["nodes"]
            .as_array_mut()
            .unwrap()
            .push(need("req:theirs", "New"))
    });
    r.git(&["checkout", "-q", "main"]);
    r.commit(|d| {
        d["nodes"]
            .as_array_mut()
            .unwrap()
            .push(need("req:ours", "New"))
    });
    r.git(&["merge", "-q", "--no-edit", "theirs"]);
    let joined = r.document();
    assert_eq!(
        (says(&joined, "req:ours"), says(&joined, "req:theirs")),
        (json!("New"), json!("New"))
    );

    let spoilt = r.0.join("store-spoilt.json");
    std::fs::write(&spoilt, "<<<<<<< ours").unwrap();
    let (file, spoilt) = (r.file(), spoilt);
    let before = std::fs::read(&file).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .arg("--merge-driver")
        .args([&file, &file, &spoilt])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("theirs is not a flo2-core or reflow2 export"),
        "{}",
        text(&out.stderr)
    );
    assert_eq!(std::fs::read(&file).unwrap(), before);
}
