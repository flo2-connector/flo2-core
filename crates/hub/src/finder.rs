//! The finder: how another design of the same hub is reached (interface 8, sections 2 and 3; detailed design 9,
//! `finder.rs`). Its shape is declared here and `host` supplies what stands behind it, one for each call (decided
//! 2026-12-02): `host` may use `hub`, and `hub` may not use `host`. `callpath` carries it, and hands the tools of
//! `hub` one that gives out read views only.
//!
//! A finder is made for one call and is good for that call only. It is already narrowed to the designs the caller
//! may read, so nothing here checks that, and nothing here can leave it out.
//!
//! **What a found design is** is the finder's own type, `D`. `hub` may not name what `tools` puts together, so the
//! finder `callpath` holds gives an open design as `tools` made it, which its stages run on, and the one a tool of
//! `hub` is handed gives a read view (`graph::View`). A function here that reads a pinned design takes a finder of any
//! reader (`graph::Reader`), and one that only asks who the members are a finder of any `D`; so a test hands either a
//! stand-in (since 2026-12-26).
//!
//! **A find waits for its answer.** `host` opens a design on tasks of its own, and a call runs on a thread it may
//! block, so the asks are plain functions: the waiting is `host`'s, behind them.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kinds::common::pin::Pin;

use crate::names_others::NamesOthers;
use crate::pins::Pins;
use crate::place::Says;

/// The time a call that reads other designs is allowed for reaching them, counted from when it arrived, as in
/// reflow2 (interface 8, rule 5).
pub const CALL_TIME: Duration = Duration::from_secs(25);

/// What reaches the other designs of a hub on one call: the three asks of interface 8, section 3.
pub trait Finder<D>: Debug + Send + Sync {
    /// The members of the hub the call came to; `None` when the design the call came to is no hub.
    fn members(&self) -> Option<Members>;

    /// The design of this id, open, and held open until the answer is dropped. `by` is when the call's own clock
    /// ends, for a call that has one: a design not open by then is [`NotFound::NotInTime`]. A call that was stopped
    /// is not waited for.
    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound>;

    /// Whether this is the design the call came to.
    fn is_here(&self, id: &str) -> bool;

    /// Whether the caller may read the design `id`, as the host said on this call: asked before a design is looked for
    /// whose name the caller did not give, so that what is said of one they may not read is only that. `None` where no
    /// other design is reached by its id, whatever a call says: on a person's own machine, and with no trusted gateway.
    fn may_read(&self, id: &str) -> Option<bool> {
        let _ = id;
        None
    }

    /// Every design the caller may read, as the host said on this call, in its order. `None` where no other design is
    /// reached by its id, and where the host sent no list.
    fn readable(&self) -> Option<Vec<String>> {
        None
    }

    /// What the design `id` said of the others when it was last closed, when it is still closed and nothing has written to
    /// it since: known without opening it. `None` for one the caller may not read, for one that is open, whose own pins
    /// say it now, and wherever that cannot be told; it is then found and read.
    fn said_when_closed(&self, id: &str) -> Option<Says> {
        let _ = id;
        None
    }

    /// The designs the one the call came to pins, which a call may be aimed at and a search may be over (interface 8,
    /// section 3, "A design that pins others"): on a person's own machine, where [`Finder::find`] gives each from its
    /// export. `None` where no pin is a way to another design, which is every hosted call; or why they could not be
    /// read.
    fn pins(&self) -> Option<Result<Pins, String>> {
        None
    }

    /// The export files the pins of a design name, on a person's own machine. `None` where no path is ever opened,
    /// whatever a pin says, which is every hosted call.
    fn exports(&self) -> Option<&dyn Exports> {
        None
    }
}

/// The exports pins name, each a file or a folder of them, read on a person's own machine and never written (interface
/// 8, section 5). `host` supplies it: where a path is, how large an export may be, and how long what was read is kept are `host`'s.
pub trait Exports: Debug + Send + Sync {
    /// What the file at `path`, as a pin writes it, holds.
    fn read(&self, path: &str) -> Result<Arc<Exported>, Unread>;

    /// Where the end of `path`, which begins at the root of the disk, names something in the design's own folder: each
    /// written from that folder, the longest first. A hub's folder copied from another machine holds the exports its pins
    /// name there. Nothing is read, and none is taken for the export: who asks looks at what it holds.
    fn in_its_own_folder(&self, path: &str) -> Vec<String> {
        let _ = path;
        Vec::new()
    }
}

