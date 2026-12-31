//! The pins a design keeps of the designs it depends on (detailed design 9, section 3): `external_dependency`
//! declares one and `upstream_status` says whether the design it names has moved since; and the pinned designs a
//! search did not look in, named beside its answer (interface 8, rule 9).
//!
//! **A pinned design is read through the finder and no other way** (interface 8, rule 1). Hosted, by its id, as a
//! read view of what the server holds, and its content fingerprint is worked out from that by `exchange` (choice H4);
//! a design the finder does not give is said to be not looked at, with why, in reflow2's own finding for something
//! nobody could look at (`not_observed`). On a person's own machine, since build 8, step 12, from the export file its
//! pin names, as reflow2 reads it: what the file holds is asked of the finder's [`Exports`], for this module opens no
//! file, and a file that cannot be read is said in reflow2's states. No address is fetched on either. What nobody
//! looked at is never read as unchanged.
//!
//! **One design is held at a time**, and let go before the next is asked for (choice H3).
//!
//! **What a design keeps of others is handed in, and so are the ways to write a pin and to work out a fingerprint**
//! (since 2026-12-26): `tools` has `kinds` read the pins and the references, and hands them here as they were read
//! ([`KeptOfOthers`]); a declaration is written by the function of `kinds` it is handed ([`Declares`]), and a pinned
//! design's fingerprint is worked out by `exchange`'s ([`Fingerprints`]). So nothing here names a store, a view or a
//! batch, and it is tested with none.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/depends.rs` (`reconcile_upstream`, `upstream_targets` and
//! their types), `crates/reflow2-mcp/src/tools/built.rs` (the two handlers) and `crates/reflow2-mcp/src/upstream.rs`
//! (`MAX_UPSTREAMS_READ`, `not_read_note`, `observe_one`, `pins_not_searched`, `not_searched_note`,
//! `far_nodes_not_in_their_export`) and `service/tracked.rs` (`pins_of`, `read_document`, `not_searched_entry`), in
//! reflow2's words but where interface 10, section 8, names a difference.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use exchange::{ExchangeError, Fingerprint};
use graph::{ById, GraphError, Reader, Record};
use kinds::Refused;
use kinds::common::design_reference::Reference;
use kinds::common::keep_prior::Revision;
use kinds::common::pin::{Declared, Pin, WatchedAt, may_declare, stated};
use kinds::requirement::handoff::{Received, Sent};
use serde::{Deserialize, Serialize};

use crate::finder::{CALL_TIME, Exports, Finder, Members, NotFound, Unread};

/// How long a declaration waits for the design it pins to open. It asks while its batch is open, so every other
/// writer of this design waits with it; half of what another write waits for its turn, so none is turned away for it.
const DECLARE_WAIT: Duration = Duration::from_secs(5);

/// The finding of a pinned design nobody could look at, and the state a baseline not taken is in.
const NOT_OBSERVED: &str = "not_observed";

/// Why a pin that names no design's id is read nowhere.
const NAMES_NO_ID: &str =
    "This pin names no design's id (`graph_id`), and a pinned design is read only by its id.";

/// Why, on a person's own machine, nobody looked at a design watched at a server.
const FETCHES_NOTHING: &str = "This program fetches no design from a server: watch it here by its export \
                               (`design_export`), or ask through a hub of the server that holds it.";

/// How the content fingerprint of a found design, whose id is given, is worked out: `exchange`'s, handed in by `tools`.
pub type Fingerprints<D> = fn(&D, &str) -> Result<Fingerprint, ExchangeError>;

/// How a pin is written into a batch `B`, with the refusals and the revision of it: `kinds`', handed in by `tools`.
pub type Declares<B> = fn(&mut B, &Pin) -> Result<Declared, Refused>;

/// What a design keeps of others, as `kinds` reads it from the design's view: plain data, read by `tools`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeptOfOthers {
    /// Every pin, in order of id.
    pub pins: Vec<Pin>,
    /// Of the interfaces a pin that says `uses` names, those this design holds no Interface for, by the pin's id. A pin
    /// that is not in it has none missing.
    pub interfaces_not_here: BTreeMap<String, Vec<String>>,
    /// Every reference to a record of another design, with its links.
    pub references: Vec<Reference>,
    /// Every requirement another design sent here.
    pub received: Vec<Received>,
    /// Everything this design sent to another.
    pub sent: Vec<Sent>,
}

/// `external_dependency`'s arguments (reflow2's `ExternalDependencyReq`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalDependency {
    pub id: String,
    /// This, `source` and `version` may be left out of a declaration made again, which keeps them; reflow2 asks for all
    /// three each time.
    pub name: Option<String>,
    pub source: Option<String>,
    pub version: Option<String>,
    pub components: Option<Vec<String>>,
    pub features: Option<Vec<String>>,
    pub declared_in: Option<String>,
    pub graph_id: Option<String>,
    pub design_export: Option<String>,
    pub design_export_seen_at: Option<String>,
    pub design_address: Option<String>,
    pub design_address_seen_at: Option<String>,
    pub note: Option<String>,
    pub relation: Option<Vec<String>>,
    pub interfaces: Option<Vec<String>>,
}

/// Whether a declaration took the pinned design's fingerprint, and why not (reflow2's `address_baseline`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Baseline {
    pub taken: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graph_id: Option<String>,
    /// How many records the design held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// What `external_dependency` wrote: the pin as stored, what a declaration made again moved, and its baseline.
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub record: Record,
    pub revision: Option<Revision>,
    /// Of a design watched at an address: its baseline, taken or not.
    pub address_baseline: Option<Baseline>,
    /// Of a design watched at an export's path: its baseline when it was not taken. reflow2 has no such field: it
    /// says nothing of a file it cannot read.
    pub export_baseline: Option<Baseline>,
}

