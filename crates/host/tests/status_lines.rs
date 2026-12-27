//! Each interface document and detailed design says whether its module holds code, and this test reads it
//! (docs/checks.md, section 3).
//!
//! On 2026-12-14, sixteen of the seventeen interface documents still said that no code existed, while thirteen of
//! the fourteen modules held code: the sentence was written before building began and nothing ever read it again.
//! A document's word on what is built is now one line, in one form, that this test reads and compares with the
//! module's source, both ways.
//!
//! The line is the paragraph right under a document's status paragraph. It reads one of these ways:
//!
//! ```text
//! **Built:** `store` holds code, since build 1 of 8.
//! **Built:** `hub` holds code, since build 4 of 8. More of this document comes in build 8 of 8: what comes.
//! **Not built:** `name` holds no code. Planned for build 7 of 8.
//! ```
//!
//! What is held:
//!
//! - every interface document and every detailed design carries the line, once, right under its status paragraph;
//! - the modules it names are the ones the index of the detailed designs gives that document
//!   (`docs/detailed-design/README.md`, the one place a document is tied to its module), and each is a crate;
//! - it says "Built" only while each of those modules holds code, and "Not built" only while none does;
//! - a build it names is one of the eight; "since" is no later than the build under way, which `AGENTS.md` states
//!   in one line, and a build said to be still to come is no earlier than it. So when a build is closed and that
//!   line moves on, every document that still says something comes in the closed build fails until it is read again;
//! - the sentence that said no code existed stands in no document under `docs/`;
//! - a document that moved to the repository of shared modules with its module leaves a page here, with its line and a
//!   link, and the document is there at the commit flo2-core is built with (since 2026-12-27).
//!
//! What is not held, because the code does not say it: that the build named after "since" is the one the module's
//! first code came in, and that a document with no "More of this document comes" has everything it describes
//! built. The line says the module holds code; it does not say the document has been compared with it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

/// The number of builds the design plans.
const BUILDS: u32 = 8;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()))
}

/// What a document's line says.
#[derive(Debug, PartialEq, Eq)]
struct Line {
    /// Whether it says its modules hold code.
    built: bool,
    /// The modules it names, in its order.
    modules: Vec<String>,
    /// "since build N" of a built line.
    since: Option<u32>,
    /// The builds still to come that it names: "More of this document comes in", or "Planned for".
    to_come: Vec<u32>,
}

/// The paragraphs of a document, each with its lines joined by one space.
fn paragraphs(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut one = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !one.is_empty() {
                all.push(one.join(" "));
                one.clear();
            }
        } else {
            one.push(line.trim());
        }
    }
    if !one.is_empty() {
        all.push(one.join(" "));
    }
    all
}

fn opens_a_line(paragraph: &str) -> bool {
    paragraph.starts_with("**Built:**") || paragraph.starts_with("**Not built:**")
}

/// A list of names as the line writes it: `` `a` ``, `` `a` and `b` ``, or `` `a`, `b` and `c` ``.
fn names(list: &str) -> Result<Vec<String>, String> {
    let pieces: Vec<&str> = list.split('`').collect();
    // `a` and `b` splits into "", a, " and ", b, "": the names are the odd pieces, the joins the even ones between.
    if pieces.len() < 3
        || pieces.len().is_multiple_of(2)
        || !pieces[0].is_empty()
        || !pieces[pieces.len() - 1].is_empty()
    {
        return Err(format!(
            "`{list}` is not a list of module names, each between backticks"
        ));
    }
    let found: Vec<String> = pieces
        .iter()
        .skip(1)
        .step_by(2)
        .map(|name| (*name).to_string())
        .collect();
    let last_join = pieces.len() - 3;
    for at in (2..pieces.len() - 1).step_by(2) {
        let wanted = if at == last_join { " and " } else { ", " };
        if pieces[at] != wanted {
            return Err(format!(
                "the names of `{list}` are joined by `{}` where `{wanted}` is written",
                pieces[at]
            ));
        }
    }
    if found
        .iter()
        .any(|name| name.is_empty() || name.contains(' '))
    {
        return Err(format!(
            "`{list}` holds something that is not a module's name"
        ));
    }
    Ok(found)
}

