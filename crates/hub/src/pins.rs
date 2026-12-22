//! The pins a design keeps of the designs it depends on (detailed design 9, section 3): `external_dependency`
//! declares one and `upstream_status` says whether the design it names has moved since; and the pinned designs a
//! search did not look in, named beside its answer (interface 8, rule 9).
//!
//! **A pinned design is read through the finder and no other way** (interface 8, rule 1): by its id, as a read view
//! of what the server holds, and its content fingerprint is worked out from that by `exchange` (choice H4). No file
//! a pin names is opened and no address is fetched. A design the finder does not give is said to be not looked at,
//! with why, in reflow2's own finding for something nobody could look at (`not_observed`); it is never read as
//! unchanged. On a person's own machine the finder gives none.
//!
//! **One design is held at a time**, and let go before the next is asked for (choice H3).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/depends.rs` (`reconcile_upstream`, `upstream_targets` and
//! their types), `crates/reflow2-mcp/src/tools/built.rs` (the two handlers) and `crates/reflow2-mcp/src/upstream.rs`
//! (`MAX_UPSTREAMS_READ`, `not_read_note`, `pins_not_searched`, `not_searched_note`), in reflow2's words but where
//! interface 10, section 8, names a difference.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use graph::{Batch, ById, GraphError, Reader, Record, View};
use kinds::Refused;
use kinds::common::design_reference::{Reference, references};
use kinds::common::keep_prior::Revision;
use kinds::common::pin::{Pin, WatchedAt, declare, interfaces_not_here, may_declare, pins, stated};
use kinds::requirement::handoff::{Received, Sent, received, sent};
use serde::{Deserialize, Serialize};

use crate::finder::{CALL_TIME, Finder};

/// How long a declaration waits for the design it pins to open. It asks while its batch is open, so every other
/// writer of this design waits with it; half of what another write waits for its turn, so none is turned away for it.
const DECLARE_WAIT: Duration = Duration::from_secs(5);

/// How many pinned designs one pass reads (reflow2's `MAX_UPSTREAMS_READ`): each is read whole.
const MOST_READ: usize = 16;

/// The finding of a pinned design nobody could look at, and the state a baseline not taken is in.
const NOT_OBSERVED: &str = "not_observed";

/// Why a pin that names no design's id is read nowhere.
const NAMES_NO_ID: &str =
    "This pin names no design's id (`graph_id`), and a pinned design is read only by its id.";

/// `external_dependency`'s arguments (reflow2's `ExternalDependencyReq`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalDependency {
    pub id: String,
    pub name: String,
    pub source: String,
    pub version: String,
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
    /// reads the file, and says nothing when it cannot.
    pub export_baseline: Option<Baseline>,
}

/// Why a pinned design was not looked at.
enum NotLooked {
    /// The finder did not give it, or what it gave could not be read: why, in words.
    Because(String),
    /// The call was stopped, so the whole answer ends here.
    Stopped(GraphError),
}

/// What was seen in a pinned design.
struct Seen {
    content_hash: String,
    records: usize,
    /// Of the records asked after, the ones it does not hold.
    gone: BTreeSet<String>,
}

/// Look at the design a pin names, through the finder, and let it go: its fingerprint, and which of the records
/// `asked` after it does not hold.
fn look(
    others: &dyn Finder<View>,
    pin: &Pin,
    by: Instant,
    asked: &[&str],
) -> Result<Seen, NotLooked> {
    let Some(id) = stated(&pin.graph_id) else {
        return Err(NotLooked::Because(NAMES_NO_ID.into()));
    };
    let held = others
        .find(id, Some(by))
        .map_err(|why| NotLooked::Because(why.words().to_string()))?;
    let view = held.design();
    let could_not =
        |e: String| NotLooked::Because(format!("design {id} could not be read right now: {e}"));
    let content = exchange::fingerprint(view, id).map_err(|e| match e {
        exchange::ExchangeError::Graph(e @ GraphError::Stopped) => NotLooked::Stopped(e),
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
        content_hash: content.content_hash,
        records: content.records,
        gone,
    })
}