/// Why a pinned design was not looked at.
enum NotLooked {
    /// The finder did not give it, or what it gave could not be read: the finding that says so, and why, in words.
    Because(Unseen),
    /// The call was stopped, so the whole answer ends here.
    Stopped(GraphError),
}

/// Why nothing was seen of a pinned design.
struct Unseen {
    /// `not_observed`; or, of an export file, `missing` or `unreadable`.
    state: &'static str,
    /// Why, for a watch: nothing where reflow2's finding says it all.
    why: String,
    /// Why, for a declaration.
    declared: String,
}

impl Unseen {
    /// Nobody could look, and this is why.
    fn nobody_looked(why: String) -> Self {
        Self {
            state: NOT_OBSERVED,
            declared: why.clone(),
            why,
        }
    }

    /// The export file at `path` could not be read; `here` says where it stands in the design's own folder, when it does.
    fn of_a_file(unread: &Unread, path: &str, here: Option<String>) -> Self {
        let declared = match unread {
            Unread::Missing => format!("there is no file at {path}."),
            _ => format!("{}.", unread.words(path)),
        };
        Self {
            state: unread.state(),
            declared: match &here {
                Some(here) => format!("{declared} {here}."),
                None => declared,
            },
            why: unread
                .own_words()
                .map(|why| format!("Why: {why}."))
                .or(here.map(|here| format!("{here}.")))
                .unwrap_or_default(),
        }
    }
}

/// Where the export of the design a pin names stands, when nothing is at the pin's path from the root of the disk and the
/// design's own folder holds that export under the end of the path: said, with how the pin is written so that it is read
/// there. Another export, or one that cannot be read, is not offered, and none is read in the place of the one the pin names:
/// that is the pin's to say.
fn it_stands_here(
    exports: &dyn Exports,
    unread: &Unread,
    path: &str,
    pin: &str,
    design: Option<&str>,
) -> Option<String> {
    if *unread != Unread::Missing {
        return None;
    }
    let design = design?;
    let here = exports
        .in_its_own_folder(path)
        .into_iter()
        .find(|here| exports.read(here).is_ok_and(|e| e.graph_id == design))?;
    Some(format!(
        "An export of design {design} stands in this design's own folder: with the `design_export` of {pin} written as \
         `{here}` it is read there, from any folder and in any copy of this one. `replace_text`, with the path that is \
         there as `old`, writes that and keeps the baseline; a new declaration takes a new one"
    ))
}

/// What was seen in a pinned design.
struct Seen {
    /// The design it is: the pin's own, unless an export file said another.
    graph_id: Option<String>,
    content_hash: String,
    records: usize,
    /// Of the records asked after, the ones it does not hold.
    gone: BTreeSet<String>,
}

/// Look at the design a pin names, through the finder, and let it go: its fingerprint, and which of the records
/// `asked` after it does not hold. On a person's own machine it is the export file the pin names that is looked at,
/// whatever design the pin says it holds, as reflow2 looks at it; elsewhere it is the design of the id the pin names,
/// whatever place the pin says.
fn look<D: Reader>(
    others: &dyn Finder<D>,
    fingerprint: Fingerprints<D>,
    pin: &Pin,
    by: Instant,
    asked: &[&str],
) -> Result<Seen, NotLooked> {
    if let Some(exports) = others.exports() {
        return look_at_its_export(exports, pin, asked);
    }
    let nobody = |why: String| NotLooked::Because(Unseen::nobody_looked(why));
    let Some(id) = stated(&pin.graph_id) else {
        return Err(nobody(NAMES_NO_ID.into()));
    };
    let held = others
        .find(id, Some(by))
        .map_err(|why| nobody(why.words().to_string()))?;
    let view = held.design();
    let could_not = |e: String| nobody(format!("design {id} could not be read right now: {e}"));
    let content = fingerprint(view, id).map_err(|e| match e {
        ExchangeError::Graph(e @ GraphError::Stopped) => NotLooked::Stopped(e),
        e => could_not(e.to_string()),
    })?;
    let mut gone = BTreeSet::new();
    for record in asked {
        match view.record_by_id(record) {
            Ok(ById::Absent) => {
                gone.insert(record.to_string());
            }
            Ok(_) => {}
            Err(e @ GraphError::Stopped) => return Err(NotLooked::Stopped(e)),
            Err(e @ GraphError::Storage(_)) => return Err(could_not(e.to_string())),
            // A text that can be no record's id names nothing there.
            Err(_) => {
                gone.insert(record.to_string());
            }
        }
    }
    Ok(Seen {
        graph_id: None,
        content_hash: content.content_hash,
        records: content.records,
        gone,
    })
}

/// [`look`], on a person's own machine.
fn look_at_its_export(exports: &dyn Exports, pin: &Pin, asked: &[&str]) -> Result<Seen, NotLooked> {
    let Some(path) = stated(&pin.design_export) else {
        return Err(NotLooked::Because(Unseen::nobody_looked(
            FETCHES_NOTHING.into(),
        )));
    };
    let exported = exports.read(path).map_err(|unread| match unread {
        Unread::Stopped => NotLooked::Stopped(GraphError::Stopped),
        unread => {
            let here = it_stands_here(exports, &unread, path, &pin.id, stated(&pin.graph_id));
            NotLooked::Because(Unseen::of_a_file(&unread, path, here))
        }
    })?;
    Ok(Seen {
        graph_id: Some(exported.graph_id.clone()),
        content_hash: exported.content_hash.clone(),
        records: exported.ids.len(),
        gone: asked
            .iter()
            .filter(|id| !exported.ids.contains(**id))
            .map(ToString::to_string)
            .collect(),
    })
}

