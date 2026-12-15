//! A record-type or link-type name in a module's source comes from `schema`'s table.
//!
//! `schema` keeps the name of every record type and link type once, as a constant
//! (`crates/schema/src/names.rs`, choice S5 of detailed design 2), and its own test ties each
//! constant to a type the schema files declare. That only protects the code if the code uses the
//! constants: a name written out as a literal can drift from the files and nothing fails until a
//! write is refused at run time. This file reads every module's source, by Rust's own tokens, and
//! fails on a string literal that is exactly a declared name. It also fails on a constant whose whole
//! value is one of the table's (`const DECISION: &str = names::record::DECISION;`): a second name for
//! one type, which `kinds` and `exchange` kept 44 of until 2026-12-15.
//!
//! Read: every `.rs` file under a module's `src/`. Not read: the table itself; code that is only
//! built for tests (an item under `#[cfg(test)]` or `#[test]`, and a file such an item names with
//! `mod name;`); attributes, which hold the documentation; and the `tests/` and `examples/`
//! folders, which may write a name out. A longer text that contains a name is not a name.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

/// The text of a plain string literal, when the token is one and nothing in it is escaped.
fn plain_string(tree: &TokenTree) -> Option<String> {
    let TokenTree::Literal(literal) = tree else {
        return None;
    };
    let written = literal.to_string();
    let inner = written.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains('\\')).then(|| inner.to_string())
}

fn is_punct(tree: Option<&TokenTree>, c: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn is_ident(tree: Option<&TokenTree>, word: &str) -> bool {
    matches!(tree, Some(TokenTree::Ident(i)) if i == word)
}

/// Each declared name and the constant that holds it, read from the table's own source:
/// `"Requirement"` to `names::record::REQUIREMENT`.
fn table(source: &str) -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    let top: Vec<TokenTree> = source
        .parse::<TokenStream>()
        .expect("the table is Rust source")
        .into_iter()
        .collect();
    for (at, tree) in top.iter().enumerate() {
        let (TokenTree::Ident(kind), Some(TokenTree::Group(body))) = (tree, top.get(at + 1)) else {
            continue;
        };
        if !(is_ident(at.checked_sub(1).and_then(|b| top.get(b)), "mod")
            && (kind == "record" || kind == "link"))
        {
            continue;
        }
        let inner: Vec<TokenTree> = body.stream().into_iter().collect();
        for (i, word) in inner.iter().enumerate() {
            if !is_ident(Some(word), "const") {
                continue;
            }
            let Some(TokenTree::Ident(constant)) = inner.get(i + 1) else {
                continue;
            };
            let equals = (i + 2..inner.len()).find(|&j| is_punct(inner.get(j), '='));
            let Some(value) = equals.and_then(|j| inner.get(j + 1)).and_then(plain_string) else {
                continue;
            };
            names.insert(value, format!("names::{kind}::{constant}"));
        }
    }
    names
}

/// What reading one file found.
#[derive(Default)]
struct Read {
    /// Each literal that is a declared name: its line, and the name.
    written_out: Vec<(usize, String)>,
    /// Each constant whose whole value is one of the table's: its line, its own name, and the table's.
    second_names: Vec<(usize, String, String)>,
    /// The modules this file declares for tests only, `#[cfg(test)] mod name;`.
    test_modules: Vec<String>,
}

/// When `trees[at]` opens `const NAME: ... = names::record::X;` (or `static`, or `names::link::X`): the
/// constant's own name and the table's.
fn second_name(trees: &[TokenTree], at: usize) -> Option<(String, String)> {
    if !is_ident(trees.get(at), "const") && !is_ident(trees.get(at), "static") {
        return None;
    }
    let Some(TokenTree::Ident(own)) = trees.get(at + 1) else {
        return None;
    };
    if !is_punct(trees.get(at + 2), ':') {
        return None;
    }
    let mut equals = at + 3;
    while !is_punct(trees.get(equals), '=') {
        if equals >= trees.len() || is_punct(trees.get(equals), ';') {
            return None;
        }
        equals += 1;
    }
    let value = &trees[equals + 1..];
    let kind = ["record", "link"]
        .into_iter()
        .find(|kind| is_ident(value.get(3), kind))?;
    let Some(TokenTree::Ident(constant)) = value.get(6) else {
        return None;
    };
    let is_a_table_name = is_ident(value.first(), "names")
        && is_punct(value.get(1), ':')
        && is_punct(value.get(2), ':')
        && is_punct(value.get(4), ':')
        && is_punct(value.get(5), ':')
        && is_punct(value.get(7), ';');
    is_a_table_name.then(|| (own.to_string(), format!("names::{kind}::{constant}")))
}

