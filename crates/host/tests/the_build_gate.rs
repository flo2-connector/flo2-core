//! The build gate's script (detailed design 10, choice S6; build 6 of 8, step 9): `build_gate.py`, beside the
//! build-gate skill's text, run against the program the check builds, on a design in a repository of its own.
//!
//! Held here: on a design and a build that agree it passes, with 0; a registered file changed with no accept fails
//! it as DRIFT; a file edited outside flo2-core fails it as INTEGRITY; a branch that writes its export twice fails it
//! as LINEAGE, and an export of another design as IDENTITY; an anchored gap at or above the threshold fails it as
//! GAP; and with no export, or no program, it could not run, and says so with 2. It writes nothing in the repository.
//! It needs `python3` and `git`, as the skill says a project's build does.

#![cfg(feature = "rocksdb")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills/texts/skills/build-gate/build_gate.py")
}

/// The test's folder, removed when it ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn git(repo: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(repo)
        .env("GIT_AUTHOR_NAME", "the build gate test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "the build gate test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git {args:?}: {}", said(&done));
}

/// One call from the shell on the design at `graph`, which must answer.
fn call(graph: &Path, run: &Path, tool: &str, args: &Value) -> Value {
    let done = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .arg("--graph-path")
        .arg(graph)
        .args(["--call", tool, "--args", &args.to_string()])
        .env("XDG_RUNTIME_DIR", run)
        .output()
        .expect("the program starts");
    assert!(done.status.success(), "{tool}: {}", said(&done));
    serde_json::from_slice(&done.stdout).expect("one line of JSON")
}

/// The design exported over `repo/design.json`, with both times, as the skill says; `over_another`, over the file of
/// another design, whose records it does not hold.
fn export(graph: &Path, run: &Path, repo: &Path, over_another: bool) {
    let path = repo.join("design.json");
    call(
        graph,
        run,
        "export_graph",
        &json!({"path": path, "overwrite": true, "stamps": true, "words_and_answer_stamps": true,
                "accept_divergence": over_another}),
    );
}

/// The gate, run in `repo` as a build runs it, with the program named in its setting.
fn gate(repo: &Path, run: &Path, args: &[&str]) -> Output {
    Command::new("python3")
        .arg(script())
        .args(args)
        .current_dir(repo)
        .env("FLO2_CORE_BIN", env!("CARGO_BIN_EXE_flo2-core"))
        .env("XDG_RUNTIME_DIR", run)
        .output()
        .expect("python3 runs the script")
}

fn sha256(bytes: &[u8]) -> String {
    let done = Command::new("python3")
        .args([
            "-c",
            "import hashlib,sys; print('sha256:' + hashlib.sha256(sys.stdin.buffer.read()).hexdigest())",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write as _;
            child.stdin.take().unwrap().write_all(bytes)?;
            child.wait_with_output()
        })
        .expect("python3 hashes");
    String::from_utf8_lossy(&done.stdout).trim().to_string()
}

/// Every file of the repository but git's own, by path.
fn files(repo: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(repo).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().to_string();
        if name != ".git" {
            found.push(name);
        }
    }
    found.sort();
    found
}