/// What an export file holds, as far as a watch, a link or a reading of who names whom needs it: the file's own content,
/// and not what an import of it would make.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exported {
    /// The id of the design it holds.
    pub graph_id: String,
    /// The content hash worked out from the file, never the one written in it.
    pub content_hash: String,
    /// The ids of its records.
    pub ids: BTreeSet<String>,
    /// Those of the ids that are no work of its own: people, and the pins and references that stand for what is elsewhere.
    pub apart: BTreeSet<String>,
    /// The other designs it pins, in id order of the pins.
    pub pins: Vec<Pin>,
    /// What its records name of other designs.
    pub names_others: Vec<NamesOthers>,
}

/// Why an export file was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// There is nothing at the path.
    Missing,
    /// It could not be opened or read, with why.
    CouldNot(String),
    /// It is no export, with where it stops being one.
    NotAnExport(String),
    /// It names no design.
    NamesNoDesign,
    /// It is a folder, and holds no design as one file for each record and each link.
    NotALayout(NotALayout),
    /// It is a folder that was being written for as long as it was looked at: what was read would be some of the design
    /// it held and some of the one it will hold.
    BeingWritten,
    /// It is neither a file nor a folder.
    NotAFile,
    /// It is larger than is read.
    TooLarge {
        /// How large it is, in bytes.
        bytes: u64,
        /// The most that is read.
        most: u64,
    },
    /// The call was stopped before it was read.
    Stopped,
}

impl Unread {
    /// reflow2's state for it: `missing`, or `unreadable`.
    pub fn state(&self) -> &'static str {
        match self {
            Unread::Missing => "missing",
            _ => "unreadable",
        }
    }

    /// Why, in reflow2's words for a pin at `path` it could not read, and in this program's own where reflow2 would
    /// have read it.
    pub fn words(&self, path: &str) -> String {
        let could_not =
            |why: String| format!("the file at {path} could not be read as a design: {why}");
        match self {
            Unread::Missing => format!(
                "pinned by a committed export at {path}, which is missing on this machine, so nothing could read it"
            ),
            Unread::CouldNot(why) => {
                could_not(format!("failed to read the design from {path}: {why}"))
            }
            Unread::NotAnExport(why) => could_not(format!(
                "{path} is not a flo2-core or reflow2 export document: {why}"
            )),
            Unread::NamesNoDesign => {
                format!("the file at {path} names no design (it carries no graph_id)")
            }
            Unread::NotALayout(why) => could_not(
                why.words(path)
                    .or_else(|| why.own_words())
                    .unwrap_or_default(),
            ),
            _ => could_not(self.own_words().unwrap_or_default()),
        }
    }

    /// Why this program does not read what reflow2 would, or would wait on; `None` where reflow2 does not read it
    /// either.
    pub(crate) fn own_words(&self) -> Option<String> {
        Some(match self {
            Unread::NotALayout(why) => return why.own_words(),
            Unread::BeingWritten => {
                "it is a folder that was being written all the while it was looked at, so it was not read as a design; \
                 ask again when that is done"
                    .to_string()
            }
            Unread::NotAFile => "it is not a file".to_string(),
            Unread::TooLarge { bytes, most } => {
                format!("it is {bytes} bytes, and at most {most} are read")
            }
            Unread::Stopped => "the call was stopped before it was read".to_string(),
            _ => return None,
        })
    }
}

/// Why a folder holds no design. A place in it is said from the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotALayout {
    /// No file names the design.
    NoStamp,
    /// The file that names it is no stamp, with where it stops being one.
    NotAStamp(String),
    /// Something in it could not be read, or listed.
    CouldNot {
        /// `read` or `list`.
        act: &'static str,
        /// What.
        place: String,
        /// Why.
        why: String,
    },
    /// What is at this place is not named as the file of a record or a link.
    NotAnItemFile(String),
    /// A file holds no record and no link, with which and why.
    NotAnItem(String),
    /// Two files hold one record or one link, with which.
    NotOneDesign(String),
    /// What is at this place is neither a file nor a folder.
    NotAFile(String),
    /// It holds more files and folders than are looked at.
    TooMany {
        /// The most that are looked at.
        most: usize,
    },
    /// It holds folders in folders, deeper than is looked at.
    TooDeep {
        /// How deep is looked at.
        most: usize,
        /// The first that is deeper.
        place: String,
    },
}