fn read(tokens: TokenStream, names: &BTreeMap<String, String>, found: &mut Read) {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut at = 0;
    while at < trees.len() {
        if is_punct(trees.get(at), '#') {
            let inner_attribute = is_punct(trees.get(at + 1), '!');
            let group_at = at + 1 + usize::from(inner_attribute);
            if let Some(TokenTree::Group(group)) = trees.get(group_at)
                && group.delimiter() == Delimiter::Bracket
            {
                let attribute: String = group
                    .stream()
                    .to_string()
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                at = group_at + 1;
                if !inner_attribute && (attribute == "cfg(test)" || attribute == "test") {
                    at = pass_over_the_item(&trees, at, found);
                }
                continue;
            }
        }
        if let Some((own, constant)) = second_name(&trees, at) {
            found
                .second_names
                .push((trees[at].span().start().line, own, constant));
        }
        match &trees[at] {
            TokenTree::Group(group) => read(group.stream(), names, found),
            tree => {
                if let Some(text) = plain_string(tree)
                    && names.contains_key(&text)
                {
                    found
                        .written_out
                        .push((tree.span().start().line, text.clone()));
                }
            }
        }
        at += 1;
    }
}

/// Step over the item a test-only attribute sits on: through its body in braces, or to its `;`.
/// Returns where reading goes on.
fn pass_over_the_item(trees: &[TokenTree], from: usize, found: &mut Read) -> usize {
    let mut at = from;
    while at < trees.len() {
        match &trees[at] {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => return at + 1,
            TokenTree::Punct(p) if p.as_char() == ';' => {
                if let Some(word) = (from..at).find(|&i| is_ident(trees.get(i), "mod"))
                    && let Some(TokenTree::Ident(name)) = trees.get(word + 1)
                {
                    found.test_modules.push(name.to_string());
                }
                return at + 1;
            }
            _ => at += 1,
        }
    }
    at
}

fn rust_files(folder: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(path);
        }
    }
}

/// Every declared name written out as a literal in the modules' source, and how many files were read.
fn written_out_in_the_modules(root: &Path) -> (Vec<String>, usize) {
    let table_file = root.join("crates/schema/src/names.rs");
    let names = table(&fs::read_to_string(&table_file).expect("the table is read"));
    assert!(
        names.values().any(|c| c.starts_with("names::record::"))
            && names.values().any(|c| c.starts_with("names::link::")),
        "the table of type names was not read: {} names",
        names.len()
    );
    let mut files = Vec::new();
    let mut modules: Vec<PathBuf> = fs::read_dir(root.join("crates"))
        .expect("the modules' folder is read")
        .flatten()
        .map(|e| e.path().join("src"))
        .collect();
    modules.sort();
    for src in &modules {
        rust_files(src, &mut files);
    }
    files.sort();
    let mut by_file = Vec::new();
    let mut only_for_tests: Vec<PathBuf> = Vec::new();
    for file in &files {
        if *file == table_file {
            continue;
        }
        let source = fs::read_to_string(file).expect("a source file is read");
        let tokens: TokenStream = source
            .parse()
            .unwrap_or_else(|e| panic!("{} is not read as Rust: {e}", file.display()));
        let mut found = Read::default();
        read(tokens, &names, &mut found);
        let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let parent = file.parent().expect("a file is in a folder");
        let below = if matches!(stem, "lib" | "mod" | "main") {
            parent.to_path_buf()
        } else {
            parent.join(stem)
        };
        for module in &found.test_modules {
            only_for_tests.push(below.join(format!("{module}.rs")));
            only_for_tests.push(below.join(module));
        }
        by_file.push((file.clone(), found.written_out, found.second_names));
    }
    let mut lines = Vec::new();
    for (file, written_out, second_names) in &by_file {
        if only_for_tests.iter().any(|t| file.starts_with(t)) {
            continue;
        }
        let shown = file.strip_prefix(root).unwrap_or(file).display();
        for (line, name) in written_out {
            lines.push(format!(
                "{shown}:{line} writes \"{name}\": use {}",
                names[name]
            ));
        }
        for (line, own, constant) in second_names {
            lines.push(format!(
                "{shown}:{line} keeps `{own}` as a second name for {constant}: use {constant} where it is used"
            ));
        }
    }
    (lines, files.len())
}

