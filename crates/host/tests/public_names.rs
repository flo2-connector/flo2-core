//! The public names of each module: what a module offers to the others, read from its source.
//!
//! The compiler keeps a private name private. What it does not do is tie a public name to the
//! interface document that is meant to state it: a module can offer a hundred names no document
//! lists, and nothing fails. This file reads, by Rust's own grammar, every name a module makes
//! public, so a check can compare that list with the module's interface documents.
//!
//! A name is offered when another module can write it: a `pub` item in the module's top file or in a
//! chain of `pub mod`s below it, a name a `pub use` in such a place hands on, and a `pub` function or
//! constant of a type that is offered. Not read: the fields of a type, the variants of an enum and
//! the members of a trait, which the type's or trait's own name stands for. A name behind a build
//! switch is read whether the switch is on or not.
//!
//! The interface documents carry the list. Each document of a module that offers names ends with a
//! section "The names in the code": a table of what crosses, with the names beside it. The check
//! reads those sections and fails when a module's list and its public names differ, either way.
//! Every module is under the check, and a new one is from its first change: the last five came under
//! it on 2026-12-15, and the list of modules still to come is gone.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use syn::{Attribute, ImplItem, Item, UseTree, Visibility};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

/// How a source file is fetched: the disk for the real modules, a map for the walk's own tests.
type Load<'a> = &'a dyn Fn(&Path) -> Option<String>;

/// What one module offers, and what stopped the walk from being sure of it.
#[derive(Default)]
struct Offered {
    /// Each name as another module writes it, `module::inner::name`.
    names: BTreeSet<String>,
    /// The `pub` functions and constants of each type: the module the `impl` block sits in, the type's
    /// own name, and the member. Kept apart until the walk knows which types are offered.
    of_types: Vec<(String, String, String)>,
    /// Every type the module defines, public or not: the module it is defined in and its own name. Two
    /// types may carry one name in two places, and a member belongs to one of them only.
    defined: Vec<(String, String)>,
    /// The names a `pub use` hands on, which are not offered where they are defined.
    handed: BTreeSet<String>,
    /// What the walk cannot read: a `pub use` of everything in a module, a module file not found.
    unread: Vec<String>,
}

fn is_pub(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn only_in_tests(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.parse_args::<syn::Path>()
                .map(|p| p.is_ident("test"))
                .unwrap_or(false)
    })
}

fn has_attribute(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident(name))
}

/// The names one `pub use` hands on, each as the name it is offered under.
fn handed_on(tree: &UseTree, last: Option<&str>, module: &str, out: &mut Offered) {
    match tree {
        UseTree::Path(p) => {
            let segment = p.ident.to_string();
            handed_on(&p.tree, Some(&segment), module, out);
        }
        UseTree::Name(n) => {
            let name = n.ident.to_string();
            let name = if name == "self" {
                last.unwrap_or("self").to_string()
            } else {
                name
            };
            out.handed.insert(format!("{module}::{name}"));
            out.names.insert(format!("{module}::{name}"));
        }
        UseTree::Rename(r) => {
            if r.rename != "_" {
                out.handed.insert(format!("{module}::{}", r.rename));
                out.names.insert(format!("{module}::{}", r.rename));
            }
        }
        UseTree::Glob(_) => out.unread.push(format!(
            "`{module}` hands on everything in `{}` with a `*`: name each one",
            last.unwrap_or("?")
        )),
        UseTree::Group(g) => {
            for item in &g.items {
                handed_on(item, last, module, out);
            }
        }
    }
}