impl NotALayout {
    /// Why, in reflow2's words for a pin at `path`; `None` where they are this program's own.
    fn words(&self, path: &str) -> Option<String> {
        let at = |place: &str| match path.ends_with('/') {
            true => format!("{path}{place}"),
            false => format!("{path}/{place}"),
        };
        Some(match self {
            NotALayout::NoStamp => format!(
                "{path} is not a flo2-core or reflow2 design: there is no design.json in it (an item layout always \
                 has one)"
            ),
            NotALayout::NotAStamp(why) => {
                format!(
                    "{} is not a flo2-core or reflow2 design stamp: {why}",
                    at("design.json")
                )
            }
            NotALayout::CouldNot { act, place, why } => {
                format!("cannot {act} {}: {why}", at(place))
            }
            NotALayout::NotAnItemFile(place) => format!(
                "{path} holds {place}, which is not an item file — a flo2-core or reflow2 item layout holds only .json \
                 items under nodes/ and edges/"
            ),
            NotALayout::NotAnItem(why) => why.clone(),
            NotALayout::NotOneDesign(why) => {
                format!("{path} cannot be read as one design: {why}")
            }
            NotALayout::NotAFile(_) | NotALayout::TooMany { .. } | NotALayout::TooDeep { .. } => {
                return None;
            }
        })
    }

    /// Why this program does not read what reflow2 would, or would wait on.
    fn own_words(&self) -> Option<String> {
        Some(match self {
            NotALayout::NotAFile(place) => format!("it holds {place}, which is not a file"),
            NotALayout::TooMany { most } => format!(
                "it is a folder that holds more than {most} files and folders, and no more are looked at"
            ),
            NotALayout::TooDeep { most, place } => format!(
                "it holds the folder {place}, and none more than {most} deep is looked at (a link to a folder it is in \
                 has no end)"
            ),
            _ => return None,
        })
    }
}

/// A found design, held open until this is dropped (interface 8, rule 7).
pub trait Held<D>: Debug {
    /// The design.
    fn design(&self) -> &D;

    /// Said by `callpath` once a call has run on the design, before the design is let go: what `host` keeps beside a
    /// store follows the design's own record, as it does for the design a call came to. An import into an empty
    /// design gives it the file's id, and the next open must find it by that id. Fails with why it could not.
    fn follow_the_record(&self) -> Result<(), String> {
        Ok(())
    }
}

/// A hub, and its members as the host named them on this call: each once, the hub itself left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Members {
    /// The hub's own id: the design the call came to.
    pub hub: String,
    /// The ids of all of them, in the order the host named them.
    pub named: Vec<String>,
    /// The ids of those the caller may read, in the same order.
    pub readable: Vec<String>,
    /// The ids of those the caller may not read, in the same order.
    pub not_readable: Vec<String>,
}

/// Why a design was not found, each with the words that say it to a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotFound {
    /// Not here: it does not exist, or the caller may not read it. The words do not say which.
    NotHere(String),
    /// It cannot be opened now: every open design is busy at the host's limit, its store would not open, or the
    /// call was stopped.
    NotNow(String),
    /// The call's clock ended before it was open.
    NotInTime(String),
    /// It is pinned by an export that could not be read, or by none: reflow2's state for that, and why. Of a call on a
    /// person's own machine alone.
    NotRead {
        /// `missing`, `unreadable`, `not_reached` or `nowhere`.
        state: &'static str,
        /// Why.
        why: String,
    },
}

impl NotFound {
    /// The words.
    pub fn words(&self) -> &str {
        match self {
            NotFound::NotHere(words)
            | NotFound::NotNow(words)
            | NotFound::NotInTime(words)
            | NotFound::NotRead { why: words, .. } => words,
        }
    }
}

/// The empty finder: of a call that has reached no design. It has no members, pins nothing and finds nothing. On a
/// person's own machine a call that has reached a design is handed `host`'s, which finds what that design pins
/// (interface 8, section 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Alone;

impl<D> Finder<D> for Alone {
    fn members(&self) -> Option<Members> {
        None
    }