/// The fingerprint a declaration records, and what its reply says of it.
fn take_baseline<D: Reader>(
    others: &dyn Finder<D>,
    fingerprint: Fingerprints<D>,
    pin: &Pin,
    place: &str,
) -> Result<(Option<String>, Baseline), Refused> {
    let by = Instant::now() + DECLARE_WAIT;
    match look(others, fingerprint, pin, by, &[]) {
        Ok(seen) => Ok((
            Some(seen.content_hash.clone()),
            Baseline {
                taken: true,
                fingerprint: Some(seen.content_hash),
                graph_id: pin.graph_id.clone(),
                nodes: Some(seen.records),
                state: None,
                note: None,
            },
        )),
        Err(NotLooked::Stopped(e)) => Err(e.into()),
        Err(NotLooked::Because(Unseen {
            state, declared, ..
        })) => {
            let (why, until) = if state == NOT_OBSERVED {
                (
                    format!("nobody looked at the design watched at {place}. {declared}"),
                    "the design is reached",
                )
            } else {
                (declared, "the file reads")
            };
            Ok((
                None,
                Baseline {
                    taken: false,
                    fingerprint: None,
                    graph_id: None,
                    nodes: None,
                    state: Some(state),
                    note: Some(format!(
                        "No baseline was taken: {why} The watch is recorded. upstream_status will report `{state}` \
                         until {until}, then `never_seen` until you re-declare to take the baseline."
                    )),
                },
            ))
        }
    }
}

/// Declare a design or a library this one depends on (reflow2's `external_dependency`). A declaration of an id
/// already here revises it: what it leaves out is kept, its watch included, and the baseline is taken again, because
/// declaring is the acknowledgement that someone has looked. `""` stops a watch, and naming one place drops the
/// other. A design that is not reached is declared all the same, and the reply says no baseline was taken. `pins` are
/// this design's as they stand in `batch`, and `declare` writes the one that comes of it: what a batch is, is not known
/// here, so nothing here can write through one itself.
pub fn external_dependency<D: Reader, B>(
    batch: &mut B,
    pins: Vec<Pin>,
    others: &dyn Finder<D>,
    fingerprint: Fingerprints<D>,
    declare: Declares<B>,
    args: ExternalDependency,
) -> Result<Declaration, Refused> {
    if stated(&args.design_export).is_some() && stated(&args.design_address).is_some() {
        return Err(Refused::Refusal(
            "external_dependency: name `design_address` (the server that holds the design) OR `design_export` (its \
             committed export, for a design still kept beside its repository), not both. A design is watched in ONE \
             place: two baselines for it disagree as soon as either copy moves."
                .into(),
        ));
    }
    let before = pins.into_iter().find(|p| p.id == args.id);
    if before.is_none() {
        let missing: Vec<&str> = [
            ("`name`", &args.name),
            ("`source`", &args.source),
            ("`version`", &args.version),
        ]
        .into_iter()
        .filter_map(|(field, given)| given.is_none().then_some(field))
        .collect();
        if !missing.is_empty() {
            return Err(Refused::Refusal(format!(
                "external_dependency: '{}' is no pin here yet, and a new one needs {}, not given. A pin already here is \
                 declared again with its `id` alone, and keeps what is left out; `upstream_status` lists the pins. \
                 Nothing was written.",
                args.id,
                missing.join(", ")
            )));
        }
    }
    let kept = before.clone().unwrap_or_default();
    let names_a_place =
        stated(&args.design_export).is_some() || stated(&args.design_address).is_some();
    let place = |given: Option<String>, was: Option<String>| {
        if names_a_place { given } else { given.or(was) }
    };
    let mut pin = Pin {
        id: args.id,
        name: args.name.unwrap_or(kept.name),
        source: args.source.unwrap_or(kept.source),
        version: args.version.unwrap_or(kept.version),
        components: args.components.unwrap_or(kept.components),
        features: args.features.unwrap_or(kept.features),
        declared_in: args.declared_in,
        // A blank id says nothing, and the one stored stays.
        graph_id: args
            .graph_id
            .filter(|g| !g.trim().is_empty())
            .or(kept.graph_id),
        design_export: place(args.design_export, kept.design_export),
        design_export_hash: None,
        design_export_seen_at: args.design_export_seen_at,
        design_address: place(args.design_address, kept.design_address),
        design_address_hash: None,
        design_address_seen_at: args.design_address_seen_at,
        note: args.note,
        relation: args.relation.unwrap_or(kept.relation),
        interfaces: args.interfaces.unwrap_or(kept.interfaces),
    };
    // Refused before another design is looked for: a declaration that will not be made costs nothing.
    may_declare(&pin)?;

    let watched = pin.watch().map(|w| match w.at {
        WatchedAt::Address(place) => (true, place.to_string()),
        WatchedAt::Export(place) => (false, place.to_string()),
    });
    let (mut address_baseline, mut export_baseline) = (None, None);
    if let Some((at_an_address, place)) = watched {
        let (hash, baseline) = take_baseline(others, fingerprint, &pin, &place)?;
        if at_an_address {
            pin.design_address_hash = hash;
            address_baseline = Some(baseline);
        } else {
            pin.design_export_hash = hash;
            export_baseline = Some(baseline).filter(|b| !b.taken);
        }
    }
    // The day a baseline was taken is kept only while it is still true: the same place, the same fingerprint, and no
    // day given on this call.
    if let Some(before) = &before {
        if pin.design_export_seen_at.is_none()
            && pin.design_export_hash.is_some()
            && pin.design_export == before.design_export
            && pin.design_export_hash == before.design_export_hash
        {
            pin.design_export_seen_at = before.design_export_seen_at.clone();
        }
        if pin.design_address_seen_at.is_none()
            && pin.design_address_hash.is_some()
            && pin.design_address == before.design_address
            && pin.design_address_hash == before.design_address_hash
        {
            pin.design_address_seen_at = before.design_address_seen_at.clone();
        }
    }
    let written = declare(batch, &pin)?;
    Ok(Declaration {
        record: written.record,
        revision: written.revision,
        address_baseline,
        export_baseline,
    })
}