#[test]
fn the_gate_passes_a_design_that_describes_its_build_and_fails_each_way_it_does_not() {
    let base = std::env::temp_dir().join(format!("fbg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let folder = Folder(base.clone());
    let repo = base.join("repo");
    let run = base.join("run");
    let graph = base.join("store").join("graph");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::create_dir_all(&run).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);

    // A design with one requirement, one function that does not yet satisfy it, and one registered file, its
    // checksum the file's. With a function in the design, the requirement nothing satisfies is a gap anchored to it
    // (as reflow2 asks it only once a function exists), so the gate has a gap of its own to judge.
    let source = b"fn main() {}\n";
    std::fs::write(repo.join("main.rs"), source).unwrap();
    call(
        &graph,
        &run,
        "add_requirement",
        &json!({"id": "req:the-gate-runs", "name": "The gate runs", "statement": "The build checks the design."}),
    );
    call(
        &graph,
        &run,
        "add_capability",
        &json!({"id": "cap:the-gate", "name": "The gate", "description": "Checks the design on each commit.", "status": "planned"}),
    );
    call(
        &graph,
        &run,
        "add_artifact",
        &json!({"id": "art:main", "name": "main.rs", "location": "main.rs", "checksum": sha256(source)}),
    );
    export(&graph, &run, &repo, false);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "the design and its build"]);
    let committed = files(&repo);

    // They agree: 0. A gap below the threshold, which the threshold here puts above every severity, is a note.
    let passed = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(passed.status.code(), Some(0), "{}", said(&passed));
    assert!(
        said(&passed).contains("build gate: OK"),
        "{}",
        said(&passed)
    );
    assert_eq!(
        files(&repo),
        committed,
        "the gate writes nothing in the repository"
    );

    // An anchored gap at or above the threshold fails it.
    let gapped = gate(&repo, &run, &["--gap-threshold", "0"]);
    assert_eq!(gapped.status.code(), Some(1), "{}", said(&gapped));
    assert!(
        said(&gapped).contains("  FAIL  GAP    "),
        "{}",
        said(&gapped)
    );

    // A registered file changed with no accept: DRIFT.
    std::fs::write(repo.join("main.rs"), b"fn main() { changed() }\n").unwrap();
    let drifted = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(drifted.status.code(), Some(1), "{}", said(&drifted));
    assert!(
        said(&drifted).contains("  FAIL  DRIFT  art:main: checksum_change"),
        "{}",
        said(&drifted)
    );
    std::fs::write(repo.join("main.rs"), source).unwrap();

    // The file edited outside flo2-core: INTEGRITY, and nothing else.
    let file = repo.join("design.json");
    let kept = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        kept.replace("The build checks the design.", "Edited by hand."),
    )
    .unwrap();
    let edited = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(edited.status.code(), Some(1), "{}", said(&edited));
    assert!(
        said(&edited).contains("  FAIL  INTEGRITY  "),
        "{}",
        said(&edited)
    );
    assert!(!said(&edited).contains("ROUND TRIP"), "{}", said(&edited));

    // An export whose words hold a hidden character does not come back as it is, and the gate says why and from where.
    std::fs::write(
        &file,
        kept.replace("The build checks", "The build\u{200B} checks"),
    )
    .unwrap();
    let hidden = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(hidden.status.code(), Some(1), "{}", said(&hidden));
    let round_trip = said(&hidden);
    let round_trip = round_trip.lines().find(|line| line.contains("ROUND TRIP"));
    let round_trip = round_trip.unwrap_or_else(|| panic!("{}", said(&hidden)));
    assert!(
        round_trip.contains("The import takes hidden characters out"),
        "{round_trip}"
    );
    assert!(round_trip.contains(".statement"), "{round_trip}");
    std::fs::write(&file, &kept).unwrap();

    // A branch that writes its export once passes; twice, the second does not link to the one the branch replaced.
    git(&repo, &["checkout", "-q", "-b", "a-change"]);
    call(
        &graph,
        &run,
        "add_requirement",
        &json!({"id": "req:a-second", "name": "A second", "statement": "A second requirement."}),
    );
    export(&graph, &run, &repo, false);
    git(&repo, &["commit", "-q", "-am", "the export, once"]);
    let once = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(once.status.code(), Some(0), "{}", said(&once));
    call(
        &graph,
        &run,
        "add_requirement",
        &json!({"id": "req:a-third", "name": "A third", "statement": "A third requirement."}),
    );
    export(&graph, &run, &repo, false);
    git(&repo, &["commit", "-q", "-am", "the export, twice"]);
    let twice = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(twice.status.code(), Some(1), "{}", said(&twice));
    assert!(
        said(&twice)
            .contains("  FAIL  LINEAGE  'design.json' does not link to the export it replaced"),
        "{}",
        said(&twice)
    );

    // An export of another design over the file: IDENTITY.
    git(&repo, &["checkout", "-q", "main"]);
    git(&repo, &["checkout", "-q", "-b", "another-design"]);
    let other = base.join("other").join("graph");
    call(
        &other,
        &run,
        "add_requirement",
        &json!({"id": "req:another", "name": "Another", "statement": "Another design."}),
    );
    export(&other, &run, &repo, true);
    git(&repo, &["commit", "-q", "-am", "another design"]);
    let renamed = gate(&repo, &run, &["--gap-threshold", "1.1"]);
    assert_eq!(renamed.status.code(), Some(1), "{}", said(&renamed));
    assert!(
        said(&renamed).contains("  FAIL  IDENTITY  'design.json' changed the design's name"),
        "{}",
        said(&renamed)
    );

    // No export, or no program: the gate could not run, 2, never a pass.
    let none = gate(&repo, &run, &["--export", "nothing-here.json"]);
    assert_eq!(none.status.code(), Some(2), "{}", said(&none));
    let no_program = Command::new("python3")
        .arg(script())
        .current_dir(&repo)
        .env("FLO2_CORE_BIN", base.join("no-such-program"))
        .env("XDG_RUNTIME_DIR", &run)
        .output()
        .expect("python3 runs the script");
    assert_eq!(no_program.status.code(), Some(2), "{}", said(&no_program));
    drop(folder);
}
