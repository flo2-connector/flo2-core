//! The public names of each module: what a module offers to the others, read from its source.
//!
//! The compiler keeps a private name private. What it does not do is tie a public name to the
//! interface document that is meant to state it: a module can offer a hundred names no document
//! lists, and nothing fails. This file reads, by Rust's own grammar, every name a module makes
//! public, so a check can compare that list with the module's interface documents.
//!
//! A name is offered when another module can write it: a `pub` item in the module's top file or in a
//! chain of `pub mod`s below it, a name a `pub use` in such a place hands on, and a `pub` function or
//! constant of a type that is offered. Not read as names: the fields of a type, the variants of an
//! enum and the members of a trait, which the type's or trait's own name stands for. A name behind a
//! build switch is read whether the switch is on or not.
//!
//! The interface documents carry the list. Each document of a module that offers names has a
//! section "The names in the code": a table of what crosses, with the names beside it. The check
//! reads those sections and fails when a module's list and its public names differ, either way.
//! Every module is under the check, and a new one is from its first change: the last five came under
//! it on 2026-12-15, and the list of modules still to come is gone.
//!
//! How each function is called (added 2026-12-16). A name says that a function is offered, not what
//! it is given or what it answers, so a module could change how it is called and no document would
//! change. The same walk therefore reads each public function's arguments and answer, and writes
//! the function as it is called:
//! `store::Store::open(place: &Place, key_spaces: &[KeySpace], mode: OpenMode) -> Result<Store, StoreError>`.
//! Written: the receiver, each argument's name and type in order, the generic parameters with their
//! bounds, the answer (no arrow when nothing is answered), a `where` clause after the answer, and
//! `async` or `unsafe` before the name. Not written, since neither changes a call: `const`, and the
//! `mut` of an argument the function takes by value and changes. The functions read are every
//! function the names check lists, and the functions of every offered trait, as
//! `module::Trait::function`: a trait's functions are how a module behind a trait is called, and
//! they stay out of the list of names. A function a `pub use` hands on is written under the name it
//! is offered by, in its own module or in another that hands it on again. What the walk cannot
//! write is said and fails the check that every module can be read: a function written `extern`, an
//! argument under an attribute, a function of an `impl` block written over a type of its own, one
//! name called two ways behind a build switch, and a name handed on from where the walk cannot look.
//!
//! The documents carry the lines. After "The names in the code" a document has a section "How each
//! function is called": one block of lines, a line for each function whose name the document lists
//! and for each function of a trait it lists. The second check reads those sections and fails when
//! a function has no line, a line has no function, or a line and the code differ in a name, a type,
//! the order, the receiver, a bound or the answer. Spacing and line breaks are not compared: a line
//! may be broken inside its brackets, or carried on with an indent. Its failure prints the lines as
//! they should read, and `print_how_each_function_is_called` prints every document's lines whole.
//! All thirteen modules that offer names are under it from its first day.
//!
//! A module kept in the repository of shared modules is read there, its source and its interface document both, at the
//! commit flo2-core is built with (since 2026-12-27; `shared/the_modules.rs`). Where a module here is built on one of
//! them, what it hands on (a type, a trait or a function) is listed here by its name, and how it is called there.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::{
    Attribute, FnArg, GenericParam, ImplItem, Item, Pat, ReturnType, Signature, TraitItem, UseTree,
    Visibility,
};

#[path = "shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

/// How a source file is fetched: the disk for the real modules, a map for the walk's own tests.
type Load<'a> = &'a dyn Fn(&Path) -> Option<String>;

/// How one function is called, apart from its name: the pieces written before the name and after it.
#[derive(Clone, PartialEq, Eq)]
struct Call {
    before: Vec<String>,
    after: Vec<String>,
}

/// One function's line, and the listed name it belongs with: its own, or its trait's.
struct Called {
    with: String,
    line: String,
}

/// A `pub` function or constant of a type, kept until the walk knows which types are offered.
struct Member {
    /// The module the `impl` block sits in.
    beside: String,
    /// The type's own name.
    on: String,
    name: String,
    /// How a function is called, or why that cannot be written. A constant has none.
    call: Option<Result<Call, String>>,
}

/// How a function is called, or why the walk cannot write it, by the place the function is written at.
type Calls = BTreeMap<String, Result<Call, String>>;

/// What one module offers, and what stopped the walk from being sure of it.
#[derive(Default)]
struct Offered {
    /// Each name as another module writes it, `module::inner::name`.
    names: BTreeSet<String>,
    /// The line of each offered function, and of each function of an offered trait, by the name the
    /// function is called by. Filled once every module is read (`settle`).
    calls: BTreeMap<String, Called>,
    /// The `pub` functions and constants of each type. Kept apart until the walk knows which types are
    /// offered.
    of_types: Vec<Member>,
    /// Every `pub` function the module writes, offered or not, and every `pub` function of an offered
    /// type under each name the type is offered by.
    free: Calls,
    /// Every `pub` trait the module writes, offered or not, with its functions.
    traits: BTreeMap<String, Calls>,
    /// Everything else the module writes that a name can stand for: a type, a constant, a module, a macro.
    other: BTreeSet<String>,
    /// What each `pub use` names, offered or not: the name it gives, and the places it may mean,
    /// nearest first.
    uses: BTreeMap<String, Vec<String>>,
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

/// Whether the item is there only in a build without a part of the program: `#[cfg(not(feature = "…"))]`.
fn only_without_a_part(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.parse_args::<syn::MetaList>().is_ok_and(|not| {
                not.path.is_ident("not")
                    && not
                        .parse_args::<syn::MetaNameValue>()
                        .is_ok_and(|part| part.path.is_ident("feature"))
            })
    })
}

fn has_attribute(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident(name))
}

/// The pieces a text of Rust is made of, in order: each word, each mark and each bracket, with `::`,
/// `->` and a lifetime kept whole. Two texts with the same pieces differ in spacing, line breaks and
/// comments only.
fn pieces(tokens: TokenStream, out: &mut Vec<String>) {
    let mut joint = false;
    for token in tokens {
        let against = std::mem::take(&mut joint);
        match token {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::None => ("", ""),
                };
                if !open.is_empty() {
                    out.push(open.to_string());
                }
                pieces(group.stream(), out);
                if !close.is_empty() {
                    out.push(close.to_string());
                }
            }
            TokenTree::Ident(word) => match out.last_mut() {
                Some(last) if against && last.as_str() == "'" => last.push_str(&word.to_string()),
                _ => out.push(word.to_string()),
            },
            TokenTree::Punct(mark) => {
                joint = mark.spacing() == Spacing::Joint;
                let mark = mark.as_char();
                match out.last_mut() {
                    Some(last)
                        if against
                            && matches!(
                                (last.as_str(), mark),
                                ("-", '>')
                                    | (":", ':')
                                    | ("=", '>')
                                    | (".", '.')
                                    | ("..", '.' | '=')
                            ) =>
                    {
                        last.push(mark)
                    }
                    _ => out.push(mark.to_string()),
                }
            }
            TokenTree::Literal(literal) => out.push(literal.to_string()),
        }
    }
}