/// One thing to say of a pin, of a link into another design, or of what another design sent (reflow2's
/// `UpstreamFinding`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpstreamFinding {
    /// Of a pin's watch: `moved`, `unchanged`, `never_seen`, `not_observed` or `not_watched`; and of one at an export
    /// file, `missing`, `unreadable` or `graph_id_mismatch`. Of how the design stands to this one:
    /// `relation_not_stated` or `no_interface_to_follow`. Of a link: `link_into_undeclared_design`,
    /// `link_far_end_stale`, `link_far_end_unreachable`, `link_far_end_moved` or `link_unbaselined`. Of what was sent
    /// here: `received_waiting`.
    pub kind: &'static str,
    /// The pin's id, or the reference's.
    pub dependency: String,
    pub name: String,
    pub design_export: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_address: Option<String>,
    pub detail: String,
}

/// How a pinned design stands to this one, as its pin says (reflow2's `MemberRelation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MemberRelation {
    pub dependency: String,
    pub name: String,
    pub graph_id: String,
    /// `part_of`, `uses` or both; `not stated`, written out, when the pin does not say.
    pub relation: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub interfaces: Vec<String>,
    /// The pin's `version`: where this design last reviewed the other.
    pub reviewed_revision: String,
    /// The kind of the pin's watch finding.
    pub record_state: String,
}

/// The pinned designs a pass did not come to in the call's time (reflow2's `UpstreamNotRead`, which counts them past the
/// sixteenth).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotRead {
    pub count: usize,
    pub dependencies: Vec<String>,
    pub note: String,
}

/// What this design's pins, its links into other designs and what those sent it come to (reflow2's
/// `UpstreamReport`, with `not_read` beside it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpstreamReport {
    pub findings: Vec<UpstreamFinding>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<MemberRelation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<Reference>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub received: Vec<Received>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sent: Vec<Sent>,
    /// How many pins name another design, and how many of all say where to watch it.
    pub designs_declared: usize,
    pub watched: usize,
    pub note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_read: Option<NotRead>,
}

/// What a pass over the watched pins saw, by the pin's id: a pin the pass did not come to is not in it.
type Looked = BTreeMap<String, Result<Seen, Unseen>>;

/// Has a design this one depends on moved since it was declared (reflow2's `upstream_status`)? Each watched pin's
/// design is looked at through the finder, one after another, under the call's one clock, counted from when it `arrived`;
/// the finding of one not reached says so and why, and those the time left out are named in `not_read`. No count bounds
/// them: what a pass may cost is time. Nothing is written: the baselines stay as they are.
/// `kept` is what this design keeps of others.
pub fn upstream_status<D: Reader>(
    kept: KeptOfOthers,
    others: &dyn Finder<D>,
    fingerprint: Fingerprints<D>,
    arrived: Instant,
) -> Result<UpstreamReport, GraphError> {
    let KeptOfOthers {
        pins: declared,
        interfaces_not_here,
        references,
        received,
        sent,
    } = kept;
    let watched: Vec<&Pin> = declared.iter().filter(|p| p.watch().is_some()).collect();
    let by = arrived + CALL_TIME;
    let (mut looked, mut skipped) = (Looked::new(), Vec::new());
    for pin in &watched {
        if Instant::now() >= by {
            skipped.push(pin);
            continue;
        }
        let asked: Vec<&str> = references
            .iter()
            .filter(|r| pin.graph_id.as_deref() == Some(r.design.as_str()))
            .map(|r| r.node_id.as_str())
            .collect();
        let seen = match look(others, fingerprint, pin, by, &asked) {
            Ok(seen) => Ok(seen),
            Err(NotLooked::Because(why)) => Err(why),
            Err(NotLooked::Stopped(e)) => return Err(e),
        };
        looked.insert(pin.id.clone(), seen);
    }

    let mut findings: Vec<UpstreamFinding> = declared
        .iter()
        .filter_map(|pin| of_the_watch(pin, looked.get(&pin.id), others.exports().is_some()))
        .collect();
    let note = the_note(&declared, watched.len(), &findings);
    let record_state: BTreeMap<String, &'static str> = findings
        .iter()
        .map(|f| (f.dependency.clone(), f.kind))
        .collect();

    let mut members = Vec::new();
    let mut unlinked = 0usize;
    for pin in &declared {
        let Some(graph_id) = stated(&pin.graph_id) else {
            continue;
        };
        let missing = interfaces_not_here
            .get(&pin.id)
            .map_or(&[][..], Vec::as_slice);
        if let Some(finding) = of_the_relation(pin, graph_id, missing) {
            unlinked += 1;
            findings.push(finding);
        }
        members.push(MemberRelation {
            dependency: pin.id.clone(),
            name: pin.name.clone(),
            graph_id: graph_id.to_string(),
            relation: if pin.relation.is_empty() {
                vec!["not stated".to_string()]
            } else {
                pin.relation.clone()
            },
            interfaces: pin.interfaces.clone(),
            reviewed_revision: pin.version.clone(),
            record_state: record_state
                .get(&pin.id)
                .copied()
                .unwrap_or("not_watched")
                .to_string(),
        });
    }

    findings.extend(
        references
            .iter()
            .filter_map(|r| of_a_link(r, &declared, &looked)),
    );

    findings.extend(waiting(&received));

    Ok(UpstreamReport {
        findings,
        members,
        references,
        received,
        sent,
        designs_declared: declared
            .iter()
            .filter(|p| stated(&p.graph_id).is_some())
            .count(),
        watched: watched.len(),
        note: if unlinked > 0 {
            format!(
                "{note} {unlinked} member design(s) are linked by nothing a cross-design ripple could follow: see the \
                 relation_not_stated and no_interface_to_follow findings."
            )
        } else {
            note
        },
        not_read: (!skipped.is_empty()).then(|| NotRead {
            count: skipped.len(),
            dependencies: skipped.iter().map(|p| p.name.clone()).collect(),
            note: format!(
                "{} declared upstream design(s) were NOT opened by this pass: the call's time, {} seconds, ran out \
                 first. Named here rather than dropped: a pass that quietly checks fewer than it knows about is the \
                 silent truncation this project refuses. They come back as `not_observed`, never as agreement. \
                 What was read is kept while the program stays open, so there the same call made again may reach more.",
                skipped.len(),
                CALL_TIME.as_secs()
            ),
        }),
    })
}

