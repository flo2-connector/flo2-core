//! Which designs of a hub are tied together by the records that name them, and by what (interface 10, section 11,
//! "`loop_status`: the reply field `designs_tied`"; detailed design 9, `tied.rs`).
//!
//! Work in one project names work in another: a pull request of it, a record of its design, or a link. Each design tells
//! what its own records name ([`crate::names_others`]); only the hub knows every repository and every design, so
//! whose each of them is, is worked out here. Two designs are tied by a record of one that names the other, and by a
//! record of the hub that names both. The owner's word of 2026-12-31 is that these links are made by flo2-core, marked as
//! not confirmed where nobody drew them, and worked out each time and stored nowhere.
//!
//! **Where.** On a person's own machine, where the design that pins others is their hub and each pinned one is read from
//! its export ([`crate::place`]). Behind a gateway a design would have to be opened for it, and nothing is read.

use std::collections::{BTreeMap, BTreeSet};

use checks::ChecksError;
use checks::reports::pull_requests::Repositories;
use kinds::common::pin::Pin;

use crate::far::Until;
use crate::finder::{Finder, NotFound};
use crate::names_others::{self, NamesOthers};
use crate::place::{NOT_IN_TIME, SaysOfOthers, in_words};

/// How many designs a record may name before it is read as a list of them, which says nothing of any two. Of the 1,203 records of
/// one hub of 29 designs itself (2027-01-01), 33 named two or three designs, three named 25 or more, and none a number between.
pub const A_LIST: usize = 5;

/// How many records of a pair are named.
pub const NAMED: usize = 3;

/// What ties the designs of a hub together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tied {
    /// Each two designs tied, those with the most records first.
    pub pairs: Vec<Pair>,
    /// How many records named more than [`A_LIST`] designs, and tie none.
    pub lists: usize,
    /// Each design that was not read, with why.
    pub not_read: Vec<(String, String)>,
}

/// Two designs of a hub, and what ties them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pair {
    /// The two, each its id and what the hub's pin calls it, in order of id.
    pub designs: [(String, String); 2],
    /// How many records tie them.
    pub records: usize,
    /// How many of those do it by a link that is drawn; the rest name by their text alone.
    pub linked: usize,
    /// The pull requests and issues of either that those records name, the most often named first.
    pub pull_requests: Vec<String>,
    /// The first [`NAMED`] of the records, those that name a pull request first.
    pub first: Vec<Tie>,
    /// What each says of the other with a pin, if either has one.
    pub said: Vec<Said>,
}

/// A record that ties two designs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tie {
    /// The design it is in.
    pub design: String,
    pub id: String,
    pub name: String,
}

/// What one of two designs says of the other.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    /// The design that says it.
    pub by: String,
    /// What its pin says the other is to it; empty when the pin does not say.
    pub relation: Vec<String>,
}

/// What was read of one pinned design.
struct Read {
    ids: BTreeSet<String>,
    pins: Vec<Pin>,
    names: Vec<NamesOthers>,
}

/// A design a record names.
#[derive(Default)]
struct Named {
    linked: bool,
    pull_requests: BTreeSet<String>,
}