fn pieces_of(text: &str) -> Result<Vec<String>, String> {
    let tokens: TokenStream = text
        .parse()
        .map_err(|e: proc_macro2::LexError| e.to_string())?;
    let mut out = Vec::new();
    pieces(tokens, &mut out);
    Ok(out)
}

/// The words a bracket after them does not belong to: `dyn (A)`, not `dyn(A)`.
const APART: [&str; 9] = [
    "as", "const", "dyn", "extern", "for", "impl", "in", "mut", "where",
];

/// Whether two pieces are written with nothing between them.
fn touch(before: &str, after: &str) -> bool {
    if ["(", "[", "<", "&", "::", "*", "?", "#"].contains(&before)
        || [",", ";", ":", ")", "]", ">"].contains(&after)
    {
        return true;
    }
    let named =
        before.starts_with(|c: char| c.is_alphanumeric() || c == '_') && !APART.contains(&before);
    match after {
        "(" | "::" => named || before == ">",
        "<" => named || ["for", "impl"].contains(&before),
        _ => false,
    }
}

/// The pieces as one line, spaced as Rust is usually written.
fn written(pieces: &[String]) -> String {
    let mut text = String::new();
    for (at, piece) in pieces.iter().enumerate() {
        if at > 0 && !touch(&pieces[at - 1], piece) {
            text.push(' ');
        }
        text.push_str(piece);
    }
    text
}

impl Call {
    fn pieces(&self, name: &str) -> Vec<String> {
        let mut all = self.before.clone();
        for (at, part) in name.split("::").enumerate() {
            if at > 0 {
                all.push("::".to_string());
            }
            all.push(part.to_string());
        }
        all.extend(self.after.iter().cloned());
        all
    }

    /// The function's line under the name it is called by.
    fn line(&self, name: &str) -> String {
        written(&self.pieces(name))
    }
}

/// The pieces of one part of a signature, as its source writes it.
fn as_written(part: &impl Spanned, out: &mut Vec<String>) -> Result<(), String> {
    let text = part.span().source_text().ok_or(
        "has a part whose source text cannot be had: `proc-macro2` is built with `span-locations` for this",
    )?;
    let read = pieces_of(&text)
        .map_err(|e| format!("has a part that does not read back as Rust, `{text}`: {e}"))?;
    out.extend(read);
    Ok(())
}

/// How a function is called, read from its signature, or why the walk cannot write it.
fn call_of(sig: &Signature) -> Result<Call, String> {
    if sig.abi.is_some() || sig.variadic.is_some() {
        return Err(
            "is written `extern` or takes `...`: the walk cannot write how it is called"
                .to_string(),
        );
    }
    let mut before = Vec::new();
    if sig.asyncness.is_some() {
        before.push("async".to_string());
    }
    if sig.unsafety.is_some() {
        before.push("unsafe".to_string());
    }
    let mut after = Vec::new();
    if !sig.generics.params.is_empty() {
        as_written(&sig.generics, &mut after)?;
        // A comma after the last parameter is spacing, not a parameter.
        if after.len() >= 2 && after[after.len() - 2] == "," {
            after.remove(after.len() - 2);
        }
    }
    after.push("(".to_string());
    for (at, input) in sig.inputs.iter().enumerate() {
        if at > 0 {
            after.push(",".to_string());
        }
        let attributes = match input {
            FnArg::Receiver(receiver) => &receiver.attrs,
            FnArg::Typed(argument) => &argument.attrs,
        };
        if !attributes.is_empty() {
            return Err(
                "has an argument under an attribute: the walk cannot write how it is called"
                    .to_string(),
            );
        }
        match input {
            FnArg::Receiver(receiver) if receiver.colon_token.is_some() => {
                after.extend(["self".to_string(), ":".to_string()]);
                as_written(receiver.ty.as_ref(), &mut after)?;
            }
            FnArg::Receiver(receiver) => {
                if let Some((_, lifetime)) = &receiver.reference {
                    after.push("&".to_string());
                    after.extend(lifetime.iter().map(ToString::to_string));
                    if receiver.mutability.is_some() {
                        after.push("mut".to_string());
                    }
                }
                after.push("self".to_string());
            }
            FnArg::Typed(argument) => {
                match argument.pat.as_ref() {
                    Pat::Ident(name) if name.by_ref.is_none() && name.subpat.is_none() => {
                        after.push(name.ident.to_string())
                    }
                    pattern => as_written(pattern, &mut after)?,
                }
                after.push(":".to_string());
                as_written(argument.ty.as_ref(), &mut after)?;
            }
        }
    }
    after.push(")".to_string());
    if let ReturnType::Type(_, answer) = &sig.output {
        after.push("->".to_string());
        as_written(answer.as_ref(), &mut after)?;
    }
    if let Some(clause) = &sig.generics.where_clause
        && !clause.predicates.is_empty()
    {
        as_written(clause, &mut after)?;
        if after.last().is_some_and(|last| last == ",") {
            after.pop();
        }
    }
    reads_back(Call { before, after })
}

/// The line must read back as the pieces it was written from, or a later change could go unseen.
fn reads_back(call: Call) -> Result<Call, String> {
    if pieces_of(&call.line("m::f")) != Ok(call.pieces("m::f")) {
        return Err(format!(
            "does not read back as it is written, `{}`: the walk cannot write how it is called",
            call.line("m::f")
        ));
    }
    Ok(call)
}

/// How a function of an `impl` block written over a type is called: its own line, then the block, which says what the
/// type is held to.
fn in_its_block(mut call: Call, block: &syn::ItemImpl) -> Result<Call, String> {
    call.after.extend(["in".to_string(), "impl".to_string()]);
    as_written(&block.generics, &mut call.after)?;
    as_written(block.self_ty.as_ref(), &mut call.after)?;
    if let Some(clause) = &block.generics.where_clause {
        as_written(clause, &mut call.after)?;
    }
    reads_back(call)
}

