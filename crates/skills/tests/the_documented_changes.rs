//! Each text `skills` holds is reflow2 0.105.0's text with the changes `docs/skill-text-changes.md` sets out, and
//! nothing more (interface 16, section 8; detailed design 10, section 8), so the document and the texts cannot
//! drift apart. The skills written for flo2-core (`skills::OWN`) have no text of reflow2's behind them: they are held to
//! that, and the document changes none of them.
//!
//! reflow2's texts are held beside this file, in `reflow2-0.105.0/`, as captured from reflow2's repository with
//! `git show v0.105.0:getting-started/AGENTS.md`, `getting-started/POINTER.md` and
//! `getting-started/skills/<name>/SKILL.md`, so that the test needs no copy of reflow2 to run.
//!
//! How the document is read. Sections 5 to 12 hold every change. A heading `### <text> (`texts/<path>`)` names the
//! text the changes under it make; "from reflow2's <name>" in the heading names the skill of reflow2's it is made
//! from, where the names differ. Each change is a heading `**Line N**` and one `diff` block: a line `- ` is
//! reflow2's, a line `+ ` is flo2-core's, a line of two spaces (or an empty line) is both. reflow2's lines are found
//! once, exactly, in the text as the changes before have left it, in the document's order, and are put in place of
//! by flo2-core's. A change whose lines are all both is one withdrawn: it changes nothing, and its lines must still
//! be found. A heading with no file (the skill list built in code) is read by the step that serves it.
//!
//! Removing, as the document writes it (section 2: "where an item of a numbered list is removed, the list is
//! renumbered; that is not listed change by change"). When flo2-core's lines are empty:
//!
//! - lines that are removed whole go with their line ends, and with one of the empty lines around them when they
//!   stood between two; a numbered item removed this way renumbers the items after it in its list;
//! - words removed at a line's end take the spaces before them; at a line's start, after its indent, the spaces
//!   after them; in the middle of a line, the two spaces around them become one.

use std::fs;
use std::path::{Path, PathBuf};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()))
}

/// One change: the text it is made in, the skill of reflow2's it comes from, where the document holds it, and the
/// two sides.
#[derive(Debug)]
struct Change {
    target: String,
    source: Option<String>,
    doc_line: usize,
    before: String,
    after: String,
}

/// Every change of sections 5 to 12 that names a file, in the document's order.
fn changes(doc: &str) -> Vec<Change> {
    let lines: Vec<&str> = doc.lines().collect();
    let mut out = Vec::new();
    let mut started = false;
    let mut target: Option<String> = None;
    let mut source: Option<String> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.starts_with("## 5.") {
            started = true;
        }
        if started && line.starts_with("### ") {
            target = line
                .split_once("(`texts/")
                .and_then(|(_, rest)| rest.split_once("`)"))
                .map(|(path, _)| path.to_string());
            source = line
                .split_once("from reflow2's ")
                .map(|(_, name)| name.trim().to_string());
        }
        if started && line.starts_with("**Line ") {
            let open = (i + 1..lines.len())
                .find(|&j| lines[j] == "```diff")
                .unwrap_or_else(|| {
                    panic!(
                        "the change at line {} of the document has no diff block",
                        i + 1
                    )
                });
            let close = (open + 1..lines.len())
                .find(|&j| lines[j] == "```")
                .unwrap_or_else(|| panic!("the diff block at line {} is never closed", open + 1));
            let (mut before, mut after) = (Vec::new(), Vec::new());
            for (k, body) in lines[open + 1..close].iter().enumerate() {
                let n = open + 2 + k;
                if let Some(rest) = body.strip_prefix("- ").or((*body == "-").then_some("")) {
                    before.push(rest);
                } else if let Some(rest) = body.strip_prefix("+ ").or((*body == "+").then_some(""))
                {
                    after.push(rest);
                } else if let Some(rest) = body.strip_prefix("  ").or(body.is_empty().then_some(""))
                {
                    before.push(rest);
                    after.push(rest);
                } else {
                    panic!(
                        "line {n} of the document begins with neither `- `, `+ ` nor two spaces: {body:?}"
                    );
                }
            }
            if let Some(target) = &target {
                out.push(Change {
                    target: target.clone(),
                    source: source.clone(),
                    doc_line: i + 1,
                    before: before.join("\n"),
                    after: after.join("\n"),
                });
            }
            i = close;
        }
        i += 1;
    }
    out
}