/// A list of builds as the line writes it, after "build" or "builds": `6`, `6 and 7`, or `6, 7 and 8`.
fn builds(list: &str) -> Result<Vec<u32>, String> {
    let (written, plural) = match list.strip_prefix("builds ") {
        Some(rest) => (rest, true),
        None => (
            list.strip_prefix("build ")
                .ok_or_else(|| format!("`{list}` does not begin with `build`"))?,
            false,
        ),
    };
    let mut found = Vec::new();
    for part in written.split(", ") {
        for number in part.split(" and ") {
            found.push(
                number
                    .parse::<u32>()
                    .map_err(|_| format!("`{number}` is not a build's number in `{list}`"))?,
            );
        }
    }
    if plural != (found.len() > 1) {
        return Err(format!(
            "`{list}` says `build` for several or `builds` for one"
        ));
    }
    if found.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(format!(
            "the builds of `{list}` are not in rising order, each once"
        ));
    }
    Ok(found)
}

fn holds(count: usize) -> &'static str {
    if count == 1 { "holds" } else { "hold" }
}

/// Read one line, in the forms the module's note gives. Any other wording is refused, so that a line a person can
/// read as saying one thing is never read here as saying another.
fn read_line(paragraph: &str) -> Result<Line, String> {
    let of_eight = format!(" of {BUILDS}");
    if let Some(rest) = paragraph.strip_prefix("**Built:** ") {
        let (list, rest) = rest
            .split_once(" code, since ")
            .ok_or_else(|| "a built line reads `… holds code, since build N of 8.`".to_string())?;
        let (list, verb) = list
            .rsplit_once(' ')
            .ok_or_else(|| "a built line names its modules".to_string())?;
        let modules = names(list)?;
        if verb != holds(modules.len()) {
            return Err(format!(
                "`{verb}` is written where `{}` belongs",
                holds(modules.len())
            ));
        }
        let (since, rest) = rest
            .split_once(&format!("{of_eight}."))
            .ok_or_else(|| format!("`since build N` is followed by `{of_eight}.`"))?;
        let since = builds(since)?;
        if since.len() != 1 {
            return Err("a module holds code since one build".to_string());
        }
        let to_come = if rest.is_empty() {
            Vec::new()
        } else {
            let rest = rest
                .strip_prefix(" More of this document comes in ")
                .ok_or_else(|| {
                    "after `since build N of 8.` only `More of this document comes in …` may follow"
                        .to_string()
                })?;
            let (list, what) = rest.split_once(&format!("{of_eight}: ")).ok_or_else(|| {
                format!("the builds to come are followed by `{of_eight}: ` and what comes")
            })?;
            if what.len() < 2 || !what.ends_with('.') {
                return Err("what comes is said in words, ending with a full stop".to_string());
            }
            builds(list)?
        };
        return Ok(Line {
            built: true,
            modules,
            since: Some(since[0]),
            to_come,
        });
    }
    if let Some(rest) = paragraph.strip_prefix("**Not built:** ") {
        let (list, rest) = rest.split_once(" no code. Planned for ").ok_or_else(|| {
            "a not-built line reads `… holds no code. Planned for build N of 8.`".to_string()
        })?;
        let (list, verb) = list
            .rsplit_once(' ')
            .ok_or_else(|| "a not-built line names its modules".to_string())?;
        let modules = names(list)?;
        if verb != holds(modules.len()) {
            return Err(format!(
                "`{verb}` is written where `{}` belongs",
                holds(modules.len())
            ));
        }
        let planned = rest.strip_suffix(&format!("{of_eight}.")).ok_or_else(|| {
            format!("`Planned for build N` is followed by `{of_eight}.` and nothing more")
        })?;
        let planned = builds(planned)?;
        if planned.len() != 1 {
            return Err("a module is planned for one build".to_string());
        }
        return Ok(Line {
            built: false,
            modules,
            since: None,
            to_come: planned,
        });
    }
    Err("the line begins `**Built:** ` or `**Not built:** `".to_string())
}

