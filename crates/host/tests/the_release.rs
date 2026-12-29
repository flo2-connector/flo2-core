//! What makes a merge a release: `tools/release-of.sh`, which the release workflow asks on the release pull request and
//! again on its merge (detailed design 13, "As built", R9).

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Ask the script; its answer, or what it said when it failed.
fn ask(args: &[&str], input: &str) -> Result<String, String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut child = Command::new("sh")
        .arg(root.join("tools/release-of.sh"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A script that fails early may not read its input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    if out.status.success() {
        Ok(text(out.stdout))
    } else {
        Err(text(out.stderr))
    }
}

#[test]
fn the_version_is_the_workspaces_and_not_a_dependencys() {
    let toml = "[workspace.dependencies]\nversion = \"9.9.9\"\n[workspace.package]\nedition = \"2024\"\nversion = \"1.2.3\"\n[x]\nversion = \"8\"\n";
    assert_eq!(ask(&["version"], toml).unwrap(), "1.2.3\n");
    assert!(ask(&["version"], "[package]\nversion = \"1.0.0\"\n").is_err());
    let own = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
    let own = std::fs::read_to_string(own).unwrap();
    assert_eq!(
        ask(&["version"], &own).unwrap().trim(),
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn the_notes_are_what_stands_under_their_heading_and_nothing_else() {
    let body = "Raises the version.\r\n\r\n## Notes for the release\r\n\r\nNew: `a $(b)` and \"c\".\r\n\r\n### To do\r\n\r\nNothing.\r\n\r\n🤖 Generated with [Claude Code](https://claude.com/claude-code)\r\n## Checks\r\n\r\nAll.\r\n";
    let notes = ask(&["notes", "1.2.3", "Release 1.2.3"], body).unwrap();
    assert_eq!(notes, "New: `a $(b)` and \"c\".\n\n### To do\n\nNothing.\n");
}

#[test]
fn a_version_raised_by_the_way_is_no_release() {
    let body = "## Notes for the release\n\nNew.\n";
    for title in ["Tidy up", "Release 1.2.4", "Release 1.2.3 and more"] {
        let why = ask(&["notes", "1.2.3", title], body).unwrap_err();
        assert!(
            why.contains("Release 1.2.3") && why.contains(title),
            "{why}"
        );
    }
    for none in [
        "",
        "New.\n",
        "## Notes for the release\n\n \n## Checks\nAll.\n",
    ] {
        let why = ask(&["notes", "1.2.3", "Release 1.2.3"], none).unwrap_err();
        assert!(why.contains("## Notes for the release"), "{why}");
    }
}