    fn find(&self, id: &str, _by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound> {
        Err(NotFound::NotHere(format!(
            "design {id} was not read: this call has reached no design, and another is reached only from one."
        )))
    }

    fn is_here(&self, _id: &str) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_empty_finder_has_no_members_and_no_pins_opens_no_path_and_finds_nothing() {
        let finder: &dyn Finder<()> = &Alone;
        assert_eq!(finder.members(), None);
        assert!(finder.pins().is_none() && finder.exports().is_none());
        assert!(!finder.is_here("0123456789abcdef"));
        assert_eq!(finder.may_read("0123456789abcdef"), None);
        assert_eq!(finder.said_when_closed("0123456789abcdef"), None);
        let why = finder.find("0123456789abcdef", None).unwrap_err();
        assert!(matches!(why, NotFound::NotHere(_)), "{why:?}");
        assert!(
            why.words()
                .starts_with("design 0123456789abcdef was not read")
        );
    }

    /// Every reason a file was not read has a state of reflow2's and says the path; what this program does not read
    /// and reflow2 would says why in words of its own.
    #[test]
    fn why_a_file_was_not_read_is_reflow2s_state_and_words() {
        for (unread, state, says, own) in [
            (
                Unread::Missing,
                "missing",
                "which is missing on this machine",
                false,
            ),
            (
                Unread::CouldNot("denied".into()),
                "unreadable",
                "failed to read the design from b.json: denied",
                false,
            ),
            (
                Unread::NotAnExport("EOF".into()),
                "unreadable",
                "b.json is not a flo2-core or reflow2 export document: EOF",
                false,
            ),
            (
                Unread::NamesNoDesign,
                "unreadable",
                "names no design (it carries no graph_id)",
                false,
            ),
            (
                Unread::BeingWritten,
                "unreadable",
                "being written all the while",
                true,
            ),
            (Unread::NotAFile, "unreadable", "it is not a file", true),
            (
                Unread::TooLarge { bytes: 9, most: 8 },
                "unreadable",
                "it is 9 bytes, and at most 8 are read",
                true,
            ),
            (Unread::Stopped, "unreadable", "the call was stopped", true),
        ] {
            assert_eq!(unread.state(), state);
            let words = unread.words("b.json");
            assert!(words.contains(says) && words.contains("b.json"), "{words}");
            assert_eq!(unread.own_words().is_some(), own, "{unread:?}");
        }
    }

    /// Of a folder too, with each place in it said from where the pin's path is read, as reflow2 says it.
    #[test]
    fn why_a_folder_was_not_read_is_reflow2s_words_and_names_the_place() {
        let could_not = |why: &str| format!("the file at b/ could not be read as a design: {why}");
        for (why, says, own) in [
            (
                NotALayout::NoStamp,
                "b/ is not a flo2-core or reflow2 design: there is no design.json in it (an item layout always has one)",
                false,
            ),
            (
                NotALayout::NotAStamp("EOF".into()),
                "b/design.json is not a flo2-core or reflow2 design stamp: EOF",
                false,
            ),
            (
                NotALayout::CouldNot {
                    act: "list",
                    place: "nodes/T".into(),
                    why: "denied".into(),
                },
                "cannot list b/nodes/T: denied",
                false,
            ),
            (
                NotALayout::NotAnItemFile("nodes/a.md".into()),
                "b/ holds nodes/a.md, which is not an item file — a flo2-core or reflow2 item layout holds only .json items \
                 under nodes/ and edges/",
                false,
            ),
            (
                NotALayout::NotAnItem("nodes/a.json is neither".into()),
                "nodes/a.json is neither",
                false,
            ),
            (
                NotALayout::NotOneDesign("1 item(s)".into()),
                "b/ cannot be read as one design: 1 item(s)",
                false,
            ),
            (
                NotALayout::NotAFile("nodes/a.json".into()),
                "it holds nodes/a.json, which is not a file",
                true,
            ),
            (
                NotALayout::TooMany { most: 8 },
                "it is a folder that holds more than 8 files and folders, and no more are looked at",
                true,
            ),
            (
                NotALayout::TooDeep {
                    most: 8,
                    place: "nodes/a".into(),
                },
                "it holds the folder nodes/a, and none more than 8 deep is looked at (a link to a folder it is in has \
                 no end)",
                true,
            ),
        ] {
            let unread = Unread::NotALayout(why);
            assert_eq!(unread.state(), "unreadable");
            assert_eq!(unread.words("b/"), could_not(says));
            let without = could_not(says).replace("b/ ", "b ");
            assert_eq!(unread.words("b"), without);
            assert_eq!(unread.own_words().is_some(), own, "{unread:?}");
        }
    }
}