const TWO_WAYS: &str =
    "is written twice and is not called the same way both times: the walk holds one way";

/// Keeps how the function at a place is called. A second, different way at the same place is said.
fn keep(calls: &mut Calls, place: String, call: Result<Call, String>) {
    match calls.entry(place) {
        Entry::Vacant(slot) => {
            slot.insert(call);
        }
        Entry::Occupied(mut slot) => {
            if *slot.get() != call {
                *slot.get_mut() = Err(TWO_WAYS.to_string());
            }
        }
    }
}

/// The places a path written in a `use` may name, nearest first. One that begins with `crate`, `self`
/// or `super` names one place. Any other names a thing of the module it is written in or, failing
/// that, a thing of another module of the workspace.
fn places(path: &[String], here: &str) -> Vec<String> {
    let mut from: Vec<&str> = here.split("::").collect();
    let mut rest = path;
    match path.first().map(String::as_str) {
        // A path that begins with `::` is kept with an empty first piece.
        Some("") => return vec![path[1..].join("::")],
        Some("crate") => {
            from.truncate(1);
            rest = &path[1..];
        }
        Some("self") => rest = &path[1..],
        Some("super") => {
            while rest.first().is_some_and(|piece| piece == "super") {
                from.pop();
                rest = &rest[1..];
            }
        }
        _ => return vec![format!("{here}::{}", path.join("::")), path.join("::")],
    }
    from.extend(rest.iter().map(String::as_str));
    vec![from.join("::")]
}

/// One name a `pub use` gives, and the path it names. `public` is whether the `use` sits where another
/// module can reach it: only then is the name offered.
fn hand(name: &str, path: &[String], module: &str, public: bool, out: &mut Offered) {
    let name = format!("{module}::{name}");
    out.uses.insert(name.clone(), places(path, module));
    if public {
        out.handed.insert(name.clone());
        out.names.insert(name);
    }
}