/// The file of reflow2's a text is made from.
fn reflow2_file(change: &Change) -> PathBuf {
    let mut path = change.target.clone();
    if let (Some(source), Some(name)) = (
        &change.source,
        change
            .target
            .strip_prefix("skills/")
            .and_then(|p| p.split('/').next()),
    ) {
        path = path.replacen(&format!("skills/{name}/"), &format!("skills/{source}/"), 1);
    }
    crate_dir().join("tests/reflow2-0.105.0").join(path)
}

/// `text` with `text[p..q]` removed, as the document removes (this file's head).
fn remove(text: &str, p: usize, q: usize) -> String {
    let line_start = text[..p].rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[q..].find('\n').map_or(text.len(), |i| q + i);
    let head = &text[line_start..p];
    let tail = &text[q..line_end];
    if head.trim().is_empty() && tail.trim().is_empty() {
        let start = line_start;
        let mut end = (line_end + 1).min(text.len());
        let blank_before =
            start == 0 || (start >= 2 && &text.as_bytes()[start - 2..start] == b"\n\n");
        let blank_after = text[end..].starts_with('\n');
        if blank_before && blank_after {
            end += 1;
        }
        let out = format!("{}{}", &text[..start], &text[end..]);
        return match numbered(&text[start..]) {
            Some((indent, n)) => renumber(&out, start, indent, n),
            None => out,
        };
    }
    if tail.trim().is_empty() {
        return format!("{}{}", text[..p].trim_end_matches(' '), &text[q..]);
    }
    if head.trim().is_empty() {
        return format!("{}{}", &text[..p], text[q..].trim_start_matches(' '));
    }
    format!(
        "{} {}",
        text[..p].trim_end_matches(' '),
        text[q..].trim_start_matches(' ')
    )
}

/// A numbered item's indent and number, when `line` begins with one: `   3. `.
fn numbered(line: &str) -> Option<(usize, usize)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = &line[indent..];
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 || !rest[digits..].starts_with(". ") {
        return None;
    }
    rest[..digits].parse().ok().map(|n| (indent, n))
}

/// `text` with the items after a removed item `n` of its list, from `at`, each numbered one lower. The list goes on
/// through empty lines and lines indented further than its items.
fn renumber(text: &str, at: usize, indent: usize, n: usize) -> String {
    let mut expect = n + 1;
    let mut ended = false;
    let mut lines = Vec::new();
    for line in text[at..].split('\n') {
        let mut line = line.to_string();
        if !ended {
            match numbered(&line) {
                Some((i, m)) if i == indent && m == expect => {
                    line = format!(
                        "{}{}{}",
                        &line[..i],
                        m - 1,
                        &line[i + m.to_string().len()..]
                    );
                    expect += 1;
                }
                _ if line.trim().is_empty()
                    || line.len() - line.trim_start_matches(' ').len() > indent => {}
                _ => ended = true,
            }
        }
        lines.push(line);
    }
    format!("{}{}", &text[..at], lines.join("\n"))
}

/// Each text the changes name, made from the text `source` gives for it by its changes, in order; or why a change
/// cannot be made.
fn apply(
    changes: &[Change],
    source: impl Fn(&Change) -> String,
) -> Result<Vec<(String, String)>, String> {
    let mut texts: Vec<(String, String)> = Vec::new();
    for change in changes {
        let at = match texts.iter().position(|(t, _)| *t == change.target) {
            Some(at) => at,
            None => {
                texts.push((change.target.clone(), source(change)));
                texts.len() - 1
            }
        };
        let text = &texts[at].1;
        let found = text.matches(change.before.as_str()).count();
        if found != 1 {
            return Err(format!(
                "the change at line {} of docs/skill-text-changes.md: reflow2's lines are found {found} times in {}, \
                 not once",
                change.doc_line, change.target
            ));
        }
        if change.before == change.after {
            continue;
        }
        let p = text.find(change.before.as_str()).expect("found once");
        let q = p + change.before.len();
        texts[at].1 = if change.after.is_empty() {
            remove(text, p, q)
        } else {
            format!("{}{}{}", &text[..p], change.after, &text[q..])
        };
    }
    Ok(texts)
}

/// Each text the document changes, made from reflow2's.
fn made() -> Vec<(String, String)> {
    let doc = read(&crate_dir().join("../../docs/skill-text-changes.md"));
    apply(&changes(&doc), |change| read(&reflow2_file(change)))
        .unwrap_or_else(|why| panic!("{why}"))
}