/// A finding on a pin, naming no place it is watched at.
fn on_the_pin(pin: &Pin, kind: &'static str, detail: String) -> UpstreamFinding {
    UpstreamFinding {
        kind,
        dependency: pin.id.clone(),
        name: pin.name.clone(),
        design_export: None,
        design_address: None,
        detail,
    }
}

/// What a pin's watch came to. A pin that names no design and nowhere to watch one is a code dependency, of which
/// nothing is said; one that names a design and nowhere to watch it is the silence worth reporting.
/// `reads_exports` when a path a pin names is read here, so one may be offered.
fn of_the_watch(
    pin: &Pin,
    looked: Option<&Result<Seen, Unseen>>,
    reads_exports: bool,
) -> Option<UpstreamFinding> {
    let name = &pin.name;
    let Some(watch) = pin.watch() else {
        let design = stated(&pin.graph_id)?;
        return Some(on_the_pin(
            pin,
            "not_watched",
            format!(
                "'{name}' names the flo2-core or reflow2 design '{design}' but gives nowhere to watch it, so nothing here \
                 can tell you when it moves. Declare `design_address`: the server that holds that design.{}",
                if reads_exports {
                    " For a design still kept beside its repository, `design_export` pointing at its committed export \
                     also works."
                } else {
                    ""
                }
            ),
        ));
    };
    let place = watch.at.place();
    let finding = |kind: &'static str, detail: String| UpstreamFinding {
        design_export: matches!(watch.at, WatchedAt::Export(_)).then(|| place.to_string()),
        design_address: matches!(watch.at, WatchedAt::Address(_)).then(|| place.to_string()),
        ..on_the_pin(pin, kind, detail)
    };
    let nobody_looked = format!(
        "Nobody looked at {place} on this pass, so this says nothing about whether '{name}' has moved."
    );
    let seen = match looked {
        None => return Some(finding(NOT_OBSERVED, nobody_looked)),
        Some(Err(Unseen { state, why, .. })) => {
            // Said after reflow2's own sentence, where it says more.
            let detail = match *state {
                NOT_OBSERVED => nobody_looked,
                "missing" => format!(
                    "'{name}' is declared to be watched at {place} and there is no file there. Either the upstream \
                     moved its record or the pointer is wrong."
                ),
                _ => format!(
                    "What is at {place} is not a readable flo2-core or reflow2 export, so '{name}' cannot be watched \
                     from there."
                ),
            };
            let detail = if why.is_empty() {
                detail
            } else {
                format!("{detail} {why}")
            };
            return Some(finding(state, detail));
        }
        Some(Ok(seen)) => seen,
    };
    // A file that holds another design: compared, the two would always disagree.
    if let (Some(want), Some(got)) = (stated(&pin.graph_id), seen.graph_id.as_deref())
        && want != got
    {
        return Some(finding(
            "graph_id_mismatch",
            format!(
                "'{name}' is declared against design '{want}' but the export at {place} belongs to '{got}'. Watching \
                 it would compare two different designs and always disagree."
            ),
        ));
    }
    Some(match watch.baseline {
        None => finding(
            "never_seen",
            format!(
                "{place} is readable but this design has never recorded what it looked like, so movement cannot be \
                 computed. Re-declare '{name}' to take the baseline."
            ),
        ),
        Some(baseline) if baseline == seen.content_hash => finding(
            "unchanged",
            format!(
                "'{name}' is exactly as this design last saw it{}.",
                watch
                    .seen_at
                    .map(|day| format!(", on {day}"))
                    .unwrap_or_else(|| ", on a date nobody recorded".into())
            ),
        ),
        Some(_) => finding(
            "moved",
            format!(
                "'{name}' HAS MOVED since this design last looked{}. It is pinned at version '{}'. Read what changed \
                 before assuming that pin still describes it, then re-declare to take a new baseline — nothing here \
                 updates it for you.",
                watch
                    .seen_at
                    .map(|day| format!(" on {day}"))
                    .unwrap_or_default(),
                pin.version
            ),
        ),
    })
}

/// The report's sentence on the watches: "nothing is watched" and "nothing has moved" never look alike.
fn the_note(declared: &[Pin], watched: usize, findings: &[UpstreamFinding]) -> String {
    let count = |kind: &str| findings.iter().filter(|f| f.kind == kind).count();
    let moved = count("moved");
    let unknown = count(NOT_OBSERVED) + count("missing") + count("unreadable");
    if declared.is_empty() {
        "Nothing is declared, so nothing can be watched. This is \"nobody has said\", never \"depends on nothing\"."
            .to_string()
    } else if watched == 0 {
        format!(
            "{} dependency(ies) name another flo2-core or reflow2 design and NONE names anywhere to watch it (an address \
             or an export), so this report is silent for want of a target rather than because nothing moved.",
            declared
                .iter()
                .filter(|p| stated(&p.graph_id).is_some())
                .count()
        )
    } else if moved == 0 && unknown > 0 {
        format!(
            "{watched} upstream design(s) watched. None has been SEEN to move, and {unknown} could not be read on \
             this pass, so for those nothing is known either way."
        )
    } else if moved == 0 {
        format!(
            "{watched} upstream design(s) watched, none moved since this design last looked. Findings that say no \
             baseline exists are listed rather than counted as agreement."
        )
    } else {
        format!("{moved} of {watched} watched upstream design(s) have moved.")
    }
}

