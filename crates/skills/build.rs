//! Embeds the kept skill texts and the opening instructions when the program is built, and refuses to build when
//! one of them is wrong (detailed design 10, sections 2 and 5).
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/build.rs`: each folder under `texts/skills` holds one skill's
//! `SKILL.md`, whose frontmatter gives its name, description, summary, audience and short trigger; the name must be
//! the folder's; the local and hosted marking must be well formed. Added here (choice S2): no text, and not the
//! opening instructions or the pointer, names in backquotes a tool of reflow2's that is not listed. Listed are the
//! 74 kept tools (`crates/tools/list.json`), the 30 names `draw_edges` takes as items (`crates/tools/link_tools.json`)
//! and the argument names of `src/check.rs`; reflow2's tool names are its 200
//! (`crates/tools/tests/captured/reflow2_tool_names.json`). The build reads those three files and uses no module.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

// The marking and the checks, read from the files the crate reads them from, so that the build and the program
// cannot disagree. The build uses only the markers of `variants`, through `check::problems`.
#[allow(dead_code)]
#[path = "src/variants.rs"]
mod variants;

#[path = "src/check.rs"]
mod check;

fn main() {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let texts = dir.join("texts");
    let kit = texts.join("skills");
    let tools = dir
        .parent()
        .expect("the crate sits in crates/")
        .join("tools");
    println!("cargo:rerun-if-changed={}", texts.display());
    println!("cargo:rerun-if-changed={}", kit.display());

    let reflow2 = names(
        &tools.join("tests/captured/reflow2_tool_names.json"),
        "names",
    );
    let mut listed = names(&tools.join("list.json"), "tools");
    listed.extend(names(&tools.join("link_tools.json"), "tools"));
    listed.extend(check::ARGUMENTS.iter().map(|(name, _)| (*name).to_string()));

    let mut skills: Vec<(Front, PathBuf)> = Vec::new();
    let entries = std::fs::read_dir(&kit)
        .unwrap_or_else(|e| panic!("skills: cannot read {}: {e}", kit.display()));
    for entry in entries {
        let folder = entry.expect("a readable folder entry").path();
        if !folder.is_dir() {
            continue;
        }
        let file = folder.join("SKILL.md");
        assert!(
            file.exists(),
            "skills: {} has no SKILL.md",
            folder.display()
        );
        println!("cargo:rerun-if-changed={}", file.display());
        let text = read(&file);
        let marking = check::problems(&text);
        assert!(
            marking.is_empty(),
            "skills: {} has a malformed local and hosted marking (src/variants.rs): {}",
            file.display(),
            marking.join("; ")
        );
        refuse_unlisted(&file, &text, &reflow2, &listed);
        let front = frontmatter(&text, &file);
        let folder_name = folder
            .file_name()
            .and_then(|s| s.to_str())
            .expect("a folder name in UTF-8")
            .to_string();
        assert_eq!(
            front.name, folder_name,
            "skills: the skill name {:?} is not its folder's, {folder_name:?}",
            front.name
        );
        skills.push((front, file));
    }
    assert!(
        !skills.is_empty(),
        "skills: no skill under {}",
        kit.display()
    );
    skills.sort_by(|a, b| a.0.name.cmp(&b.0.name));

    for name in ["AGENTS.md", "POINTER.md"] {
        let file = texts.join(name);
        assert!(file.exists(), "skills: {} is missing", file.display());
        println!("cargo:rerun-if-changed={}", file.display());
        refuse_unlisted(&file, &read(&file), &reflow2, &listed);
    }

    let mut out = String::from(
        "// Written by build.rs from texts/skills: do not edit.\nstatic SKILLS: &[Skill] = &[\n",
    );
    for (f, file) in &skills {
        writeln!(
            out,
            "    Skill {{ name: {:?}, description: {:?}, summary: {:?}, audience: {:?}, use_when: {:?}, body: \
             include_str!({:?}) }},",
            f.name,
            f.description,
            f.summary,
            f.audience,
            f.use_when,
            file.display().to_string()
        )
        .expect("a write to a String");
    }
    out.push_str("];\n");
    let dest = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("texts.rs");
    std::fs::write(&dest, out).expect("the embedded texts are written");
}

fn read(file: &Path) -> String {
    std::fs::read_to_string(file)
        .unwrap_or_else(|e| panic!("skills: cannot read {}: {e}", file.display()))
}

/// The `name` of each entry of the list `key` in a JSON file.
fn names(file: &Path, key: &str) -> BTreeSet<String> {
    println!("cargo:rerun-if-changed={}", file.display());
    let value: serde_json::Value = serde_json::from_str(&read(file))
        .unwrap_or_else(|e| panic!("skills: {} is not JSON: {e}", file.display()));
    let list = value[key]
        .as_array()
        .unwrap_or_else(|| panic!("skills: {} has no list {key:?}", file.display()));
    let out: BTreeSet<String> = list
        .iter()
        .map(|v| v.as_str().or_else(|| v["name"].as_str()))
        .map(|n| {
            n.unwrap_or_else(|| panic!("skills: an entry of {} has no name", file.display()))
                .to_string()
        })
        .collect();
    assert!(!out.is_empty(), "skills: {} lists no name", file.display());
    out
}

/// Fails the build on a text naming a tool that is not listed: which text and which name (detailed design 10,
/// section 5).
fn refuse_unlisted(file: &Path, text: &str, reflow2: &BTreeSet<String>, listed: &BTreeSet<String>) {
    let found = check::unlisted(text, reflow2, listed);
    assert!(
        found.is_empty(),
        "skills: {} names a tool that is not listed (interface 16, rule 3): {}",
        file.display(),
        found
            .iter()
            .map(|(line, name)| format!("`{name}` at line {line}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// What a skill's frontmatter says.
struct Front {
    name: String,
    description: String,
    summary: String,
    audience: String,
    use_when: String,
}

/// `name` and `description`, and `summary`, `audience` and `use_when` inside `metadata`, as reflow2's build reads
/// them, with its refusals: each is there, the audience is one of three, the summary is a line for a person, and
/// the trigger is one to eight words.
fn frontmatter(text: &str, file: &Path) -> Front {
    let body = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(front, _)| front)
        .unwrap_or_else(|| panic!("skills: {} has no frontmatter", file.display()));
    let (mut name, mut description, mut summary, mut audience, mut use_when) =
        (None, None, None, None, None);
    for line in body.lines() {
        if let Some(v) = line.strip_prefix("name:") {
            name = Some(v.trim().trim_matches('"').to_string());
        } else if let Some(v) = line.strip_prefix("description:") {
            description = Some(v.trim().trim_matches('"').to_string());
        } else if let Some(v) = line.strip_prefix("metadata:") {
            summary = metadata_field(v, "summary");
            audience = metadata_field(v, "audience");
            use_when = metadata_field(v, "use_when");
        }
    }
    let missing = |what: &str| -> String { panic!("skills: {} has no {what}", file.display()) };
    let name = name.unwrap_or_else(|| missing("name"));
    let description = description.unwrap_or_else(|| missing("description"));
    let summary = summary.unwrap_or_else(|| missing("summary"));
    let audience = audience.unwrap_or_else(|| missing("audience"));
    let use_when = use_when.unwrap_or_else(|| missing("use_when"));
    assert!(
        !description.is_empty(),
        "skills: {} has an empty description",
        file.display()
    );
    assert!(
        matches!(audience.as_str(), "anyone" | "operator" | "agent"),
        "skills: {} audience must be anyone, operator or agent, not {audience:?}",
        file.display()
    );
    assert!(
        !summary.starts_with("Use ") && summary.len() <= 120,
        "skills: {} summary must be a line for a person (no 'Use when', at most 120 characters)",
        file.display()
    );
    let words = use_when.split_whitespace().count();
    assert!(
        (1..=8).contains(&words) && !use_when.starts_with("Use "),
        "skills: {} use_when must be one to eight words saying when, not {use_when:?}",
        file.display()
    );
    Front {
        name,
        description,
        summary,
        audience,
        use_when,
    }
}

/// A scalar out of the one-line `metadata: {…}` map, quoted or bare (reflow2's `metadata_field`).
fn metadata_field(map: &str, key: &str) -> Option<String> {
    let start = map.find(&format!("{key}:"))? + key.len() + 1;
    let rest = map[start..].trim_start();
    if let Some(quoted) = rest.strip_prefix('"') {
        Some(quoted.split('"').next()?.to_string())
    } else {
        Some(
            rest.trim_end_matches('}')
                .split(',')
                .next()?
                .trim()
                .to_string(),
        )
    }
}
