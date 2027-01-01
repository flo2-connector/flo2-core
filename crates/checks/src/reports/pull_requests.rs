//! The pull requests and issues a text names, and the design pinned here whose repository each is of, for what a record's
//! text names ([`super::named_in_text`]; detailed design 7).
//!
//! A pin says where the design it names comes from (`source`), and a repository's address there is what a pull request is
//! matched to, by the whole name and never by a part of it. Where more than one pinned design could be meant, none is: no
//! link is better than a wrong one. reflow2 0.105.0 has none of this.

use graph::{GraphError, Reader};
use kinds::common::pin::{Pin, stated};

use crate::reads::pins;

/// What a repository's pull requests and issues are called in its web address.
const IN_AN_ADDRESS: [&str; 5] = ["pull", "pulls", "pull-requests", "issues", "merge_requests"];

/// What closes a word, or opens it, and is no part of a repository's name.
const AROUND_A_WORD: &str = "`*\"'()[]<>{},;“”‘’";

/// A design pinned here, and a repository it is recorded as being of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pinned {
    /// The pin's own id, and the id of the design it names.
    pub pin: String,
    pub design: String,
    host: String,
    owner: String,
    name: String,
}

/// A pull request or an issue as a text names it: the host and the owner are there when the text says them.
#[derive(Debug, PartialEq, Eq)]
struct Request<'a> {
    host: Option<&'a str>,
    owner: Option<String>,
    name: &'a str,
    number: &'a str,
}

/// A pull request or an issue as a text names it, kept apart from the text, to be matched where the repositories are known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    host: Option<String>,
    owner: Option<String>,
    name: String,
    number: String,
}

/// The repositories of the designs a design pins.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Repositories(Vec<Pinned>);

impl Repositories {
    /// Those these pins give as where their designs come from.
    pub fn of(pins: &[Pin]) -> Self {
        Self(of_the_pins(pins))
    }

    /// The pinned design whose pull request this is, and the pull request as `owner/name#163`; none where no repository is
    /// its own, or more than one design could be meant.
    pub fn design_of(&self, asked: &Asked) -> Option<(&str, String)> {
        let request = Request {
            host: asked.host.as_deref(),
            owner: asked.owner.clone(),
            name: &asked.name,
            number: &asked.number,
        };
        let (pinned, said) = of_one(&request, &self.0)?;
        Some((&pinned.design, said))
    }
}

/// Every pull request and issue a text names, whosever repository it is of, in order.
pub fn asked(text: &str) -> Vec<Asked> {
    if !may_be_in(text) {
        return Vec::new();
    }
    let named = requests(text).into_iter().map(|request| Asked {
        host: request.host.map(str::to_string),
        owner: request.owner,
        name: request.name.to_string(),
        number: request.number.to_string(),
    });
    named.collect()
}

/// The designs pinned here with the repositories they are of, in the order of the pins.
pub(super) fn repositories(reader: &dyn Reader) -> Result<Vec<Pinned>, GraphError> {
    Ok(of_the_pins(&pins(reader)?))
}

fn of_the_pins(pins: &[Pin]) -> Vec<Pinned> {
    let mut found = Vec::new();
    for pin in pins {
        let Some(design) = stated(&pin.graph_id) else {
            continue;
        };
        for word in pin.source.split_whitespace() {
            if let Some((host, path)) = address(word)
                && let Some((name, owner)) = repository(&path)
            {
                found.push(Pinned {
                    pin: pin.id.clone(),
                    design: design.trim().to_string(),
                    host: host.to_string(),
                    owner,
                    name: name.to_string(),
                });
            }
        }
    }
    found
}

/// The pinned designs whose pull requests `text` names, each with those named as `owner/name#163`, in order and once.
pub(super) fn named<'a>(text: &str, pinned: &'a [Pinned]) -> Vec<(&'a Pinned, String)> {
    let mut found: Vec<(&Pinned, String)> = Vec::new();
    for request in requests(text) {
        let Some((first, said)) = of_one(&request, pinned) else {
            continue;
        };
        if !found.iter().any(|(_, known)| *known == said) {
            found.push((first, said));
        }
    }
    found
}

/// The one pinned design a pull request is of, and the pull request in full; none when there is none, or more than one.
fn of_one<'a>(request: &Request<'_>, pinned: &'a [Pinned]) -> Option<(&'a Pinned, String)> {
    let mut of = pinned.iter().filter(|one| one.is_of(request));
    let first = of.next()?;
    if of.any(|other| other.pin != first.pin) {
        return None;
    }
    let said = format!("{}/{}#{}", first.owner, first.name, request.number);
    Some((first, said))
}