/// What the pins that name a design leave unsaid of how that design stands to this one, for the person it is asked of: that
/// a pin does not say, or that a change has no interface to follow. One line for one question: where several pins leave the
/// same unsaid, one line names them all, and where one does, it is `upstream_status`' sentence. In id order of the pins, a
/// shared question where the first of them stands.
pub fn unlinked(pins: &[Pin], interfaces_not_here: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let asked = |pin: &Pin| -> Option<(Unsaid, String)> {
        let design = stated(&pin.graph_id)?;
        let missing = interfaces_not_here
            .get(&pin.id)
            .map_or(&[][..], Vec::as_slice);
        let detail = of_the_relation(pin, design, missing)?.detail;
        let unsaid = match (pin.relation.is_empty(), pin.interfaces.is_empty()) {
            (true, _) => Unsaid::HowItStands,
            (false, true) => Unsaid::WhatTheUseCrosses,
            // Which interfaces are missing is that pin's own.
            (false, false) => Unsaid::OfItsOwn,
        };
        Some((unsaid, detail))
    };
    let of_each: Vec<(&Pin, Unsaid, String)> = pins
        .iter()
        .filter_map(|pin| asked(pin).map(|(unsaid, detail)| (pin, unsaid, detail)))
        .collect();
    let mut lines = Vec::new();
    let mut said: Vec<Unsaid> = Vec::new();
    for (_, unsaid, detail) in &of_each {
        let same: Vec<&Pin> = of_each
            .iter()
            .filter(|(_, other, _)| other == unsaid)
            .map(|(pin, _, _)| *pin)
            .collect();
        if *unsaid == Unsaid::OfItsOwn || same.len() == 1 {
            lines.push(detail.clone());
        } else if !said.contains(unsaid) {
            said.push(*unsaid);
            lines.push(unsaid.of_all(&same));
        }
    }
    lines
}

/// What a pin leaves unsaid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unsaid {
    HowItStands,
    WhatTheUseCrosses,
    OfItsOwn,
}

impl Unsaid {
    /// The question asked once of several pins.
    fn of_all(self, pins: &[&Pin]) -> String {
        let names: Vec<String> = pins
            .iter()
            .map(|pin| {
                let design = pin.graph_id.as_deref().unwrap_or_default().trim();
                format!("'{}' ({design})", pin.name)
            })
            .collect();
        let (n, names) = (pins.len(), names.join(", "));
        match self {
            Unsaid::HowItStands => format!(
                "{n} pinned designs do not say how they stand to this design, so a change in one cannot be followed into \
                 another: {names}. Ask the person of each whether it is PART OF this design or a PEER this design USES (or \
                 both), and for a peer which interfaces it crosses; record it with external_dependency `relation` and \
                 `interfaces`."
            ),
            _ => format!(
                "{n} pinned designs are recorded as peers this design USES, and their pins name no interface the use \
                 crosses, so a ripple has nothing to follow into them: {names}. Name them in `interfaces` and mirror each \
                 one here."
            ),
        }
    }
}

/// Whether a change here could be followed into the pinned design: `None` when the pin says how it stands to this
/// one and names what a change crosses. `missing` are the interfaces it names that are not here.
fn of_the_relation(pin: &Pin, graph_id: &str, missing: &[String]) -> Option<UpstreamFinding> {
    let name = &pin.name;
    if pin.relation.is_empty() {
        return Some(on_the_pin(
            pin,
            "relation_not_stated",
            format!(
                "'{name}' (design {graph_id}) does not say how it stands to this design, so a change in one cannot be \
                 followed into the other. Ask the person whether it is PART OF this design or a PEER this design USES \
                 (or both), and for a peer which interfaces it crosses; record it with external_dependency `relation` \
                 and `interfaces`."
            ),
        ));
    }
    if !pin.is("uses") {
        return None;
    }
    let detail = if pin.interfaces.is_empty() {
        format!(
            "'{name}' is recorded as a peer this design USES, and the pin names no interface the use crosses, so a \
             ripple has nothing to follow into it. Name them in `interfaces` and mirror each one here."
        )
    } else if !missing.is_empty() {
        format!(
            "'{name}' is used across {}, and this design has no Interface {}, so a ripple cannot follow the use into \
             it. Mirror the member's surface here.",
            pin.interfaces.join(", "),
            missing.join(", ")
        )
    } else {
        return None;
    };
    Some(on_the_pin(pin, "no_interface_to_follow", detail))
}