/// Walks the items of one module. `below` is the folder its child modules' files are in.
fn walk(items: &[Item], below: &Path, module: &str, public: bool, load: Load, out: &mut Offered) {
    for item in items {
        let (vis, name, attrs) = match item {
            Item::Mod(m) => {
                if only_in_tests(&m.attrs) {
                    continue;
                }
                let inner = format!("{module}::{}", m.ident);
                let inner_public = public && is_pub(&m.vis);
                if has_attribute(&m.attrs, "path") {
                    out.unread
                        .push(format!("`{inner}` is placed by a `#[path]`"));
                    continue;
                }
                let folder = below.join(m.ident.to_string());
                match &m.content {
                    Some((_, items)) => walk(items, &folder, &inner, inner_public, load, out),
                    None => {
                        let beside = below.join(format!("{}.rs", m.ident));
                        let within = folder.join("mod.rs");
                        match load(&beside).or_else(|| load(&within)) {
                            Some(text) => {
                                walk_text(&text, &folder, &inner, inner_public, load, out)
                            }
                            None => out.unread.push(format!("no file found for `{inner}`")),
                        }
                    }
                }
                continue;
            }
            Item::Use(u) => {
                if public && is_pub(&u.vis) && !only_in_tests(&u.attrs) {
                    handed_on(&u.tree, None, module, out);
                }
                continue;
            }
            Item::Impl(i) => {
                if i.trait_.is_some() || only_in_tests(&i.attrs) {
                    continue;
                }
                let syn::Type::Path(on) = i.self_ty.as_ref() else {
                    continue;
                };
                let Some(on) = on.path.segments.last() else {
                    continue;
                };
                for member in &i.items {
                    let (vis, name) = match member {
                        ImplItem::Fn(f) => (&f.vis, f.sig.ident.to_string()),
                        ImplItem::Const(c) => (&c.vis, c.ident.to_string()),
                        _ => continue,
                    };
                    if is_pub(vis) {
                        out.of_types
                            .push((module.to_string(), on.ident.to_string(), name));
                    }
                }
                continue;
            }
            Item::Macro(m) => {
                // A macro offered to other modules is offered at the top of the module, wherever it is written.
                if has_attribute(&m.attrs, "macro_export")
                    && let Some(ident) = &m.ident
                {
                    let top = module.split("::").next().unwrap_or(module);
                    out.names.insert(format!("{top}::{ident}!"));
                }
                continue;
            }
            Item::Fn(i) => (&i.vis, i.sig.ident.to_string(), &i.attrs),
            Item::Struct(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::Enum(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::Union(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::Trait(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::TraitAlias(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::Type(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::Const(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            Item::Static(i) => (&i.vis, i.ident.to_string(), &i.attrs),
            _ => continue,
        };
        if only_in_tests(attrs) {
            continue;
        }
        if matches!(
            item,
            Item::Struct(_) | Item::Enum(_) | Item::Union(_) | Item::Type(_)
        ) {
            out.defined.push((module.to_string(), name.clone()));
        }
        if public && is_pub(vis) {
            out.names.insert(format!("{module}::{name}"));
        }
    }
}

fn walk_text(text: &str, below: &Path, module: &str, public: bool, load: Load, out: &mut Offered) {
    match syn::parse_file(text) {
        Ok(file) => walk(&file.items, below, module, public, load, out),
        Err(e) => out
            .unread
            .push(format!("`{module}` does not read as Rust: {e}")),
    }
}

/// Every name the module in `src` offers, with the `pub` members of each offered type.
fn offered(module: &str, src: &Path, load: Load) -> Offered {
    let mut out = Offered::default();
    match load(&src.join("lib.rs")) {
        Some(text) => walk_text(&text, src, module, true, load, &mut out),
        // A module that is only a program offers nothing to another module.
        None => return out,
    }
    // A type's `pub` members are offered under every name the type is offered under. Where the module
    // defines two types of one name, a member is offered under the one its `impl` block sits beside,
    // and what the walk cannot tell apart it says.
    let of_types = std::mem::take(&mut out.of_types);
    let mut members = BTreeSet::new();
    let mut unsure = BTreeSet::new();
    for (beside, on, member) in &of_types {
        let homes: Vec<&String> = out
            .defined
            .iter()
            .filter(|(_, name)| name == on)
            .map(|(home, _)| home)
            .collect();
        let one_of_several = homes.len() > 1;
        if one_of_several && !homes.contains(&beside) {
            unsure.insert(format!(
                "`{module}` defines `{on}` in {} places and an `impl {on}` in `{beside}` is beside none of \
                 them: the walk cannot say whose `{member}` is",
                homes.len()
            ));
            continue;
        }
        for name in &out.names {
            if name.rsplit("::").next() != Some(on.as_str()) {
                continue;
            }
            if !one_of_several || *name == format!("{beside}::{on}") {
                members.insert(format!("{name}::{member}"));
            } else if out.handed.contains(name) {
                unsure.insert(format!(
                    "`{name}` is handed on and `{module}` defines `{on}` in {} places: the walk cannot say \
                     which it is",
                    homes.len()
                ));
            }
        }
    }
    out.names.extend(members);
    out.unread.extend(unsure);
    out
}

fn from_disk(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// What every module of the workspace offers, by module.
fn every_module() -> BTreeMap<String, Offered> {
    let crates = workspace_root().join("crates");
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(&crates).expect("the workspace has a crates folder") {
        let entry = entry.expect("a folder under crates can be read");
        if !entry.path().join("Cargo.toml").is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let found = offered(&name, &entry.path().join("src"), &from_disk);
        out.insert(name, found);
    }
    out
}

/// The title every such section carries, after its number.
const SECTION: &str = "The names in the code";

/// The names one document's section lists: every `module::name` written between backquotes in it.
fn listed(document: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut inside = false;
    for line in document.lines() {
        if line.starts_with("## ") {
            inside = line.ends_with(SECTION);
            continue;
        }
        if !inside {
            continue;
        }
        for (i, piece) in line.split('`').enumerate() {
            let is_name = piece.contains("::")
                && piece
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':' || c == '!');
            if i % 2 == 1 && is_name {
                names.insert(piece.to_string());
            }
        }
    }
    names
}

/// The names every interface document lists, by the module each name begins with.
fn every_document() -> BTreeMap<String, BTreeSet<String>> {
    let folder = workspace_root().join("docs").join("interfaces");
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in fs::read_dir(&folder).expect("the documents have an interfaces folder") {
        let path = entry.expect("an interface document can be listed").path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()));
        for name in listed(&text) {
            let module = name.split("::").next().unwrap_or("").to_string();
            out.entry(module).or_default().insert(name);
        }
    }
    out
}

#[test]
fn each_modules_public_names_are_the_names_its_interface_documents_list() {
    let offered = every_module();
    let documents = every_document();
    let mut wrong = Vec::new();
    for module in documents.keys() {
        if !offered.contains_key(module) {
            wrong.push(format!(
                "the documents list names of `{module}`, which is no module"
            ));
        }
    }
    for (module, found) in &offered {
        let none = BTreeSet::new();
        let stated = documents.get(module).unwrap_or(&none);
        for name in found.names.difference(stated) {
            wrong.push(format!(
                "`{name}` is public and no interface document lists it"
            ));
        }
        for name in stated.difference(&found.names) {
            wrong.push(format!(
                "`{name}` is listed in a document and `{module}` does not offer it"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "a module's public names and its interface documents differ. Make the name private, or state \
         it in the document's section \"{SECTION}\", in this pull request:\n{wrong:#?}"
    );
}

#[test]
fn only_names_in_the_section_are_read_from_a_document() {
    let document = "## 2. What crosses\n\n`m::Elsewhere` is named in prose.\n\n\
                    ## 9. The names in the code\n\n| What | Names in `m` |\n|---|---|\n\
                    | An ask | `m::Kept`, `m::Kept::ask` |\n| A macro | `m::shout!` |\n\
                    Not names: `m`, `a word`, `crates/host/tests/public_names.rs`.\n\n\
                    ## 10. After\n\n`m::Later`\n";
    let names: Vec<String> = listed(document).into_iter().collect();
    assert_eq!(names, ["m::Kept", "m::Kept::ask", "m::shout!"]);
}

#[test]
fn every_module_can_be_read_in_full() {
    let modules = every_module();
    assert_eq!(modules.len(), 14, "the module list has fourteen modules");
    let unread: Vec<&String> = modules.values().flat_map(|m| &m.unread).collect();
    assert!(
        unread.is_empty(),
        "the walk cannot say what these offer:\n{unread:#?}"
    );
}

/// Prints the list, one name a line: `cargo test -p host --test public_names -- --ignored --nocapture`.
#[test]
#[ignore = "prints what each module offers; it checks nothing"]
fn print_what_each_module_offers() {
    for (module, found) in every_module() {
        println!("## {module}: {} names", found.names.len());
        for name in &found.names {
            println!("{name}");
        }
    }
}

fn in_memory(files: &[(&str, &str)]) -> impl Fn(&Path) -> Option<String> {
    let files: BTreeMap<PathBuf, String> = files
        .iter()
        .map(|(path, text)| (PathBuf::from(path), (*text).to_string()))
        .collect();
    move |path: &Path| files.get(path).cloned()
}

#[test]
fn the_walk_reads_what_a_module_offers_and_nothing_else() {
    let load = in_memory(&[
        (
            "src/lib.rs",
            "pub mod open; mod closed; pub use closed::{Kept, quiet as loud};
             pub fn top() {} pub(crate) fn near() {} fn own() {}
             pub mod inline { pub const N: u8 = 1; pub mod deeper; }
             #[cfg(test)] mod tests { pub fn only_in_tests() {} }",
        ),
        (
            "src/open.rs",
            "pub fn one() {} pub struct Shape; pub(super) fn two() {}
             mod shut { pub fn unseen() {} }
             impl Shape { pub fn area(&self) {} fn inner(&self) {} pub const UNIT: u8 = 1; }",
        ),
        (
            "src/closed.rs",
            "pub struct Kept; pub struct NotHandedOn; pub fn quiet() {}
             impl Kept { pub fn ask(&self) {} pub(crate) fn near(&self) {} }
             impl NotHandedOn { pub fn ask(&self) {} }
             impl Default for Kept { fn default() -> Self { Kept } }",
        ),
        ("src/open/shut.rs", "pub fn unseen() {}"),
        (
            "src/inline/deeper/mod.rs",
            "pub trait Asks { fn ask(&self); }",
        ),
    ]);
    let found = offered("m", Path::new("src"), &load);
    assert!(found.unread.is_empty(), "{:?}", found.unread);
    let names: Vec<&str> = found.names.iter().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "m::Kept",
            "m::Kept::ask",
            "m::inline::N",
            "m::inline::deeper::Asks",
            "m::loud",
            "m::open::Shape",
            "m::open::Shape::UNIT",
            "m::open::Shape::area",
            "m::open::one",
            "m::top",
        ]
    );
}

#[test]
fn what_the_walk_cannot_read_is_said_and_never_passed_over() {
    let load = in_memory(&[(
        "src/lib.rs",
        "mod inner; pub use inner::*; pub mod missing; #[path = \"x.rs\"] pub mod placed;",
    )]);
    let found = offered("m", Path::new("src"), &load);
    assert_eq!(found.unread.len(), 4, "{:?}", found.unread);
}

#[test]
fn a_member_is_offered_under_its_own_type_when_two_types_share_a_name() {
    let load = in_memory(&[
        ("src/lib.rs", "pub mod made; pub mod said;"),
        (
            "src/made.rs",
            "pub struct Drawn; impl Drawn { pub fn found(&self) {} }",
        ),
        ("src/said.rs", "pub struct Drawn; pub struct Alone;"),
    ]);
    let found = offered("m", Path::new("src"), &load);
    assert!(found.unread.is_empty(), "{:?}", found.unread);
    let names: Vec<&str> = found.names.iter().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "m::made::Drawn",
            "m::made::Drawn::found",
            "m::said::Alone",
            "m::said::Drawn"
        ]
    );

    // An `impl` beside neither of the two, and a handed-on name of one of them, are said, not guessed.
    let load = in_memory(&[
        (
            "src/lib.rs",
            "pub mod made; pub mod said; mod apart; pub use made::Drawn;",
        ),
        (
            "src/made.rs",
            "pub struct Drawn; impl Drawn { pub fn found(&self) {} }",
        ),
        ("src/said.rs", "pub struct Drawn;"),
        (
            "src/apart.rs",
            "use crate::said::Drawn; impl Drawn { pub fn lost(&self) {} }",
        ),
    ]);
    let found = offered("m", Path::new("src"), &load);
    assert_eq!(found.unread.len(), 2, "{:?}", found.unread);
}

#[test]
fn a_module_that_is_only_a_program_offers_nothing() {
    let load = in_memory(&[("src/main.rs", "pub fn main() {}")]);
    let found = offered("m", Path::new("src"), &load);
    assert!(found.names.is_empty() && found.unread.is_empty());
}