/// Whether a text may name a pull request at all, so that one that cannot asks for no pin.
pub(super) fn may_be_in(text: &str) -> bool {
    text.contains(['#', '!'])
        || text.contains("://")
        || text
            .split_whitespace()
            .any(|word| request_word(bare(word)).is_some() || is_pull(word))
}

impl Pinned {
    /// Upper and lower case are one, as on the sites that hold repositories.
    fn is_of(&self, request: &Request<'_>) -> bool {
        self.name.eq_ignore_ascii_case(request.name)
            && request
                .owner
                .as_ref()
                .is_none_or(|owner| self.owner.eq_ignore_ascii_case(owner))
            && request
                .host
                .is_none_or(|host| self.host.eq_ignore_ascii_case(host))
    }
}

/// A word without the signs around it. What ends a sentence stays, since the name before it is then no part of the next.
fn bare(word: &str) -> &str {
    word.trim_matches(|c| AROUND_A_WORD.contains(c))
}

/// Whether a part of an address or a name is written as a repository's name or its owner's is.
fn is_a_name(part: &str) -> bool {
    part.chars()
        .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        && part.chars().any(|c| c.is_ascii_alphanumeric())
}

/// The digits `text` begins with, when they are a whole number and not the start of a word.
fn number(text: &str) -> Option<&str> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let whole = !text[end..].starts_with(|c: char| c.is_alphanumeric() || c == '_');
    (end > 0 && whole).then(|| &text[..end])
}

/// A web address, or git's own, as its host and the parts of its path.
fn address(word: &str) -> Option<(&str, Vec<&str>)> {
    let word = bare(word);
    let (host, path) = if let Some((_, rest)) = word.split_once("://") {
        rest.split_once('/')?
    } else {
        word.strip_prefix("git@")?.split_once(':')?
    };
    let host = host.rsplit('@').next().unwrap_or(host);
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    (!host.is_empty()).then_some((host, parts))
}

/// The repository a path is of: its name, and its owner, which on some sites is several groups deep.
fn repository<'a>(path: &[&'a str]) -> Option<(&'a str, String)> {
    // What follows is inside the repository: a file, a branch, or another of its pages.
    let inside = ["-", "tree", "blob", "releases", "commit"];
    let end = path
        .iter()
        .skip(2)
        .position(|part| inside.contains(part) || IN_AN_ADDRESS.contains(part))
        .map_or(path.len(), |at| at + 2);
    let (last, owner) = path[..end].split_last()?;
    let name = last.trim_end_matches(['.', ':']);
    let name = name.strip_suffix(".git").unwrap_or(name);
    let named = !owner.is_empty() && owner.iter().chain([&name]).all(|part| is_a_name(part));
    named.then(|| (name, owner.join("/")))
}

/// `owner/name` or `name`, as a text says it outside an address.
fn said(path: &str) -> Option<(Option<String>, &str)> {
    let (owner, name) = match path.rsplit_once('/') {
        Some((owner, name)) => (Some(owner), name),
        None => (None, path),
    };
    let named = is_a_name(name) && owner.is_none_or(|owner| owner.split('/').all(is_a_name));
    named.then(|| (owner.map(str::to_string), name))
}

/// What follows `PR` in the same word, or nothing, when a word is one that says a pull request comes: `PR`, `PR163`, `MR`.
fn request_word(word: &str) -> Option<&str> {
    let rest = ["PR", "MR", "pr", "mr"]
        .into_iter()
        .find_map(|one| word.strip_prefix(one))?;
    let rest = rest.strip_prefix('s').unwrap_or(rest);
    (rest.is_empty() || rest.starts_with(|c: char| c == '#' || c.is_ascii_digit())).then_some(rest)
}

/// Whether a word is the first of "pull request".
fn is_pull(word: &str) -> bool {
    bare(word).eq_ignore_ascii_case("pull")
}

/// Every pull request and issue `text` names with its repository, in order.
fn requests(text: &str) -> Vec<Request<'_>> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut found = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if word.contains("://") {
            found.extend(by_address(word));
            continue;
        }
        let parts = word.split(|c: char| !(c.is_ascii_alphanumeric() || "-_./#!".contains(c)));
        for part in parts {
            if let Some((path, rest)) = part.split_once(['#', '!'])
                && let (Some((owner, name)), Some(number)) = (said(path), number(rest))
            {
                found.push(Request {
                    host: None,
                    owner,
                    name,
                    number,
                });
            }
        }
        found.extend(in_words(word, &words[at + 1..]));
    }
    found
}