/// What can be said of a link into another design, from this design's pin of it and what the pass saw there.
fn of_a_link(link: &Reference, declared: &[Pin], looked: &Looked) -> Option<UpstreamFinding> {
    let (design, far, name) = (&link.design, &link.node_id, &link.name);
    let finding = |kind: &'static str, detail: String| {
        Some(UpstreamFinding {
            kind,
            dependency: link.id.clone(),
            name: name.clone(),
            design_export: None,
            design_address: None,
            detail,
        })
    };
    let Some(pin) = declared
        .iter()
        .find(|p| p.graph_id.as_deref() == Some(design.as_str()))
    else {
        return finding(
            "link_into_undeclared_design",
            format!(
                "'{name}' links into design {design}, which this design does not declare, so nothing here can say \
                 whether {far} still exists or has changed. Declare that design with external_dependency (its \
                 graph_id, and where to watch it)."
            ),
        );
    };
    let place = pin
        .design_export
        .as_deref()
        .or(pin.design_address.as_deref())
        .unwrap_or("its record");
    let seen = match looked.get(&pin.id)? {
        Ok(seen) => seen,
        Err(Unseen { state, .. }) => {
            return finding(
                "link_far_end_unreachable",
                format!(
                    "unreachable: design {design}'s record at {place} could not be read on this pass \
                     ({state}), so whether {far} ('{name}') is still there is unknown, never read as holding."
                ),
            );
        }
    };
    if seen.gone.contains(far) {
        return finding(
            "link_far_end_stale",
            format!(
                "stale: design {design}'s record at {place} no longer holds {far} ('{name}'), so the link names \
                 nothing there and is never read as holding. Link to what it became, or remove the link."
            ),
        );
    }
    match link.fingerprint_at_link.as_deref() {
        Some(then) if then != seen.content_hash => finding(
            "link_far_end_moved",
            format!(
                "Design {design} has changed since the link to {far} ('{name}') was made. Re-read {far} there; if the \
                 link still holds, make it again to acknowledge, and if not, remove it."
            ),
        ),
        Some(_) => None,
        None => finding(
            "link_unbaselined",
            format!(
                "The link to {far} in design {design} was made before this design recorded a baseline of that design, \
                 so whether it moved since cannot be told. Make the link again to take one."
            ),
        ),
    }
}

/// What other designs sent here and this design's owner has not ruled on, one finding for each sending design.
fn waiting(received: &[Received]) -> Vec<UpstreamFinding> {
    let mut waiting: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for r in received.iter().filter(|r| r.status == "proposed") {
        waiting
            .entry(&r.from_design)
            .or_default()
            .push(&r.requirement_id);
    }
    waiting
        .into_iter()
        .map(|(from, ids)| UpstreamFinding {
            kind: "received_waiting",
            dependency: format!("received:{from}"),
            name: format!("sent from {from}"),
            design_export: None,
            design_address: None,
            detail: format!(
                "{} requirement(s) sent from design {from} wait on this design's owner: {}. Accept each \
                 (set_requirement_status) or drop it; until then it does not bind here.",
                ids.len(),
                ids.join(", ")
            ),
        })
        .collect()
}

/// A pinned design a search did not look in, where it could be read, and why it was not searched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotSearched {
    /// The pinned design's id.
    pub design: String,
    pub name: String,
    /// The pin's id here.
    pub dependency: String,
    pub read_at: ReadAt,
    /// Of a search that was to look in it: `missing`, `unreadable`, `not_reached`, `nowhere` or `not_read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<&'static str>,
    pub why: String,
}

/// Where a pinned design could be read; neither when its pin names nowhere.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ReadAt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

fn trimmed(text: &Option<String>) -> Option<String> {
    stated(text).map(|s| s.trim().to_string())
}

impl ReadAt {
    /// Where `pin` says the design is: its export when it names one, and its server otherwise.
    fn of(pin: &Pin) -> Self {
        let export = trimmed(&pin.design_export);
        let address = trimmed(&pin.design_address).filter(|_| export.is_none());
        Self { export, address }
    }
}

/// Every design that `pins`, a design's own, name and a search of that design did not look in, in the pins' order
/// (reflow2's `pins_not_searched`): a pin that names a design by its id, since a library left unsearched is no design. Nothing
/// is read. `is_there` says whether the export file a pin names is there: the caller looks, since `hub` touches no
/// file, and answers `None` where no file is looked at, which is a server that holds many designs.
pub fn not_searched(pins: Vec<Pin>, is_there: impl Fn(&str) -> Option<bool>) -> Vec<NotSearched> {
    let mut out = Vec::new();
    for pin in pins {
        let Some(design) = trimmed(&pin.graph_id) else {
            continue;
        };
        let read_at = ReadAt::of(&pin);
        let why = match (&read_at.export, &read_at.address) {
            (Some(path), _) => match is_there(path) {
                None => "pinned by an export path, which a server holding many designs does not read; this search \
                         covered this design only"
                    .to_string(),
                Some(true) => format!(
                    "pinned by its committed export at {path}; this search covered this design only, so search that \
                     design itself to see what it holds"
                ),
                Some(false) => format!(
                    "pinned by a committed export at {path}, which is missing, so nothing could read it; this search \
                     covered this design only"
                ),
            },
            (None, Some(address)) => format!(
                "pinned at the server {address}; search_design does not reach another server, so search that design \
                 where it is served"
            ),
            (None, None) => "pinned with nowhere to read it: the pin names neither an export nor an address, so no \
                             search could reach it"
                .to_string(),
        };
        out.push(NotSearched {
            design,
            name: pin.name,
            dependency: pin.id,
            read_at,
            state: None,
            why,
        });
    }
    out
}

/// The sentence beside [`not_searched`]: how many, and what an empty answer does not say (reflow2's
/// `not_searched_note`). `through_a_hub` when the search was of every design of a hub, and not of one.
pub fn not_searched_note(count: usize, through_a_hub: bool) -> String {
    let covered = if through_a_hub {
        "This search covered the designs in `designs_searched`, and they pin"
    } else {
        "This search covered THIS design only. It pins"
    };
    format!(
        "{covered} {count} other design(s) it did not look in, named in `not_searched` with where each could be read \
         and why it was not searched, so a hit missing here says nothing about them. Search each where it is held: its \
         own store, its export imported into a scratch store, or through a hub's address with `member`."
    )
}

// ---- the designs one pins, on a person's own machine ----------------------------------------------------------------