/// The names one `pub use` hands on, each as the name it is offered under.
fn handed_on(tree: &UseTree, path: &[String], module: &str, public: bool, out: &mut Offered) {
    match tree {
        UseTree::Path(p) => {
            let mut longer = path.to_vec();
            longer.push(p.ident.to_string());
            handed_on(&p.tree, &longer, module, public, out);
        }
        UseTree::Name(n) => {
            let name = n.ident.to_string();
            if name == "self" {
                let name = path.last().cloned().unwrap_or(name);
                hand(&name, path, module, public, out);
            } else {
                let mut whole = path.to_vec();
                whole.push(name.clone());
                hand(&name, &whole, module, public, out);
            }
        }
        UseTree::Rename(r) => {
            if r.rename != "_" {
                let mut whole = path.to_vec();
                if r.ident != "self" {
                    whole.push(r.ident.to_string());
                }
                hand(&r.rename.to_string(), &whole, module, public, out);
            }
        }
        UseTree::Glob(_) => {
            if public {
                out.unread.push(format!(
                    "`{module}` hands on everything in `{}` with a `*`: name each one",
                    path.last().map_or("?", String::as_str)
                ));
            }
        }
        UseTree::Group(g) => {
            for item in &g.items {
                handed_on(item, path, module, public, out);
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
                out.other.insert(inner.clone());
                // What stands in a module's place in a build without a part of the program is not read: the module of
                // the same name beside it is, and the callers of the two are the same lines, so the compiler holds the
                // one to offering what the other does (the check of a build without `planning`).
                let stands_beside = |other: &Item| matches!(other, Item::Mod(o) if o.ident == m.ident && !has_attribute(&o.attrs, "path"));
                if has_attribute(&m.attrs, "path")
                    && only_without_a_part(&m.attrs)
                    && items.iter().any(stands_beside)
                {
                    continue;
                }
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
                // A `pub use` no other module can reach offers nothing, and may be what one that can names.
                if is_pub(&u.vis) && !only_in_tests(&u.attrs) {
                    let rooted: Vec<String> =
                        u.leading_colon.iter().map(|_| String::new()).collect();
                    handed_on(&u.tree, &rooted, module, public, out);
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
                // A lifetime of the `impl` block changes no call. A type it is written over does, and the function's
                // line ends with the block it stands in, `in impl<T: Clone> Wrap<T>`.
                let over_a_type = i.generics.where_clause.is_some()
                    || i.generics
                        .params
                        .iter()
                        .any(|p| !matches!(p, GenericParam::Lifetime(_)));
                for member in &i.items {
                    let (vis, name, sig) = match member {
                        ImplItem::Fn(f) => (&f.vis, f.sig.ident.to_string(), Some(&f.sig)),
                        ImplItem::Const(c) => (&c.vis, c.ident.to_string(), None),
                        _ => continue,
                    };
                    if !is_pub(vis) {
                        continue;
                    }
                    let call = sig.map(|sig| {
                        let call = call_of(sig)?;
                        if over_a_type {
                            in_its_block(call, i)
                        } else {
                            Ok(call)
                        }
                    });
                    out.of_types.push(Member {
                        beside: module.to_string(),
                        on: on.ident.to_string(),
                        name,
                        call,
                    });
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
                    out.other.insert(format!("{top}::{ident}"));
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
        let place = format!("{module}::{name}");
        match item {
            Item::Fn(f) if is_pub(vis) => keep(&mut out.free, place.clone(), call_of(&f.sig)),
            // A function no other module can name is offered by nothing.
            Item::Fn(_) => {}
            Item::Trait(t) if is_pub(vis) => {
                let mut functions = Calls::new();
                for member in &t.items {
                    if let TraitItem::Fn(f) = member
                        && !only_in_tests(&f.attrs)
                    {
                        keep(&mut functions, f.sig.ident.to_string(), call_of(&f.sig));
                    }
                }
                out.traits.insert(place.clone(), functions);
            }
            Item::Struct(_) | Item::Enum(_) | Item::Union(_) | Item::Type(_) => {
                out.defined.push((module.to_string(), name));
                out.other.insert(place.clone());
            }
            _ => {
                out.other.insert(place.clone());
            }
        }
        if public && is_pub(vis) {
            out.names.insert(place);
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

/// Every name the module in `src` offers, with the `pub` members of each offered type. What each name
/// is, and so how each function is called, is said once every module is read (`settle`).
fn read(module: &str, src: &Path, load: Load) -> Offered {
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
    let mut functions = Calls::new();
    for Member {
        beside,
        on,
        name: member,
        call,
    } in &of_types
    {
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
                match call {
                    Some(call) => keep(&mut functions, format!("{name}::{member}"), call.clone()),
                    None => {
                        out.other.insert(format!("{name}::{member}"));
                    }
                }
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
    for (name, call) in functions {
        keep(&mut out.free, name, call);
    }
    out
}

/// What a name stands for.
enum What<'a> {
    Function(&'a Result<Call, String>),
    Trait(&'a Calls),
    /// A type, a constant, a module or a macro: nothing that is called.
    Other,
    /// Nothing the walk read: a thing from outside the workspace, or a path the walk cannot follow.
    Unknown,
}

/// What the first of these places that holds anything holds, following each `pub use` to what it names.
fn what_is<'a>(all: &'a BTreeMap<String, Offered>, places: &[String], steps: usize) -> What<'a> {
    for place in places {
        let module = place.split("::").next().unwrap_or(place);
        let Some(home) = all.get(module) else {
            continue;
        };
        let (function, of_a_trait) = (home.free.get(place), home.traits.get(place));
        // How it is called is said, and held, in the shared module's own document.
        if module.starts_with(the_modules::BUILT_ON) && (function.is_some() || of_a_trait.is_some())
        {
            return What::Other;
        }
        if let Some(call) = function {
            return What::Function(call);
        }
        if let Some(functions) = of_a_trait {
            return What::Trait(functions);
        }
        // A module and what it hands on may share one name, `mod export; pub use export::export;`: the function is
        // looked for first, and the module is what is left.
        let a_thing_not_called = home.other.contains(place);
        if let Some(next) = home.uses.get(place)
            && steps < 16
        {
            match what_is(all, next, steps + 1) {
                What::Other | What::Unknown if a_thing_not_called => {}
                found => return found,
            }
        }
        if a_thing_not_called {
            return What::Other;
        }
    }
    What::Unknown
}

/// Says what each offered name is, once every module is read: a function is given its line, and a
/// trait the lines of its functions, each under the name it is called by. A name the walk cannot
/// place is said, since it may be a function.
fn settle(all: &mut BTreeMap<String, Offered>) {
    fn line(
        name: &str,
        with: &str,
        call: &Result<Call, String>,
    ) -> Result<(String, Called), String> {
        match call {
            Ok(call) => Ok((
                name.to_string(),
                Called {
                    with: with.to_string(),
                    line: call.line(name),
                },
            )),
            Err(why) => Err(format!("`{name}` {why}")),
        }
    }
    let mut said = Vec::new();
    for (module, offered) in all.iter() {
        for name in &offered.names {
            if name.ends_with('!') {
                continue;
            }
            match what_is(all, std::slice::from_ref(name), 0) {
                What::Function(call) => said.push((module.clone(), line(name, name, call))),
                What::Trait(functions) => {
                    for (function, call) in functions {
                        let whole = format!("{name}::{function}");
                        said.push((module.clone(), line(&whole, name, call)));
                    }
                }
                What::Other => {}
                What::Unknown => said.push((
                    module.clone(),
                    Err(format!(
                        "`{name}` is offered and the walk cannot find what it is, to say whether it is a \
                         function: it is handed on from outside the workspace's modules, or by a path the \
                         walk does not follow"
                    )),
                )),
            }
        }
    }
    for (module, what) in said {
        let Some(offered) = all.get_mut(&module) else {
            continue;
        };
        match what {
            Ok((name, called)) => {
                offered.calls.insert(name, called);
            }
            Err(why) => offered.unread.push(why),
        }
    }
}

/// What one module offers, read alone: a name it hands on from another module is not found.
fn offered(module: &str, src: &Path, load: Load) -> Offered {
    let mut all = BTreeMap::from([(module.to_string(), read(module, src, load))]);
    settle(&mut all);
    all.remove(module).unwrap_or_default()
}

fn from_disk(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// What every module of the workspace offers, by module.
fn every_module() -> BTreeMap<String, Offered> {
    let mut out = BTreeMap::new();
    let root = workspace_root();
    let modules = the_modules::crate_folders(&root);
    // A shared module that one here is built on is read too, so that a name handed on from it is found; what it offers
    // is held to its own document in its own repository.
    let built_on: Vec<_> = the_modules::shared(&root)
        .iter()
        .filter(|(name, _)| !modules.contains_key(*name))
        .collect();
    for (name, folder) in modules.iter().chain(built_on.iter().copied()) {
        let found = read(name, &folder.join("src"), &from_disk);
        out.insert(name.clone(), found);
    }
    settle(&mut out);
    out.retain(|name, _| modules.contains_key(name));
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

/// Every interface document, in the order of their file names: the file as the repository names it,
/// and its text.
fn interface_documents() -> Vec<(String, String)> {
    let root = workspace_root();
    let folder = root.join("docs").join("interfaces");
    let mut out = Vec::new();
    for entry in fs::read_dir(&folder).expect("the documents have an interfaces folder") {
        let path = entry.expect("an interface document can be listed").path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let text = the_modules::document(&root, &path);
        let file = path.file_name().map_or_else(String::new, |name| {
            format!("docs/interfaces/{}", name.to_string_lossy())
        });
        out.push((file, text));
    }
    out.sort();
    out
}

/// The names every interface document lists, by the module each name begins with.
fn every_document() -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, text) in interface_documents() {
        for name in listed(&text) {
            let module = name.split("::").next().unwrap_or("").to_string();
            out.entry(module).or_default().insert(name);
        }
    }
    out
}

/// The title of the section that holds the lines, after its number.
const CALLS: &str = "How each function is called";

/// The name a line begins with, `module::Type::function`, after an `async` or an `unsafe`.
fn name_of(pieces: &[String]) -> Option<String> {
    let start = pieces
        .iter()
        .take_while(|piece| *piece == "async" || *piece == "unsafe")
        .count();
    let length = pieces[start..]
        .iter()
        .position(|piece| piece == "(" || piece == "<")?;
    let name = &pieces[start..start + length];
    let is_a_path = name.len() >= 3
        && name.len() % 2 == 1
        && name.iter().enumerate().all(|(at, piece)| {
            if at % 2 == 1 {
                piece == "::"
            } else {
                piece.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            }
        });
    is_a_path.then(|| name.concat())
}

/// The lines one document's section holds, each with the name it begins with, and what stands in the
/// section's block and cannot be read as a line. A line is carried on by the next one while a bracket
/// of it is open, or when the next one begins with a space.
fn lines_of(document: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut whole: Vec<String> = Vec::new();
    let (mut inside, mut fenced, mut open) = (false, false, 0_i32);
    for line in document.lines() {
        if line.starts_with("## ") && !fenced {
            inside = line.ends_with(CALLS);
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with("```") {
            (fenced, open) = (!fenced, 0);
            continue;
        }
        if !fenced || line.trim().is_empty() {
            continue;
        }
        match whole.last_mut() {
            Some(last) if open > 0 || line.starts_with(char::is_whitespace) => {
                last.push(' ');
                last.push_str(line.trim());
            }
            _ => {
                whole.push(line.trim().to_string());
                open = 0;
            }
        }
        for c in line.chars() {
            match c {
                '(' | '[' | '{' => open += 1,
                ')' | ']' | '}' => open -= 1,
                _ => {}
            }
        }
    }
    let (mut lines, mut unread) = (Vec::new(), Vec::new());
    for line in whole {
        match pieces_of(&line).map(|pieces| name_of(&pieces)) {
            Ok(Some(name)) => lines.push((name, line)),
            Ok(None) => unread.push(format!(
                "a line of the section \"{CALLS}\" is not a function written as it is called, \
                 `module::function(...)`: `{line}`"
            )),
            Err(e) => unread.push(format!(
                "a line of the section \"{CALLS}\" does not read ({e}): `{line}`"
            )),
        }
    }
    (lines, unread)
}

/// Every function's line, of every module, by the name the function is called by.
fn every_call(modules: BTreeMap<String, Offered>) -> BTreeMap<String, Called> {
    modules
        .into_values()
        .flat_map(|found| found.calls)
        .collect()
}

/// The lines a document is to hold: one for each function whose name it lists, and one for each
/// function of a trait it lists.
fn lines_for<'a>(
    document: &str,
    calls: &'a BTreeMap<String, Called>,
) -> BTreeMap<&'a str, &'a str> {
    let names = listed(document);
    calls
        .iter()
        .filter(|(_, called)| names.contains(&called.with))
        .map(|(name, called)| (name.as_str(), called.line.as_str()))
        .collect()
}

/// Where one document's lines and the code differ, either way, each with the lines as they should read.
fn differences(file: &str, document: &str, calls: &BTreeMap<String, Called>) -> Vec<String> {
    let (lines, unread) = lines_of(document);
    let mut wrong: Vec<String> = unread
        .into_iter()
        .map(|why| format!("{file}: {why}"))
        .collect();
    let code = lines_for(document, calls);
    let (mut seen, mut differ, mut missing) = (BTreeSet::new(), Vec::new(), Vec::new());
    for (name, line) in &lines {
        if !seen.insert(name.as_str()) {
            wrong.push(format!("{file}: `{name}` has two lines: keep one"));
            continue;
        }
        match (code.get(name.as_str()), calls.get(name)) {
            (Some(as_called), _) => {
                if pieces_of(as_called) != pieces_of(line) {
                    differ.push(*as_called);
                }
            }
            (None, Some(elsewhere)) => wrong.push(format!(
                "{file}: `{name}` has a line here and this document does not list `{}`: the line goes in \
                 the document that lists it",
                elsewhere.with
            )),
            (None, None) => wrong.push(format!(
                "{file}: `{name}` has a line and no module offers such a function: take the line out"
            )),
        }
    }
    for (name, as_called) in &code {
        if !seen.contains(name) {
            missing.push(*as_called);
        }
    }
    if !differ.is_empty() {
        wrong.push(format!(
            "{file}: lines that differ from how the code is called ({}). As they should read:\n{}",
            differ.len(),
            differ.join("\n")
        ));
    }
    if !missing.is_empty() {
        wrong.push(format!(
            "{file}: functions with no line ({}). Add:\n{}",
            missing.len(),
            missing.join("\n")
        ));
    }
    wrong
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
fn each_public_function_is_called_as_its_interface_document_says() {
    let calls = every_call(every_module());
    let mut wrong = Vec::new();
    for (file, text) in interface_documents() {
        wrong.extend(differences(&file, &text, &calls));
    }
    assert!(
        wrong.is_empty(),
        "how a module's public functions are called and what its interface documents say differ. Change \
         the function back, or change its line in the document's section \"{CALLS}\", in this pull \
         request. Every document's lines are printed whole by `cargo test -p host --test public_names -- \
         --ignored --nocapture print_how_each_function_is_called`.\n\n{}\n",
        wrong.join("\n\n")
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
    assert_eq!(modules.len(), 17, "the module list has seventeen modules");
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

/// Prints each document's lines, ready to put in its section "How each function is called":
/// `cargo test -p host --test public_names -- --ignored --nocapture print_how_each_function_is_called`.
#[test]
#[ignore = "prints how each function is called, a document at a time; it checks nothing"]
fn print_how_each_function_is_called() {
    let calls = every_call(every_module());
    for (file, text) in interface_documents() {
        let lines = lines_for(&text, &calls);
        println!("## {file}: {} functions", lines.len());
        for line in lines.values() {
            println!("{line}");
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

/// The lines of one made-up module `m` whose whole source is `lib`, all of which the walk can write.
fn calls_of(lib: &str) -> BTreeMap<String, Called> {
    let files = [("src/lib.rs", lib)];
    let load = in_memory(&files);
    let found = offered("m", Path::new("src"), &load);
    assert!(found.unread.is_empty(), "{:?}", found.unread);
    found.calls
}

fn lines(calls: &BTreeMap<String, Called>) -> Vec<&str> {
    calls.values().map(|called| called.line.as_str()).collect()
}

/// A made-up interface document: the names it lists, and the lines of its block.
fn document(names: &[&str], block: &[&str]) -> String {
    let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    format!(
        "## 9. The names in the code\n\n| What | Names in `m` |\n|---|---|\n| All of it | {} |\n\n\
         ## 10. How each function is called\n\nA test reads the block below.\n\n```text\n{}\n```\n",
        names.join(", "),
        block.join("\n")
    )
}

const SHELF: &str = "pub struct Shelf; pub struct Book;
     impl Shelf { pub fn find(&self, room: &str, limit: usize) -> Option<Book> { None } }
     pub fn count<T: Into<u64>>(shelf: &Shelf, floor: T) -> usize { 0 }";
const SHELF_NAMES: [&str; 4] = ["m::Shelf", "m::Book", "m::Shelf::find", "m::count"];
const FIND: &str = "m::Shelf::find(&self, room: &str, limit: usize) -> Option<Book>";
const COUNT: &str = "m::count<T: Into<u64>>(shelf: &Shelf, floor: T) -> usize";

/// What is wrong when the made-up module `SHELF` is held against a document with this block.
fn shelf_against(block: &[&str]) -> Vec<String> {
    differences(
        "made-up.md",
        &document(&SHELF_NAMES, block),
        &calls_of(SHELF),
    )
}

#[test]
fn a_function_is_written_as_it_is_called() {
    let calls = calls_of(
        "pub struct Shelf; pub struct Book; pub struct Lost;
         impl Shelf {
             pub fn open(place: &str, rooms: &[Book], mode: u8) -> Result<Shelf, Lost> { todo!() }
             pub fn get_many<K: AsRef<[u8]>,>(
                 &self,
                 room: &str, // which room
                 keys: &[K],
             ) -> Result<Vec<Option<Vec<u8>>>, Lost> { todo!() }
             pub fn put(&mut self, book: Book) {}
             pub fn close(self) {}
             pub fn boxed(self: Box<Self>) -> Box<dyn Iterator<Item = (Vec<u8>, Book)> + 'static> { todo!() }
             pub const fn count(&self) -> usize { 0 }
             pub fn with(mut self, mut books: Vec<Book>, (first, last): (u8, u8)) -> Self { self }
             pub fn each<'a, F>(&'a self, f: F) -> impl Iterator<Item = &'a Book> + 'a
             where
                 F: Fn(&Book) -> bool,
             { todo!() }
             fn own(&self) {}
         }
         pub async fn wait(until: u64) {}
         pub unsafe fn raw<'a>(at: *const u8, len: usize) -> &'a [u8] { todo!() }
         fn unseen(x: u8) {}",
    );
    assert_eq!(
        lines(&calls),
        [
            "m::Shelf::boxed(self: Box<Self>) -> Box<dyn Iterator<Item = (Vec<u8>, Book)> + 'static>",
            "m::Shelf::close(self)",
            "m::Shelf::count(&self) -> usize",
            "m::Shelf::each<'a, F>(&'a self, f: F) -> impl Iterator<Item = &'a Book> + 'a where F: Fn(&Book) -> bool",
            "m::Shelf::get_many<K: AsRef<[u8]>>(&self, room: &str, keys: &[K]) -> Result<Vec<Option<Vec<u8>>>, Lost>",
            "m::Shelf::open(place: &str, rooms: &[Book], mode: u8) -> Result<Shelf, Lost>",
            "m::Shelf::put(&mut self, book: Book)",
            "m::Shelf::with(self, books: Vec<Book>, (first, last): (u8, u8)) -> Self",
            "unsafe m::raw<'a>(at: *const u8, len: usize) -> &'a [u8]",
            "async m::wait(until: u64)",
        ]
    );
    // Each line belongs with its own name, which the names check lists.
    assert!(calls.iter().all(|(name, called)| *name == called.with));
}

#[test]
fn spacing_and_line_breaks_do_not_fail() {
    assert_eq!(shelf_against(&[FIND, COUNT]), Vec::<String>::new());
    let spaced = [
        "m::count<T:Into<u64>>(shelf:&Shelf,floor:T)->usize",
        "m :: Shelf :: find ( & self , room : & str , limit : usize ) -> Option < Book >",
    ];
    assert_eq!(shelf_against(&spaced), Vec::<String>::new());
    let broken = [
        "m::Shelf::find(",
        "&self,",
        "room: &str,",
        "limit: usize",
        ") -> Option<Book>",
        "m::count<T: Into<u64>>(shelf: &Shelf, floor: T)",
        "    -> usize",
    ];
    assert_eq!(shelf_against(&broken), Vec::<String>::new());
}

/// That one line of `SHELF`'s document fails, and the failure ends with the line as it should read.
fn fails_and_prints(changed: &str, as_it_should_read: &str) {
    let kept = if as_it_should_read == FIND {
        COUNT
    } else {
        FIND
    };
    let wrong = shelf_against(&[changed, kept]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].starts_with("made-up.md: lines that differ from how the code is called (1)")
            && wrong[0].ends_with(&format!("\n{as_it_should_read}")),
        "{wrong:?}"
    );
}

#[test]
fn a_changed_argument_type_fails() {
    fails_and_prints(
        "m::Shelf::find(&self, room: &String, limit: usize) -> Option<Book>",
        FIND,
    );
    fails_and_prints(
        "m::Shelf::find(&self, room: &str, limit: u64) -> Option<Book>",
        FIND,
    );
}

#[test]
fn a_changed_answer_fails() {
    fails_and_prints(
        "m::Shelf::find(&self, room: &str, limit: usize) -> Book",
        FIND,
    );
    fails_and_prints("m::Shelf::find(&self, room: &str, limit: usize)", FIND);
    fails_and_prints(
        "m::count<T: Into<u64>>(shelf: &Shelf, floor: T) -> Option<usize>",
        COUNT,
    );
}

#[test]
fn a_reordered_argument_fails() {
    fails_and_prints(
        "m::Shelf::find(&self, limit: usize, room: &str) -> Option<Book>",
        FIND,
    );
}

#[test]
fn a_changed_argument_name_receiver_or_bound_fails() {
    fails_and_prints(
        "m::Shelf::find(&self, hall: &str, limit: usize) -> Option<Book>",
        FIND,
    );
    fails_and_prints(
        "m::Shelf::find(&mut self, room: &str, limit: usize) -> Option<Book>",
        FIND,
    );
    fails_and_prints(
        "m::Shelf::find(self, room: &str, limit: usize) -> Option<Book>",
        FIND,
    );
    fails_and_prints(
        "m::count<T: Into<u32>>(shelf: &Shelf, floor: T) -> usize",
        COUNT,
    );
    fails_and_prints("m::count<T>(shelf: &Shelf, floor: T) -> usize", COUNT);
    fails_and_prints(
        "async m::count<T: Into<u64>>(shelf: &Shelf, floor: T) -> usize",
        COUNT,
    );
}

#[test]
fn a_missing_line_and_an_extra_line_each_fail() {
    let wrong = shelf_against(&[FIND]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].starts_with("made-up.md: functions with no line (1)")
            && wrong[0].ends_with(&format!("\n{COUNT}")),
        "{wrong:?}"
    );

    let wrong = shelf_against(&[FIND, COUNT, "m::Shelf::gone(&self) -> bool"]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].contains("`m::Shelf::gone` has a line and no module offers such a function"),
        "{wrong:?}"
    );

    // A document with no such section at all is missing every line.
    let wrong = differences(
        "made-up.md",
        "## 9. The names in the code\n\n`m::Shelf::find`, `m::count`\n",
        &calls_of(SHELF),
    );
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].ends_with(&format!("Add:\n{FIND}\n{COUNT}")),
        "{wrong:?}"
    );
}

#[test]
fn a_line_goes_in_the_document_that_lists_its_name() {
    let calls = calls_of(SHELF);
    let one = document(&["m::Shelf", "m::Shelf::find"], &[FIND, COUNT]);
    let wrong = differences("one.md", &one, &calls);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].contains("`m::count` has a line here and this document does not list `m::count`"),
        "{wrong:?}"
    );
    let other = document(&["m::Book", "m::count"], &[COUNT]);
    assert_eq!(
        differences("other.md", &other, &calls),
        Vec::<String>::new()
    );
    // A document that lists no function holds no line, and needs no section.
    let none = "## 9. The names in the code\n\n`m::Book`\n";
    assert_eq!(differences("none.md", none, &calls), Vec::<String>::new());
}

#[test]
fn only_lines_in_the_sections_block_are_read_from_a_document() {
    let document = "## 2. What crosses\n\n```text\nm::elsewhere(x: u8)\n```\n\n\
                    ## 9. The names in the code\n\n`m::listed`\n\n\
                    ## 10. How each function is called\n\nProse names `m::in_prose(x: u8)`.\n\n\
                    ```text\nm::first(x: u8) -> u8\n\nunsafe m::Kept::second<T>(\n&self,\n) -> T\n\
                    ## not a heading\njust words\nm::open(x: u8\n```\n\nMore prose, `m::after(x: u8)`.\n\n\
                    ## 11. After\n\n```text\nm::later(x: u8)\n```\n";
    let (lines, unread) = lines_of(document);
    assert_eq!(
        lines,
        [
            ("m::first".to_string(), "m::first(x: u8) -> u8".to_string()),
            (
                "m::Kept::second".to_string(),
                "unsafe m::Kept::second<T>( &self, ) -> T".to_string()
            ),
        ]
    );
    // What is in the block and is no line is said: a heading's text, words, a bracket left open.
    assert_eq!(unread.len(), 3, "{unread:?}");
    assert!(unread[0].contains("`## not a heading`"), "{unread:?}");
    assert!(unread[1].contains("`just words`"), "{unread:?}");
    assert!(unread[2].contains("`m::open(x: u8`"), "{unread:?}");

    // A line written twice is said, whichever of the two is right.
    let wrong = shelf_against(&[FIND, COUNT, FIND]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].contains("`m::Shelf::find` has two lines"),
        "{wrong:?}"
    );
}

#[test]
fn a_traits_functions_are_read() {
    let load = in_memory(&[(
        "src/lib.rs",
        "pub trait Reads: Sync {
             type Found;
             const LIMIT: usize;
             fn get(&self, id: &str) -> Option<Self::Found>;
             fn all(&self) -> Vec<Self::Found> { Vec::new() }
         }
         mod inner { pub trait Kept { fn kept(&mut self, by: &dyn super::Reads<Found = u8>) -> bool; } }
         pub use inner::Kept as Held;
         trait Own { fn own(&self); }
         pub struct Shelf;
         impl Reads for Shelf { fn get(&self, id: &str) -> Option<u8> { None } }",
    )]);
    let found = offered("m", Path::new("src"), &load);
    assert!(found.unread.is_empty(), "{:?}", found.unread);
    // The list of names is as it was: a trait's own name stands for its members there.
    let names: Vec<&str> = found.names.iter().map(String::as_str).collect();
    assert_eq!(names, ["m::Held", "m::Reads", "m::Shelf"]);
    assert_eq!(
        lines(&found.calls),
        [
            "m::Held::kept(&mut self, by: &dyn super::Reads<Found = u8>) -> bool",
            "m::Reads::all(&self) -> Vec<Self::Found>",
            "m::Reads::get(&self, id: &str) -> Option<Self::Found>",
        ]
    );

    // A trait's functions go in the document that lists the trait, and a changed one fails there.
    let listed = ["m::Held", "m::Reads", "m::Shelf"];
    let block: Vec<&str> = lines(&found.calls);
    assert_eq!(
        differences("made-up.md", &document(&listed, &block), &found.calls),
        Vec::<String>::new()
    );
    let wrong = differences(
        "made-up.md",
        &document(
            &listed,
            &[
                block[0],
                block[1],
                "m::Reads::get(&self, id: u64) -> Option<Self::Found>",
            ],
        ),
        &found.calls,
    );
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(wrong[0].ends_with(&format!("\n{}", block[2])), "{wrong:?}");
    let wrong = differences("made-up.md", &document(&listed, &block[1..]), &found.calls);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong[0].ends_with(&format!("Add:\n{}", block[0])),
        "{wrong:?}"
    );
}

#[test]
fn two_types_of_one_name_keep_their_own_functions() {
    let load = in_memory(&[
        ("src/lib.rs", "pub mod made; pub mod said;"),
        (
            "src/made.rs",
            "pub struct Drawn; impl Drawn { pub fn found(&self, at: u8) -> bool { true } }",
        ),
        (
            "src/said.rs",
            "pub struct Drawn; impl Drawn { pub fn found(&mut self, word: &str) {} pub fn new() -> Drawn { Drawn } }",
        ),
    ]);
    let found = offered("m", Path::new("src"), &load);
    assert!(found.unread.is_empty(), "{:?}", found.unread);
    assert_eq!(
        lines(&found.calls),
        [
            "m::made::Drawn::found(&self, at: u8) -> bool",
            "m::said::Drawn::found(&mut self, word: &str)",
            "m::said::Drawn::new() -> Drawn",
        ]
    );
}

/// What made-up modules offer, read together as the workspace's are: each from `<name>/src`.
fn offered_together(modules: &[&str], load: Load) -> BTreeMap<String, Offered> {
    let mut all = BTreeMap::new();
    for module in modules {
        let found = read(module, &Path::new(module).join("src"), load);
        all.insert((*module).to_string(), found);
    }
    settle(&mut all);
    all
}

#[test]
fn a_function_handed_on_is_written_under_the_name_it_is_offered_by() {
    let load = in_memory(&[
        (
            "a/src/lib.rs",
            "mod deep; pub use deep::{make as build, Asks, Plain, LIMIT}; pub use self::deep::inner;
             pub use crate::deep::inner::far;",
        ),
        (
            "a/src/deep.rs",
            "pub fn make(n: u8) -> Plain { Plain } pub trait Asks { fn ask(&self) -> u8; }
             pub struct Plain; pub const LIMIT: u8 = 1; pub mod inner { pub fn far(x: &str) {} }",
        ),
        (
            "b/src/lib.rs",
            "mod stages; pub use stages::{build, Asks as Questions, Plain}; pub use ::a::far as near;",
        ),
        ("b/src/stages.rs", "pub use a::{build, Asks, Plain};"),
    ]);
    let all = offered_together(&["a", "b"], &load);
    for found in all.values() {
        assert!(found.unread.is_empty(), "{:?}", found.unread);
    }
    let names: Vec<&str> = all["b"].names.iter().map(String::as_str).collect();
    assert_eq!(names, ["b::Plain", "b::Questions", "b::build", "b::near"]);
    assert_eq!(
        lines(&all["a"].calls),
        [
            "a::Asks::ask(&self) -> u8",
            "a::build(n: u8) -> Plain",
            "a::far(x: &str)"
        ]
    );
    assert_eq!(
        lines(&all["b"].calls),
        [
            "b::Questions::ask(&self) -> u8",
            "b::build(n: u8) -> Plain",
            "b::near(x: &str)"
        ]
    );
    assert_eq!(all["b"].calls["b::Questions::ask"].with, "b::Questions");
}

/// The shared module's own document has the lines, so here each is a name and no more.
#[test]
fn what_is_handed_on_from_a_shared_module_is_a_name_here_and_its_lines_are_there() {
    let load = in_memory(&[
        (
            "shared_a/src/lib.rs",
            "mod deep; pub use deep::Asks; pub fn make() -> u8 { 1 }",
        ),
        (
            "shared_a/src/deep.rs",
            "pub trait Asks { fn ask(&self) -> u8; }",
        ),
        (
            "a/src/lib.rs",
            "pub use shared_a::{Asks, make}; pub fn own() {}",
        ),
    ]);
    let all = offered_together(&["shared_a", "a"], &load);
    assert!(all["a"].unread.is_empty(), "{:?}", all["a"].unread);
    let names: Vec<&str> = all["a"].names.iter().map(String::as_str).collect();
    assert_eq!(names, ["a::Asks", "a::make", "a::own"]);
    assert_eq!(lines(&all["a"].calls), ["a::own()"]);
}

/// Until 2026-12-26 the module was taken for the name, so how such a function is called was held by nothing.
#[test]
fn a_function_that_shares_its_modules_name_is_written_as_it_is_called() {
    let load = in_memory(&[
        (
            "a/src/lib.rs",
            "mod export; mod kept; pub use export::export; pub use kept::{kept, Held}; pub mod held;",
        ),
        ("a/src/export.rs", "pub fn export(n: u8) -> bool { true }"),
        (
            "a/src/kept.rs",
            "pub trait kept { fn ask(&self); } pub struct Held;",
        ),
        ("a/src/held.rs", "pub fn held() {}"),
    ]);
    let all = offered_together(&["a"], &load);
    assert!(all["a"].unread.is_empty(), "{:?}", all["a"].unread);
    assert_eq!(
        lines(&all["a"].calls),
        [
            "a::export(n: u8) -> bool",
            "a::held::held()",
            "a::kept::ask(&self)"
        ]
    );
}

#[test]
fn what_cannot_be_written_as_it_is_called_is_said_and_never_passed_over() {
    let load = in_memory(&[(
        "src/lib.rs",
        "pub extern \"C\" fn foreign(x: u8) {}
         pub fn marked(#[allow(unused)] x: u8) {}
         pub struct Wrap<T>(T);
         impl<T: Clone> Wrap<T> { pub fn get(&self) -> T { self.0.clone() } }
         #[cfg(unix)] pub fn two(x: u8) {}
         #[cfg(not(unix))] pub fn two(x: u16) {}
         #[cfg(unix)] pub fn same(x: u8) {}
         #[cfg(not(unix))] pub fn same(x: u8) { let _ = x; }
         pub trait Asks { fn ask(&self, #[allow(unused)] x: u8); fn fine(&self); }
         pub use elsewhere::Thing;
         mod inner { pub use other::*; }
         pub use inner::Lost;
         fn own(#[allow(unused)] x: u8) {}",
    )]);
    let found = offered("m", Path::new("src"), &load);
    assert_eq!(
        lines(&found.calls),
        [
            "m::Asks::fine(&self)",
            "m::Wrap::get(&self) -> T in impl<T: Clone> Wrap<T>",
            "m::same(x: u8)"
        ]
    );
    assert_eq!(found.unread.len(), 6, "{:?}", found.unread);
    for name in [
        "`m::foreign` is written `extern`",
        "`m::marked` has an argument under an attribute",
        "`m::two` is written twice",
        "`m::Asks::ask` has an argument under an attribute",
        "`m::Thing` is offered and the walk cannot find what it is",
        "`m::Lost` is offered and the walk cannot find what it is",
    ] {
        assert!(
            found.unread.iter().any(|why| why.starts_with(name)),
            "nothing says {name}: {:?}",
            found.unread
        );
    }
}

#[test]
fn a_stand_in_for_a_part_left_out_is_passed_over_only_beside_the_module_it_stands_for() {
    let real = "#[cfg(feature = \"part\")] pub mod of_it; ";
    let stands_in = "#[cfg(not(feature = \"part\"))] #[path = \"without.rs\"] pub mod of_it;";
    let placed = "#[path = \"without.rs\"] pub mod of_it;";
    for (lib, unread) in [
        (format!("{real}{stands_in}"), 0),
        (stands_in.to_string(), 1),
        (format!("{real}{placed}"), 1),
    ] {
        let read = [
            ("src/lib.rs", lib.as_str()),
            ("src/of_it.rs", "pub fn one() {}"),
        ];
        let load = in_memory(&read);
        let found = offered("m", Path::new("src"), &load);
        assert_eq!(found.unread.len(), unread, "{lib}: {:?}", found.unread);
    }
}