/// The line of one document: the paragraph right under its status paragraph, and no other paragraph like it.
fn line_of(text: &str) -> Result<Line, String> {
    let all = paragraphs(text);
    let status = all
        .iter()
        .position(|paragraph| paragraph.starts_with("**Status"))
        .ok_or_else(|| "it has no status paragraph".to_string())?;
    let lines = all
        .iter()
        .filter(|paragraph| opens_a_line(paragraph))
        .count();
    if lines != 1 {
        return Err(format!(
            "it carries the line {lines} times, and once is meant"
        ));
    }
    match all.get(status + 1) {
        Some(paragraph) if opens_a_line(paragraph) => read_line(paragraph),
        _ => Err("its line is not the paragraph right under its status paragraph".to_string()),
    }
}

/// What is wrong with one document's line, given the modules the index gives the document, which modules hold
/// code, and the build under way. Empty when nothing is.
fn faults(
    line: &Line,
    indexed: &[String],
    holds_code: &dyn Fn(&str) -> bool,
    under_way: u32,
) -> Vec<String> {
    let mut found = Vec::new();
    let mut named = line.modules.clone();
    let mut given = indexed.to_vec();
    named.sort();
    given.sort();
    if named != given {
        found.push(format!(
            "it names {:?}, and the index gives it {:?}",
            line.modules, indexed
        ));
    }
    for module in &line.modules {
        match (line.built, holds_code(module)) {
            (true, false) => found.push(format!("it says built, and `{module}` holds no code")),
            (false, true) => found.push(format!("it says not built, and `{module}` holds code")),
            _ => {}
        }
    }
    for build in line.since.iter().chain(line.to_come.iter()) {
        if !(1..=BUILDS).contains(build) {
            found.push(format!("it names build {build}, and there are {BUILDS}"));
        }
    }
    if let Some(since) = line.since {
        if since > under_way {
            found.push(format!(
                "it says since build {since}, and the build under way is {under_way}"
            ));
        }
        if line.to_come.iter().any(|build| *build < since) {
            found.push(format!(
                "it says more comes in a build before build {since}, the one it holds code since"
            ));
        }
    }
    for build in &line.to_come {
        if *build < under_way {
            found.push(format!(
                "it says something comes in build {build}, which is closed: the build under way is {under_way}"
            ));
        }
    }
    found
}

/// The index's rows: each document's file name, with the modules that provide it. A detailed design is its row's
/// module's; an interface document is the row's module's, with any module named in the cell before its link.
fn index(readme: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in readme.lines().filter(|line| line.starts_with("| ")) {
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 4 {
            continue;
        }
        let Ok(number) = cells[0].parse::<u32>() else {
            continue;
        };
        let module = names(cells[1]).map_err(|why| format!("row {number} of the index: {why}"))?;
        if module.len() != 1 {
            return Err(format!(
                "row {number} of the index names {} modules",
                module.len()
            ));
        }
        let module = module[0].clone();
        found.insert(
            format!("detailed-design/{number:02}-{module}.md"),
            vec![module.clone()],
        );
        // Walk the last cell: a name between backticks joins the next link's modules; a link closes them.
        let mut with: Vec<String> = Vec::new();
        let mut rest = cells[3];
        loop {
            let tick = rest.find('`');
            let link = rest.find("](../interfaces/");
            match (tick, link) {
                (Some(tick), link) if link.is_none_or(|link| tick < link) => {
                    let after = &rest[tick + 1..];
                    let end = after
                        .find('`')
                        .ok_or_else(|| format!("row {number} of the index: an open backtick"))?;
                    with.push(after[..end].to_string());
                    rest = &after[end + 1..];
                }
                (_, Some(link)) => {
                    let after = &rest[link + "](../".len()..];
                    let end = after
                        .find(')')
                        .ok_or_else(|| format!("row {number} of the index: an open link"))?;
                    let mut modules = vec![module.clone()];
                    modules.append(&mut with);
                    if found.insert(after[..end].to_string(), modules).is_some() {
                        return Err(format!("the index gives `{}` twice", &after[..end]));
                    }
                    rest = &after[end + 1..];
                }
                _ => break,
            }
        }
    }
    Ok(found)
}