/// A design this one pins by its id, as a call on a person's own machine may be aimed at it (reflow2's `Pin`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pinned {
    /// The pinned design's id.
    pub design: String,
    pub name: String,
    /// The pin's id here.
    pub dependency: String,
    /// Where it could be read; neither when its pin names nowhere.
    pub read_at: ReadAt,
}

impl Pinned {
    /// The path of its export, once the file is known to hold this design; or reflow2's state for why it is not read,
    /// and why (reflow2's `read_document`).
    pub fn readable(&self, exports: &dyn Exports) -> Result<&str, NotFound> {
        let not = |state, why| Err(NotFound::NotRead { state, why });
        let Some(path) = self.read_at.export.as_deref() else {
            return match self.read_at.address.as_deref() {
                Some(address) => not(
                    "not_reached",
                    format!(
                        "pinned at the server {address}; this reads committed exports on this machine and reaches no \
                         server, so search that design where it is served, or pin it by its committed export"
                    ),
                ),
                None => not(
                    "nowhere",
                    "pinned with nowhere to read it: the pin names neither an export nor an address".to_string(),
                ),
            };
        };
        let exported = match exports.read(path) {
            Ok(exported) => exported,
            Err(unread) => {
                let pin = &self.dependency;
                let here = it_stands_here(exports, &unread, path, pin, Some(&self.design));
                let why = unread.words(path);
                let why = here.map_or(why.clone(), |here| format!("{why}. {here}"));
                return not(unread.state(), why);
            }
        };
        if exported.graph_id != self.design {
            return not(
                "unreadable",
                format!(
                    "the export at {path} holds design {}, not {} as the pin {} says, so it was not read as that \
                     design; re-declare the pin with the right graph_id or export",
                    exported.graph_id, self.design, self.dependency
                ),
            );
        }
        Ok(path)
    }

    /// It, as a search that was to look in it says it did not, with why.
    pub fn not_searched(&self, state: &'static str, why: String) -> NotSearched {
        NotSearched {
            design: self.design.clone(),
            name: self.name.clone(),
            dependency: self.dependency.clone(),
            read_at: self.read_at.clone(),
            state: Some(state),
            why,
        }
    }
}

/// The design a call came to on a person's own machine, and the designs it pins, each once, by the first pin that
/// names it, in the pins' order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pins {
    /// The id of the design the call came to.
    pub here: String,
    pub pinned: Vec<Pinned>,
}

impl Pins {
    /// Those of the design `here`, of the pins it keeps (reflow2's `pins_of`). A pin that names no design's id is a
    /// library, and none of these.
    pub fn of(here: String, pins: Vec<Pin>) -> Self {
        let mut pinned: Vec<Pinned> = Vec::new();
        for pin in pins {
            let Some(design) = trimmed(&pin.graph_id) else {
                continue;
            };
            if pinned.iter().any(|p| p.design == design) {
                continue;
            }
            pinned.push(Pinned {
                design,
                read_at: ReadAt::of(&pin),
                name: pin.name,
                dependency: pin.id,
            });
        }
        Self { here, pinned }
    }

    /// The pinned design of this id.
    pub fn named(&self, id: &str) -> Option<&Pinned> {
        self.pinned.iter().find(|p| p.design == id)
    }

    /// Their ids, as the marks of a call's arguments are looked for: those of a hub's members.
    pub fn as_members(&self) -> Members {
        let ids: Vec<String> = self.pinned.iter().map(|p| p.design.clone()).collect();
        Members {
            hub: self.here.clone(),
            readable: ids.clone(),
            named: ids,
            not_readable: Vec::new(),
        }
    }
}

/// The refusal of a write whose links name records of a pinned design that its export does not hold, before anything
/// is written (reflow2's `far_nodes_not_in_their_export`); `None` when there is nothing to refuse. `argument` gives the
/// write's own, by name: a link into another design is one of `links` or `related_to` that names an `other_design`. Only a
/// design pinned by an export that reads is looked in: a link into any other is drawn, and `upstream_status` says that
/// its other end is unknown. `pins` answers this design's, and is asked only of a write that links into another.
pub fn links_to_nothing<'a>(
    pins: impl FnOnce() -> Result<Vec<Pin>, GraphError>,
    exports: &dyn Exports,
    argument: impl Fn(&str) -> Option<&'a serde_json::Value>,
) -> Result<Option<String>, GraphError> {
    let text = |link: &serde_json::Value, name: &str| {
        link.get(name)
            .and_then(serde_json::Value::as_str)
            .map(|s| s.trim().to_string())
    };
    let across: Vec<(String, String)> = ["links", "related_to"]
        .iter()
        .filter_map(|name| argument(name)?.as_array())
        .flatten()
        .filter_map(|link| Some((text(link, "other_design")?, text(link, "other_id")?)))
        .filter(|(design, _)| !design.is_empty())
        .collect();
    if across.is_empty() {
        return Ok(None);
    }
    let declared = pins()?;
    let mut missing = Vec::new();
    for (design, id) in &across {
        let pin = declared
            .iter()
            .find(|p| p.graph_id.as_deref().map(str::trim) == Some(design.as_str()));
        let Some(path) = pin.and_then(|p| stated(&p.design_export)).map(str::trim) else {
            continue;
        };
        if let Ok(exported) = exports.read(path)
            && !exported.ids.contains(id)
        {
            missing.push(format!(
                "{id} is not in design {design}'s committed export at {path}, the record this design pins it by, so \
                 the link would name nothing there"
            ));
        }
    }
    Ok((!missing.is_empty()).then(|| {
        format!(
            "Nothing was written: {} link(s) name a node the other design's committed export does not hold.\n  - \
             {}\nCheck the id against that design (search it, or read its export). If the node was added after the \
             export was taken, have that design export again, re-declare the pin to take the new baseline, and link \
             again.",
            missing.len(),
            missing.join("\n  - ")
        )
    }))
}