#[test]
fn each_text_is_reflow2s_with_the_documented_changes() {
    let made = made();
    let mut held: Vec<String> = skills::NAMES
        .iter()
        .filter(|n| !skills::OWN.contains(n))
        .map(|n| format!("skills/{n}/SKILL.md"))
        .chain(["AGENTS.md".to_string(), "POINTER.md".to_string()])
        .collect();
    held.sort();
    let mut changed: Vec<String> = made.iter().map(|(t, _)| t.clone()).collect();
    changed.sort();
    assert_eq!(
        changed, held,
        "the document changes exactly the texts skills holds from reflow2"
    );
    for (target, text) in &made {
        let file = crate_dir().join("texts").join(target);
        assert!(
            read(&file) == *text,
            "{} is not reflow2's text with the changes docs/skill-text-changes.md sets out; the first line that \
             differs: {:?}",
            file.display(),
            read(&file).lines().zip(text.lines()).find(|(a, b)| a != b)
        );
    }
}

#[test]
fn a_skill_of_flo2_cores_own_has_no_text_of_reflow2s() {
    for name in skills::OWN {
        assert!(skills::find(name).is_some(), "{name} is held");
        let theirs = crate_dir().join(format!("tests/reflow2-0.105.0/skills/{name}"));
        assert!(
            !theirs.exists(),
            "{name} is called flo2-core's own, and reflow2 has a text of that name"
        );
    }
}

#[test]
fn the_embedded_texts_are_the_files() {
    for name in skills::NAMES {
        let skill = skills::find(name).expect("each name is held");
        assert_eq!(
            skill.body,
            read(&crate_dir().join(format!("texts/skills/{name}/SKILL.md")))
        );
    }
    assert_eq!(
        skills::INSTRUCTIONS,
        read(&crate_dir().join("texts/AGENTS.md"))
    );
    assert_eq!(skills::POINTER, read(&crate_dir().join("texts/POINTER.md")));
}

#[test]
fn a_change_whose_lines_are_not_found_once_fails() {
    let doc = "## 5. Every change\n\n### x (`texts/AGENTS.md`)\n\n**Line 1** · a word\n\n```diff\n  kept\n- no such \
               words\n+ others\n```\n";
    let all = changes(doc);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].before, "kept\nno such words");
    assert_eq!(all[0].after, "kept\nothers");
    let made = apply(&all, |_| "kept\nno such words\n".to_string()).expect("found once");
    assert_eq!(
        made,
        vec![("AGENTS.md".to_string(), "kept\nothers\n".to_string())]
    );
    let missing = apply(&all, |_| "kept\nother words\n".to_string()).expect_err("not found");
    assert!(
        missing.contains("line 5 of docs/skill-text-changes.md") && missing.contains("0 times"),
        "{missing}"
    );
    let twice = apply(&all, |_| {
        "kept\nno such words\nkept\nno such words\n".to_string()
    })
    .expect_err("twice");
    assert!(twice.contains("2 times"), "{twice}");
}

#[test]
fn a_removal_leaves_no_space_or_line_behind_and_renumbers_its_list() {
    let text = "1. one\n2. two\n   more of two\n3. three\n\nEnd.\n";
    let p = text.find("2. two\n   more of two").expect("there");
    let q = p + "2. two\n   more of two".len();
    assert_eq!(remove(text, p, q), "1. one\n2. three\n\nEnd.\n");
    let text = "Keep this. Drop this. Keep that.\n";
    let p = text.find("Drop this.").expect("there");
    assert_eq!(
        remove(text, p, p + "Drop this.".len()),
        "Keep this. Keep that.\n"
    );
    let text = "Keep this. Drop this.\nNext.\n";
    let p = text.find("Drop this.").expect("there");
    assert_eq!(
        remove(text, p, p + "Drop this.".len()),
        "Keep this.\nNext.\n"
    );
    let text = "Before.\n\nA paragraph that goes.\n\nAfter.\n";
    let p = text.find("A paragraph").expect("there");
    assert_eq!(
        remove(text, p, p + "A paragraph that goes.".len()),
        "Before.\n\nAfter.\n"
    );
}

#[test]
fn the_kept_skills_named_from_reflow2s_are_read_from_reflow2s_names() {
    let doc = read(&crate_dir().join("../../docs/skill-text-changes.md"));
    let all = changes(&doc);
    for (ours, theirs) in [
        ("where-does-it-go", "onboarding"),
        ("build-gate", "ci-gate"),
    ] {
        let change = all
            .iter()
            .find(|c| c.target == format!("skills/{ours}/SKILL.md"))
            .expect("the document changes it");
        assert!(reflow2_file(change).ends_with(format!("skills/{theirs}/SKILL.md")));
    }
}