/// The build under way, from the one line that states it.
fn build_under_way(agents: &str) -> Result<u32, String> {
    let opening = "**The build under way is build ";
    let mut found = agents
        .match_indices(opening)
        .map(|(at, _)| &agents[at + opening.len()..]);
    let (Some(after), None) = (found.next(), found.next()) else {
        return Err(format!(
            "AGENTS.md states the build under way once, as `{opening}N of {BUILDS}.**`"
        ));
    };
    let (number, _) = after
        .split_once(&format!(" of {BUILDS}.**"))
        .ok_or_else(|| format!("the build under way is followed by ` of {BUILDS}.**`"))?;
    let number = number
        .parse::<u32>()
        .map_err(|_| format!("`{number}` is not a build's number"))?;
    if !(1..=BUILDS).contains(&number) {
        return Err(format!(
            "the build under way is {number}, and there are {BUILDS}"
        ));
    }
    Ok(number)
}

/// Whether a source text holds code: a line that is not blank, a comment or an attribute.
fn is_code(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .any(|line| !line.is_empty() && !line.starts_with("//") && !line.starts_with('#'))
}

fn files_under(folder: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{} cannot be listed: {e}", folder.display()));
    for entry in entries {
        let path = entry.expect("a folder entry can be read").path();
        if path.is_dir() {
            files_under(&path, extension, out);
        } else if path.extension().is_some_and(|ext| ext == extension) {
            out.push(path);
        }
    }
}

/// Whether a module's source holds code. A module with no crate holds none.
fn module_holds_code(root: &Path, module: &str) -> bool {
    let folders = the_modules::crate_folders(root);
    let Some(source) = folders.get(module).map(|folder| folder.join("src")) else {
        return false;
    };
    if !source.is_dir() {
        return false;
    }
    let mut files = Vec::new();
    files_under(&source, "rs", &mut files);
    files.iter().any(|file| is_code(&read(file)))
}

/// The modules: the folders of `crates/`, and the shared ones.
fn modules(root: &Path) -> Vec<String> {
    the_modules::crate_folders(root).into_keys().collect()
}

/// The documents that carry the line: every interface document, and every detailed design (the files of
/// `docs/detailed-design/` whose name begins with a number), each as `folder/file`.
fn documents(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for folder in ["interfaces", "detailed-design"] {
        let mut files = Vec::new();
        files_under(&root.join("docs").join(folder), "md", &mut files);
        for file in files {
            let name = file
                .file_name()
                .expect("a file has a name")
                .to_string_lossy()
                .into_owned();
            if name.starts_with(|first: char| first.is_ascii_digit()) {
                found.push(format!("{folder}/{name}"));
            }
        }
    }
    found.sort();
    found
}

/// The sentence the documents carried from before building began, put together here so that no file holds it.
fn the_old_sentence() -> String {
    ["no", "code", "exists"].join(" ")
}

/// Whether a text says it, in any case and across a line's end.
fn says_the_old_sentence(text: &str) -> bool {
    let flat = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    flat.contains(&the_old_sentence())
}