/// What ties the designs that `here` pins; `None` where that is no hub on a person's own machine, or cannot be read.
pub fn tied<D: SaysOfOthers>(finder: &dyn Finder<D>, here: &str, until: &Until) -> Option<Tied> {
    if finder.members().is_some() {
        return None;
    }
    let exports = finder.exports()?;
    let pinned = finder.pins()?.ok()?.pinned;
    if pinned.is_empty() {
        return None;
    }
    let (pins, own) = match of_the_hub(finder, here, until) {
        Ok(read) => read,
        // Whose a repository is, the hub's own pins say: without them nothing ties anything.
        Err(why) => {
            return Some(Tied {
                not_read: vec![(here.into(), why)],
                ..Tied::default()
            });
        }
    };
    let mut tied = Tied::default();
    let mut read: BTreeMap<&str, Read> = BTreeMap::new();
    for one in &pinned {
        if until.by.is_some_and(|by| std::time::Instant::now() >= by) {
            tied.not_read.push((one.design.clone(), NOT_IN_TIME.into()));
            continue;
        }
        let export = one.readable(exports).and_then(|path| {
            exports.read(path).map_err(|why| NotFound::NotRead {
                state: why.state(),
                why: why.words(path),
            })
        });
        match export {
            Ok(export) => {
                let of = Read {
                    ids: export.ids.difference(&export.apart).cloned().collect(),
                    pins: export.pins.clone(),
                    names: export.names_others.clone(),
                };
                read.insert(&one.design, of);
            }
            Err(why) => tied.not_read.push((one.design.clone(), in_words(&why))),
        }
    }
    let whose = Whose::of(&pins, pinned.iter().map(|p| p.design.as_str()), &read);
    let mut pairs: BTreeMap<(&str, &str), Counted> = BTreeMap::new();
    let all = std::iter::once((here, &own)).chain(read.iter().map(|(id, of)| (*id, &of.names)));
    for (design, names) in all {
        for record in names {
            let named = whose.named_by(record, design);
            if named.len() > A_LIST {
                tied.lists += 1;
                continue;
            }
            let tie = || Tie {
                design: design.into(),
                id: record.id.clone(),
                name: record.name.clone(),
            };
            let mut add = |one: (&str, Option<&Named>), other: (&str, &Named)| {
                // Kept under the ids the whole reading holds, in their order.
                let key = whose.in_order(one.0, other.0)?;
                let linked = other.1.linked && one.1.is_none_or(|one| one.linked);
                let of_one = one.1.into_iter().flat_map(|one| &one.pull_requests);
                let requests = of_one.chain(&other.1.pull_requests);
                pairs.entry(key).or_default().add(tie(), linked, requests);
                Some(())
            };
            if design == here {
                let named: Vec<_> = named.iter().collect();
                for (at, (one, its)) in named.iter().enumerate() {
                    for (other, of_it) in &named[at + 1..] {
                        add((one, Some(its)), (other, of_it));
                    }
                }
            } else {
                for (other, of_it) in &named {
                    add((design, None), (other, of_it));
                }
            }
        }
    }
    let called = |id: &str| {
        let name = pinned.iter().find(|p| p.design == id);
        (
            id.to_string(),
            name.map(|p| p.name.clone()).unwrap_or_default(),
        )
    };
    let made = pairs.into_iter().map(|((one, other), counted)| {
        let said = [(one, other), (other, one)]
            .into_iter()
            .filter_map(|(by, of)| says(by, &read.get(by)?.pins, of));
        counted.pair([called(one), called(other)], said.collect())
    });
    tied.pairs = made.collect();
    // Stable, so two with as many records stay in order of their ids.
    tied.pairs
        .sort_by_key(|pair| std::cmp::Reverse(pair.records));
    Some(tied)
}

/// The hub's own pins, and what its records name of other designs; or why it was not read, in words.
fn of_the_hub<D: SaysOfOthers>(
    finder: &dyn Finder<D>,
    here: &str,
    until: &Until,
) -> Result<(Vec<Pin>, Vec<NamesOthers>), String> {
    let held = finder.find(here, until.by).map_err(|why| in_words(&why))?;
    let design = held.design();
    let view = design.view(until.stop.clone(), None);
    let pins = design.pins_of(&view).map_err(|why| why.to_string())?;
    let until = checks::Until(until.by);
    let own = design
        .records(&view)
        .and_then(|records| names_others::of_the_design(&view, &records, &pins, until));
    match own {
        Ok(own) => Ok((pins, own)),
        Err(ChecksError::Stopped) => Err(NOT_IN_TIME.into()),
        Err(why) => Err(why.to_string()),
    }
}