/// The fingerprint a declaration records, and what its reply says of it.
fn take_baseline(
    others: &dyn Finder<View>,
    pin: &Pin,
    place: &str,
) -> Result<(Option<String>, Baseline), Refused> {
    match look(others, pin, Instant::now() + DECLARE_WAIT, &[]) {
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
        Err(NotLooked::Because(why)) => Ok((
            None,
            Baseline {
                taken: false,
                fingerprint: None,
                graph_id: None,
                nodes: None,
                state: Some(NOT_OBSERVED),
                note: Some(format!(
                    "No baseline was taken: nobody looked at the design watched at {place}. {why} The watch is \
                     recorded. upstream_status will report `{NOT_OBSERVED}` until the design is reached, then \
                     `never_seen` until you re-declare to take the baseline."
                )),
            },
        )),
    }
}

/// Declare a design or a library this one depends on (reflow2's `external_dependency`). A declaration of an id
/// already here revises it: what it leaves out is kept, its watch included, and the baseline is taken again, because
/// declaring is the acknowledgement that someone has looked. `""` stops a watch, and naming one place drops the
/// other. A design that is not reached is declared all the same, and the reply says no baseline was taken.
pub fn external_dependency(
    batch: &mut Batch,
    others: &dyn Finder<View>,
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
    let before = pins(&*batch)?.into_iter().find(|p| p.id == args.id);
    let kept = before.clone().unwrap_or_default();
    let names_a_place =
        stated(&args.design_export).is_some() || stated(&args.design_address).is_some();
    let place = |given: Option<String>, was: Option<String>| {
        if names_a_place { given } else { given.or(was) }
    };
    let mut pin = Pin {
        id: args.id,
        name: args.name,
        source: args.source,
        version: args.version,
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
        let (hash, baseline) = take_baseline(others, &pin, &place)?;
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
    /// Of a pin's watch: `moved`, `unchanged`, `never_seen`, `not_observed` or `not_watched`. Of how the design
    /// stands to this one: `relation_not_stated` or `no_interface_to_follow`. Of a link:
    /// `link_into_undeclared_design`, `link_far_end_stale`, `link_far_end_unreachable`, `link_far_end_moved` or
    /// `link_unbaselined`. Of what was sent here: `received_waiting`.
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

/// The pinned designs a pass left for want of room (reflow2's `UpstreamNotRead`).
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

/// What a pass over the watched pins saw, by the pin's id: a pin the pass had no room for is not in it.
type Looked = BTreeMap<String, Result<Seen, String>>;

/// Has a design this one depends on moved since it was declared (reflow2's `upstream_status`)? Each watched pin's
/// design, at most [`MOST_READ`], is looked at through the finder under the call's one clock, counted from when it
/// `arrived`; the finding of one not reached says so and why. Nothing is written: the baselines stay as they are.
pub fn upstream_status(
    view: &View,
    others: &dyn Finder<View>,
    arrived: Instant,
) -> Result<UpstreamReport, GraphError> {
    let declared = pins(view)?;
    let references = references(view)?;
    let watched: Vec<&Pin> = declared.iter().filter(|p| p.watch().is_some()).collect();
    let (read, skipped) = watched.split_at(watched.len().min(MOST_READ));
    let mut looked = Looked::new();
    for pin in read {
        let asked: Vec<&str> = references
            .iter()
            .filter(|r| pin.graph_id.as_deref() == Some(r.design.as_str()))
            .map(|r| r.node_id.as_str())
            .collect();
        let seen = match look(others, pin, arrived + CALL_TIME, &asked) {
            Ok(seen) => Ok(seen),
            Err(NotLooked::Because(why)) => Err(why),
            Err(NotLooked::Stopped(e)) => return Err(e),
        };
        looked.insert(pin.id.clone(), seen);
    }

    let mut findings: Vec<UpstreamFinding> = declared
        .iter()
        .filter_map(|pin| of_the_watch(pin, looked.get(&pin.id)))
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
        if let Some(finding) = of_the_relation(view, pin, graph_id)? {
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

    let received = received(view)?;
    let sent = sent(view)?;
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
                "{} declared upstream design(s) were NOT opened by this pass, which reads at most {MOST_READ} because \
                 every one costs a full document read. Named here rather than dropped: a pass that quietly checks \
                 fewer than it knows about is the silent truncation this project refuses. They come back as \
                 `not_observed`, never as agreement.",
                skipped.len()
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
fn of_the_watch(pin: &Pin, looked: Option<&Result<Seen, String>>) -> Option<UpstreamFinding> {
    let name = &pin.name;
    let Some(watch) = pin.watch() else {
        let design = stated(&pin.graph_id)?;
        return Some(on_the_pin(
            pin,
            "not_watched",
            format!(
                "'{name}' names the reflow2 design '{design}' but gives nowhere to watch it, so nothing here can tell \
                 you when it moves. Declare `design_address`: the server that holds that design."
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
        Some(Err(why)) => return Some(finding(NOT_OBSERVED, format!("{nobody_looked} {why}"))),
        Some(Ok(seen)) => seen,
    };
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
    let (moved, unknown) = (count("moved"), count(NOT_OBSERVED));
    if declared.is_empty() {
        "Nothing is declared, so nothing can be watched. This is \"nobody has said\", never \"depends on nothing\"."
            .to_string()
    } else if watched == 0 {
        format!(
            "{} dependency(ies) name another reflow2 design and NONE names anywhere to watch it (an address or an \
             export), so this report is silent for want of a target rather than because nothing moved.",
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

/// Whether a change here could be followed into the pinned design: `None` when the pin says how it stands to this
/// one and names what a change crosses.
fn of_the_relation(
    view: &View,
    pin: &Pin,
    graph_id: &str,
) -> Result<Option<UpstreamFinding>, GraphError> {
    let name = &pin.name;
    if pin.relation.is_empty() {
        return Ok(Some(on_the_pin(
            pin,
            "relation_not_stated",
            format!(
                "'{name}' (design {graph_id}) does not say how it stands to this design, so a change in one cannot be \
                 followed into the other. Ask the person whether it is PART OF this design or a PEER this design USES \
                 (or both), and for a peer which interfaces it crosses; record it with external_dependency `relation` \
                 and `interfaces`."
            ),
        )));
    }
    if !pin.is("uses") {
        return Ok(None);
    }
    let missing = interfaces_not_here(view, pin)?;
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
        return Ok(None);
    };
    Ok(Some(on_the_pin(pin, "no_interface_to_follow", detail)))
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
        Err(_) => {
            return finding(
                "link_far_end_unreachable",
                format!(
                    "unreachable: design {design}'s record at {place} could not be read on this pass \
                     ({NOT_OBSERVED}), so whether {far} ('{name}') is still there is unknown, never read as holding."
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

/// Every design this one pins that a search of this design did not look in, in the pins' order (reflow2's
/// `pins_not_searched`): a pin that names a design by its id, since a library left unsearched is no design. Nothing
/// is read. `is_there` says whether the export file a pin names is there: the caller looks, since `hub` touches no
/// file, and answers `None` where no file is looked at, which is a server that holds many designs.
pub fn not_searched<R: Reader + ?Sized>(
    reader: &R,
    is_there: impl Fn(&str) -> Option<bool>,
) -> Result<Vec<NotSearched>, GraphError> {
    let trimmed = |text: &Option<String>| stated(text).map(|s| s.trim().to_string());
    let mut out = Vec::new();
    for pin in pins(reader)? {
        let Some(design) = trimmed(&pin.graph_id) else {
            continue;
        };
        let export = trimmed(&pin.design_export);
        let address = trimmed(&pin.design_address).filter(|_| export.is_none());
        let why = match (&export, &address) {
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
            read_at: ReadAt { export, address },
            why,
        });
    }
    Ok(out)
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