#[test]
fn a_type_name_in_a_modules_source_comes_from_schemas_table() {
    let (written_out, files_read) = written_out_in_the_modules(&workspace_root());
    assert!(files_read > 100, "only {files_read} source files were read");
    assert!(
        written_out.is_empty(),
        "{} type name(s) in module source do not come straight from schema's table: written out as a \
         literal, or kept under a second name. Take each from the table (`use schema::names;`), so a \
         name that drifts from the schema files fails the build and each type has one name:\n{}",
        written_out.len(),
        written_out.join("\n")
    );
}

// The reading itself, on sources written here.

fn names_for_the_tests() -> BTreeMap<String, String> {
    table(
        r#"
        pub mod record {
            pub const REQUIREMENT: &str = "Requirement";
            pub const ALL: &[&str] = &[REQUIREMENT];
        }
        pub mod link {
            pub const DEPENDS_ON: &str = "DEPENDS_ON";
            pub const ALL: &[&str] = &[DEPENDS_ON];
        }
        "#,
    )
}

fn read_source(source: &str) -> Read {
    let mut found = Read::default();
    read(
        source.parse().expect("Rust source"),
        &names_for_the_tests(),
        &mut found,
    );
    found
}

#[test]
fn the_table_is_read_as_each_name_and_its_constant() {
    let names = names_for_the_tests();
    assert_eq!(names.len(), 2);
    assert_eq!(names["Requirement"], "names::record::REQUIREMENT");
    assert_eq!(names["DEPENDS_ON"], "names::link::DEPENDS_ON");
}

#[test]
fn a_name_written_out_is_found_wherever_the_code_puts_it() {
    let found = read_source(
        r#"
        const OWN: &str = "Requirement";
        fn f(t: &str) -> bool {
            let v = json!({"node_type": "Requirement"});
            matches!(t, "Requirement" | "DEPENDS_ON")
        }
        "#,
    );
    let names: Vec<&str> = found.written_out.iter().map(|(_, n)| n.as_str()).collect();
    assert_eq!(
        names,
        ["Requirement", "Requirement", "Requirement", "DEPENDS_ON"]
    );
    assert_eq!(found.written_out[0].0, 2, "the line is the literal's own");
}

#[test]
fn a_constant_that_only_renames_a_table_name_is_found() {
    let found = read_source(
        r#"
        use schema::names;
        pub const DECISION: &str = names::record::DECISION;
        impl Unit {
            const STEP: &'static str = names::link::DEPENDS_ON;
        }
        static KEPT: &str = names::record::REQUIREMENT;
        const BOTH: &[&str] = &[names::record::REQUIREMENT, names::link::DEPENDS_ON];
        const PROPERTY: &str = "decision";
        fn f() -> &'static str { names::record::REQUIREMENT }
        #[cfg(test)]
        const FOR_TESTS: &str = names::record::REQUIREMENT;
        "#,
    );
    let second: Vec<(&str, &str)> = found
        .second_names
        .iter()
        .map(|(_, own, constant)| (own.as_str(), constant.as_str()))
        .collect();
    assert_eq!(
        second,
        [
            ("DECISION", "names::record::DECISION"),
            ("STEP", "names::link::DEPENDS_ON"),
            ("KEPT", "names::record::REQUIREMENT"),
        ],
        "a list of names, another text and a use are not second names; nor is one built only for tests"
    );
    assert_eq!(found.second_names[0].0, 3, "the line is the constant's own");
}

#[test]
fn a_longer_text_a_comment_and_the_documentation_are_not_names() {
    let found = read_source(
        r#"
        //! A "Requirement" in the documentation.
        /// "DEPENDS_ON" here too.
        #[doc = "Requirement"]
        fn f() -> &'static str {
            // "Requirement" in a comment
            "a Requirement is not satisfied; draw DEPENDS_ON"
        }
        "#,
    );
    assert!(found.written_out.is_empty());
}

#[test]
fn code_built_only_for_tests_may_write_a_name_out() {
    let found = read_source(
        r#"
        fn f() {}
        #[cfg(test)]
        mod tests {
            #[test]
            fn t() { assert_eq!(super::g(), "Requirement"); }
        }
        #[cfg(test)]
        pub(crate) mod testing;
        #[cfg(test)]
        const FOR_TESTS: &str = "DEPENDS_ON";
        fn after() -> &'static str { "Requirement" }
        "#,
    );
    assert_eq!(found.test_modules, ["testing"]);
    let names: Vec<&str> = found.written_out.iter().map(|(_, n)| n.as_str()).collect();
    assert_eq!(
        names,
        ["Requirement"],
        "what follows test-only code is read"
    );
}