#[test]
fn every_document_says_what_its_modules_hold() {
    let root = workspace_root();
    let under_way =
        build_under_way(&read(&root.join("AGENTS.md"))).unwrap_or_else(|why| panic!("{why}"));
    let index = index(&read(&root.join("docs/detailed-design/README.md")))
        .unwrap_or_else(|why| panic!("{why}"));
    let documents = documents(&root);
    assert!(
        documents.len() >= 31,
        "only {} documents were found; the folders may have moved",
        documents.len()
    );
    let holds_code = |module: &str| module_holds_code(&root, module);
    let mut wrong = Vec::new();
    for document in &documents {
        let Some(indexed) = index.get(document) else {
            wrong.push(format!(
                "{document}: the index of the detailed designs does not name it"
            ));
            continue;
        };
        match line_of(&read(&root.join("docs").join(document))) {
            Err(why) => wrong.push(format!("{document}: {why}")),
            Ok(line) => {
                wrong.extend(
                    faults(&line, indexed, &holds_code, under_way)
                        .into_iter()
                        .map(|why| format!("{document}: {why}")),
                );
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} status lines do not hold:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_index_names_every_module_and_only_documents_that_exist() {
    let root = workspace_root();
    let index = index(&read(&root.join("docs/detailed-design/README.md")))
        .unwrap_or_else(|why| panic!("{why}"));
    let documents = documents(&root);
    let mut wrong = Vec::new();
    for document in index.keys() {
        if !documents.contains(document) {
            wrong.push(format!("the index names `{document}`, which is not a file"));
        }
    }
    let modules = modules(&root);
    for module in &modules {
        let ending = format!("-{module}.md");
        if !index
            .keys()
            .any(|document| document.starts_with("detailed-design/") && document.ends_with(&ending))
        {
            wrong.push(format!(
                "`{module}` is a crate with no detailed design in the index"
            ));
        }
    }
    for (document, named) in &index {
        for module in named {
            if !modules.contains(module) {
                wrong.push(format!(
                    "the index gives `{document}` to `{module}`, which is not a crate"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_document_that_moved_with_its_module_is_there_and_one_whose_module_is_here_has_not_moved() {
    let root = workspace_root();
    let index = index(&read(&root.join("docs/detailed-design/README.md")))
        .unwrap_or_else(|why| panic!("{why}"));
    let shared = the_modules::shared(&root);
    let mut wrong = Vec::new();
    for (document, modules) in &index {
        let path = root.join("docs").join(document);
        let place = the_modules::moved_to(&read(&path)).map(str::to_string);
        let away = modules.iter().all(|module| shared.contains_key(module));
        match (place, away) {
            (Some(place), true) => {
                if place != format!("docs/{document}") {
                    wrong.push(format!("{document} leads to {place}, and keeps its place there"));
                }
                let there = the_modules::document(&root, &path);
                if the_modules::moved_to(&there).is_some() || there.lines().count() < 50 {
                    wrong.push(format!("{document} leads to a page that is not the document"));
                }
            }
            (None, false) => {}
            (Some(_), false) => wrong.push(format!(
                "{document} says it moved, and {modules:?} are not all shared"
            )),
            (None, true) => wrong.push(format!(
                "{document} stands here, and {modules:?} moved to {}: leave the link in its place, so that the \
                 document is written once",
                the_modules::SHARED
            )),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_document_says_that_no_code_exists() {
    let root = workspace_root();
    assert!(
        modules(&root)
            .iter()
            .any(|module| module_holds_code(&root, module)),
        "no module holds code"
    );
    let mut files = Vec::new();
    files_under(&root.join("docs"), "md", &mut files);
    files.sort();
    assert!(
        files.len() >= 30,
        "only {} documents were found under docs/",
        files.len()
    );
    let saying: Vec<String> = files
        .iter()
        .filter(|file| says_the_old_sentence(&read(file)))
        .map(|file| {
            file.strip_prefix(&root)
                .unwrap_or(file)
                .display()
                .to_string()
        })
        .collect();
    assert!(
        saying.is_empty(),
        "these documents still say that {}:\n{}",
        the_old_sentence(),
        saying.join("\n")
    );
}

#[test]
fn a_line_is_read_in_each_of_its_forms() {
    let line =
        read_line("**Built:** `store` holds code, since build 1 of 8.").expect("the plain form");
    assert_eq!(
        line,
        Line {
            built: true,
            modules: vec!["store".to_string()],
            since: Some(1),
            to_come: Vec::new()
        }
    );

    let line = read_line(
        "**Built:** `tools`, `callpath` and `host` hold code, since build 1 of 8. More of this document comes in \
         builds 6, 7 and 8 of 8: the lessons (build 6); the rest.",
    )
    .expect("the form with more to come");
    assert_eq!(line.modules, ["tools", "callpath", "host"]);
    assert_eq!(line.to_come, [6, 7, 8]);

    let line = read_line("**Not built:** `plugin` holds no code. Planned for build 6 of 8.")
        .expect("the not-built form");
    assert_eq!(
        line,
        Line {
            built: false,
            modules: vec!["plugin".to_string()],
            since: None,
            to_come: vec![6]
        }
    );
}

#[test]
fn any_other_wording_is_refused() {
    for other in [
        "**Built:** yes.",
        "**Built:** `store` holds code.",
        "**Built:** `store` hold code, since build 1 of 8.",
        "**Built:** `store` and `graph` holds code, since build 1 of 8.",
        "**Built:** store holds code, since build 1 of 8.",
        "**Built:** `store` holds code, since build one of 8.",
        "**Built:** `store` holds code, since build 1 of 9.",
        "**Built:** `store` holds code, since build 1 of 8. It is all built.",
        "**Built:** `store` holds code, since build 1 of 8. More of this document comes in build 8 of 8.",
        "**Built:** `store` holds code, since build 1 of 8. More of this document comes in builds 8 of 8: more.",
        "**Built:** `store` holds code, since build 1 of 8. More of this document comes in builds 8 and 7 of 8: more.",
        "**Built:** `a`, `b`, `c` hold code, since build 1 of 8.",
        "**Not built:** `plugin` holds no code.",
        "**Not built:** `plugin` holds no code. Planned for build 6 of 8. Perhaps.",
    ] {
        assert!(read_line(other).is_err(), "`{other}` was read as a line");
    }
}

#[test]
fn the_line_sits_once_right_under_the_status_paragraph() {
    let line = "**Built:** `store` holds code, since build 1 of 8.";
    let good = format!(
        "# A document\n\n**Status: agreed.** It says\nsomething.\n\n{line}\n\nIt is built on more.\n"
    );
    assert!(line_of(&good).is_ok());
    let wrapped = good.replace("code, since", "code,\nsince");
    assert!(
        line_of(&wrapped).is_ok(),
        "a line may run over two lines of the file"
    );

    let none = "# A document\n\n**Status: agreed.**\n\nIt is built on more.\n";
    assert!(line_of(none).is_err());
    let lower = format!("# A document\n\n**Status: agreed.**\n\nIt is built on more.\n\n{line}\n");
    assert!(line_of(&lower).is_err());
    let twice = format!("{good}\n{line}\n");
    assert!(line_of(&twice).is_err());
    let no_status = format!("# A document\n\n{line}\n");
    assert!(line_of(&no_status).is_err());
}

#[test]
fn a_line_and_the_code_that_disagree_are_found_both_ways() {
    let indexed = vec!["store".to_string()];
    let with_code = |_: &str| true;
    let without = |_: &str| false;
    let built = read_line("**Built:** `store` holds code, since build 1 of 8.").expect("a line");
    let not_built = read_line("**Not built:** `store` holds no code. Planned for build 6 of 8.")
        .expect("a line");

    assert!(faults(&built, &indexed, &with_code, 5).is_empty());
    assert!(faults(&not_built, &indexed, &without, 5).is_empty());
    assert_eq!(
        faults(&built, &indexed, &without, 5).len(),
        1,
        "built is said, and no code is held"
    );
    assert_eq!(
        faults(&not_built, &indexed, &with_code, 5).len(),
        1,
        "not built is said, and code is held"
    );
}

#[test]
fn a_line_that_names_other_modules_than_the_index_is_found() {
    let with_code = |_: &str| true;
    let line =
        read_line("**Built:** `tools` and `host` hold code, since build 1 of 8.").expect("a line");
    let same = vec!["host".to_string(), "tools".to_string()];
    assert!(
        faults(&line, &same, &with_code, 5).is_empty(),
        "the order of the names is free"
    );
    let more = vec![
        "tools".to_string(),
        "callpath".to_string(),
        "host".to_string(),
    ];
    assert_eq!(faults(&line, &more, &with_code, 5).len(), 1);
    let fewer = vec!["tools".to_string()];
    assert_eq!(faults(&line, &fewer, &with_code, 5).len(), 1);
}

#[test]
fn a_build_that_is_closed_or_not_begun_is_found() {
    let indexed = vec!["hub".to_string()];
    let with_code = |_: &str| true;
    let without = |_: &str| false;
    let line = read_line(
        "**Built:** `hub` holds code, since build 4 of 8. More of this document comes in builds 6 and 8 of 8: more.",
    )
    .expect("a line");
    assert!(faults(&line, &indexed, &with_code, 5).is_empty());
    assert!(
        faults(&line, &indexed, &with_code, 6).is_empty(),
        "the build under way may still bring something"
    );
    assert_eq!(
        faults(&line, &indexed, &with_code, 7).len(),
        1,
        "build 6 is closed and the line still waits for it"
    );
    assert_eq!(
        faults(&line, &indexed, &with_code, 3).len(),
        1,
        "it holds code since a build not begun"
    );

    let backwards = read_line(
        "**Built:** `hub` holds code, since build 4 of 8. More of this document comes in build 3 of 8: more.",
    )
    .expect("a line");
    assert_eq!(
        faults(&backwards, &indexed, &with_code, 2).len(),
        2,
        "since a build not begun, and more before it"
    );

    let planned =
        read_line("**Not built:** `hub` holds no code. Planned for build 4 of 8.").expect("a line");
    assert!(faults(&planned, &indexed, &without, 4).is_empty());
    assert_eq!(
        faults(&planned, &indexed, &without, 5).len(),
        1,
        "planned for a build that is closed"
    );

    let ninth = Line {
        built: true,
        modules: vec!["hub".to_string()],
        since: Some(4),
        to_come: vec![9],
    };
    assert_eq!(faults(&ninth, &indexed, &with_code, 5).len(), 1);
}

#[test]
fn the_index_is_read_row_by_row() {
    let readme = "\
| # | Module | Built on | Interface documents it provides |
|---|---|---|---|
| 3 | `graph` | `store`, `schema` | [3](../interfaces/03-a.md), [4](../interfaces/04-b.md) |
| 11 | `tools` | every module | [7, a tool](../interfaces/07-c.md), and with `callpath` and `host` [10](../interfaces/10-d.md) |
";
    let rows = index(readme).expect("the rows are read");
    assert_eq!(rows["detailed-design/03-graph.md"], ["graph"]);
    assert_eq!(rows["interfaces/03-a.md"], ["graph"]);
    assert_eq!(rows["interfaces/04-b.md"], ["graph"]);
    assert_eq!(rows["detailed-design/11-tools.md"], ["tools"]);
    assert_eq!(rows["interfaces/07-c.md"], ["tools"]);
    assert_eq!(rows["interfaces/10-d.md"], ["tools", "callpath", "host"]);
    assert_eq!(rows.len(), 6);

    let twice = format!("{readme}| 12 | `callpath` | `tools` | [9](../interfaces/03-a.md) |\n");
    assert!(index(&twice).is_err(), "one document given to two rows");
}

#[test]
fn the_build_under_way_is_stated_once() {
    assert_eq!(
        build_under_way("Building.\n\n**The build under way is build 5 of 8.** More.\n"),
        Ok(5)
    );
    assert!(build_under_way("Building is under way.").is_err());
    assert!(build_under_way("**The build under way is build 9 of 8.**").is_err());
    assert!(build_under_way("**The build under way is build five of 8.**").is_err());
    let twice = "**The build under way is build 5 of 8.** **The build under way is build 6 of 8.**";
    assert!(build_under_way(twice).is_err());
}

#[test]
fn code_is_told_from_comments_and_attributes() {
    assert!(!is_code(
        "//! A module's note.\n\n// A comment.\n#![forbid(unsafe_code)]\n"
    ));
    assert!(is_code("//! A module's note.\n\npub mod flowdown;\n"));
    assert!(says_the_old_sentence(
        &["It says so. No code", "exists."].join("\n")
    ));
    assert!(!says_the_old_sentence("No code existed then."));
}