/// `https://github.com/owner/name/pull/163`, and what other sites write for it.
fn by_address(word: &str) -> Option<Request<'_>> {
    let from = word.find("http").unwrap_or(0);
    let (host, path) = address(&word[from..])?;
    let at = path.iter().position(|part| IN_AN_ADDRESS.contains(part))?;
    let number = number(path.get(at + 1)?)?;
    let (name, owner) = repository(&path[..at])?;
    Some(Request {
        host: Some(host),
        owner: Some(owner),
        name,
        number,
    })
}

/// `name PR 163`, `owner/name PR #163`, `name pull request 163`: the repository is the word right before.
fn in_words<'a>(word: &'a str, after: &[&'a str]) -> Option<Request<'a>> {
    let (owner, name) = said(bare(word))?;
    if name.ends_with('.') || word.ends_with([',', ';']) {
        return None;
    }
    let (next, after) = after.split_first()?;
    let (rest, after) = match request_word(bare(next)) {
        Some(rest) => (rest, after),
        None if is_pull(next) => {
            let (next, after) = after.split_first()?;
            let is = ["request", "requests"]
                .iter()
                .any(|one| next.eq_ignore_ascii_case(one));
            is.then_some(("", after))?
        }
        None => return None,
    };
    let rest = if rest.is_empty() {
        bare(after.first()?)
    } else {
        rest
    };
    let number = number(rest.strip_prefix('#').unwrap_or(rest))?;
    Some(Request {
        host: None,
        owner,
        name,
        number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned(pin: &str, source: &str) -> Pinned {
        let (host, path) = address(source).expect("an address");
        let (name, owner) = repository(&path).expect("a repository");
        Pinned {
            pin: pin.into(),
            design: format!("id-of-{pin}"),
            host: host.into(),
            owner,
            name: name.into(),
        }
    }

    fn some() -> Vec<Pinned> {
        vec![
            pinned("dep:pump", "https://github.com/Works/pump"),
            pinned("dep:seal", "git@github.com:works/seal.kit.git"),
            pinned("dep:rig", "https://git.example.org/lab/rigs/test-rig.git"),
            pinned("dep:gauge-a", "https://github.com/a/gauge"),
            pinned("dep:gauge-b", "https://github.com/b/gauge/tree/main/x"),
            pinned("dep:one", "https://github.com/works/shared"),
            pinned("dep:two", "https://github.com/works/shared"),
        ]
    }

    #[test]
    fn a_pull_request_is_read_however_it_is_written() {
        let cases: [(&str, &[&str]); 24] = [
            ("After Works/pump#12 is merged.", &["Works/pump#12"]),
            (
                "(pump#12, seal.kit#3);",
                &["Works/pump#12", "works/seal.kit#3"],
            ),
            ("see:pump#12: and PUMP#12 again", &["Works/pump#12"]),
            (
                "https://github.com/works/pump/pull/12/files and <https://github.com/Works/pump/issues/7#c1>.",
                &["Works/pump#12", "Works/pump#7"],
            ),
            (
                "[it](https://git.example.org/lab/rigs/test-rig/-/merge_requests/4)",
                &["lab/rigs/test-rig#4"],
            ),
            ("lab/rigs/test-rig!5", &["lab/rigs/test-rig#5"]),
            (
                "`pump` PR 12, and “pump PR #13”",
                &["Works/pump#12", "Works/pump#13"],
            ),
            (
                "pump PR14; pump pull request 15.",
                &["Works/pump#14", "Works/pump#15"],
            ),
            ("pump pull request 15", &["Works/pump#15"]),
            (
                "My own work on the pump (PR 16 is merged).",
                &["Works/pump#16"],
            ),
            ("It needs the pump, PR 12 and a seal.", &[]),
            // The name ends a sentence, or the number is no number of a request.
            ("It is the pump. PR 12 is another's.", &[]),
            ("pump PR soon, pump#12ab, pump #12, pump 12", &[]),
            ("pump PRINT 12 and pump PRs", &[]),
            // Another's repository, or a fork of it: its numbers are its own.
            ("other/pump#12 and water-pump#12 and pump-x#3", &[]),
            ("https://git.example.org/works/pump/pull/12", &[]),
            // Two designs may be meant, so none is, until the owner says which.
            ("gauge#1", &[]),
            ("b/gauge#1", &["b/gauge#1"]),
            ("works/shared#1", &[]),
            // Not of a repository.
            ("#12 and PR 12", &[]),
            ("https://example.org", &[]),
            ("/#1 //#2 !3 é#4 —#5", &[]),
            ("https:///pull/1 http://a/pull/ pull/1", &[]),
            ("", &[]),
        ];
        let pins = some();
        for (text, expected) in cases {
            let found: Vec<String> = named(text, &pins).into_iter().map(|(_, s)| s).collect();
            assert_eq!(found, expected, "{text}");
            assert!(found.is_empty() || may_be_in(text), "{text}");
        }
    }
}