/// What the design `by` says of the design `of` with its pins, when it pins it.
fn says(by: &str, pins: &[Pin], of: &str) -> Option<Said> {
    let mut its = pins
        .iter()
        .filter(|pin| pin.graph_id.as_deref().map(str::trim) == Some(of))
        .peekable();
    its.peek()?;
    let mut relation: Vec<String> = its.flat_map(|pin| pin.relation.clone()).collect();
    relation.sort();
    relation.dedup();
    Some(Said {
        by: by.into(),
        relation,
    })
}

/// Whose a repository, a record and a design's id are, among the designs a hub pins.
struct Whose<'a> {
    designs: BTreeSet<&'a str>,
    repositories: Repositories,
    /// The one design that holds a record of this id; none when more than one does.
    records: BTreeMap<&'a str, Option<&'a str>>,
}

impl<'a> Whose<'a> {
    fn of(
        pins: &[Pin],
        designs: impl Iterator<Item = &'a str>,
        read: &'a BTreeMap<&'a str, Read>,
    ) -> Self {
        let mut records: BTreeMap<&str, Option<&str>> = BTreeMap::new();
        for (design, of) in read {
            for id in &of.ids {
                records
                    .entry(id)
                    .and_modify(|whose| *whose = None)
                    .or_insert(Some(design));
            }
        }
        Self {
            designs: designs.collect(),
            repositories: Repositories::of(pins),
            records,
        }
    }

    /// The designs a record of the design `its` names, other than `its`.
    fn named_by(&self, record: &NamesOthers, its: &str) -> BTreeMap<String, Named> {
        let mut named: BTreeMap<String, Named> = BTreeMap::new();
        for asked in &record.requests {
            if let Some((design, said)) = self.repositories.design_of(asked) {
                let of_it = named.entry(design.into()).or_default();
                of_it.pull_requests.insert(said);
            }
        }
        for id in &record.ids {
            if let Some(design) = self.holds(id) {
                named.entry(design.into()).or_default();
            }
        }
        for design in &record.linked {
            named.entry(design.clone()).or_default().linked = true;
        }
        named.retain(|design, _| design != its && self.designs.contains(design.as_str()));
        named
    }

    /// The design an id written in a text is of: the one that holds the record, or the one the id begins with, as an id of
    /// another design's is given by a hub (`<design>:<id>`) and kept by a reference (`xref:<design>:<id>`).
    fn holds(&self, id: &'a str) -> Option<&'a str> {
        if let Some(whose) = self.records.get(id) {
            return *whose;
        }
        let (design, record) = id.strip_prefix("xref:").unwrap_or(id).split_once(':')?;
        (!record.is_empty() && self.designs.contains(design)).then_some(design)
    }

    /// Two of the designs, in order of id.
    fn in_order(&self, one: &str, other: &str) -> Option<(&'a str, &'a str)> {
        let (one, other) = (*self.designs.get(one)?, *self.designs.get(other)?);
        Some(if one < other {
            (one, other)
        } else {
            (other, one)
        })
    }
}

/// What ties two designs, as it is counted.
#[derive(Default)]
struct Counted {
    records: usize,
    linked: usize,
    pull_requests: BTreeMap<String, usize>,
    /// The first records that name a pull request, and the first that do not.
    first: [Vec<Tie>; 2],
}

impl Counted {
    fn add<'r>(&mut self, tie: Tie, linked: bool, requests: impl Iterator<Item = &'r String>) {
        self.records += 1;
        self.linked += usize::from(linked);
        let mut names_one = false;
        for request in requests {
            *self.pull_requests.entry(request.clone()).or_default() += 1;
            names_one = true;
        }
        let first = &mut self.first[usize::from(!names_one)];
        if first.len() < NAMED {
            first.push(tie);
        }
    }

    fn pair(self, designs: [(String, String); 2], said: Vec<Said>) -> Pair {
        let mut requests: Vec<(String, usize)> = self.pull_requests.into_iter().collect();
        requests.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
        Pair {
            designs,
            records: self.records,
            linked: self.linked,
            pull_requests: requests.into_iter().map(|(said, _)| said).collect(),
            first: self.first.into_iter().flatten().take(NAMED).collect(),
            said,
        }
    }
}
