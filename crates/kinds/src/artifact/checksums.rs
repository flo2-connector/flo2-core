//! A registered file's checksum: its first baseline, a later one accepted with what it meant, and how the checksum
//! came to be on the record (detailed design 6, the artifact and checksums unit): the work of
//! `set_artifact_checksums`, and of `add_change_event` with checksums.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/artifact.rs` (`canonical_checksum`, `checksums_agree`,
//! `set_checksum_basis`, `current_acceptance`, `set_artifact_checksum`, `accept_changed_edge`, `stamp_acceptance`),
//! `bulk.rs` (`set_artifact_checksums_with`) and `crates/reflow2-mcp` (`set_artifact_checksums`,
//! `checksum_or_measure`, `parse_disposition`, `bulk_result`). Three differences, each decided:
//!
//! - The checksum comes from the caller only (choice K6): nothing is measured, and an item with none is refused in
//!   reflow2's own words for a server that does not hold the project's files.
//! - Every item is tried and every failure named (choice K8): reflow2's handler stopped at the first item whose
//!   disposition or checksum it refused, though its refusal says every failure is listed.
//! - The accepting change's `CHANGED` link keeps its properties (owner's word of 2026-12-08): reflow2 drew it again
//!   with a fresh set, losing what an earlier acceptance put there, and wrote `modified` over `added`.

use graph::{GraphError, Link, Properties, Record, Value, Writer, fnv1a};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::change_event::{BASELINE_ESTABLISHED, CHANGE_TYPES};
use crate::common::bulk::Failure;
use crate::common::fields::revise_or_create;
use crate::epoch::parse_enum;

/// A bare hex digest is a sha256 one, and is kept with its algorithm named; anything else is kept as given
/// (reflow2's `canonical_checksum`).
pub fn canonical_checksum(checksum: &str) -> String {
    let bare_hex = !checksum.is_empty()
        && checksum.len() <= 64
        && checksum.chars().all(|c| c.is_ascii_hexdigit());
    if bare_hex {
        format!("sha256:{checksum}")
    } else {
        checksum.to_string()
    }
}

/// Two checksums agree when they are equal, or both are sha256 and one digest begins the other (reflow2's
/// `checksums_agree`): a short form names the same file.
pub fn checksums_agree(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (Some(a), Some(b)) = (a.strip_prefix("sha256:"), b.strip_prefix("sha256:")) else {
        return false;
    };
    !a.is_empty() && !b.is_empty() && (a.starts_with(b) || b.starts_with(a))
}

fn text<'a>(props: &'a Properties, key: &str) -> Option<&'a str> {
    props.get(key).and_then(Value::as_str)
}

/// The stored checksum of a file, when it has a non-empty one.
pub(crate) fn stored_checksum(record: &Record) -> Option<&str> {
    text(&record.properties, "checksum").filter(|c| !c.is_empty())
}

/// The change whose acceptance is in force for a file: of its incoming `CHANGED` links that carry the checksum
/// accepted, the one with the highest `accepted_seq`, the smaller change id on a tie (reflow2's
/// `current_acceptance`).
pub(crate) fn current_acceptance(
    batch: &dyn Writer,
    artifact_id: &str,
) -> Result<Option<Link>, GraphError> {
    let seq = |l: &Link| {
        l.properties
            .get("accepted_seq")
            .and_then(Value::as_i64)
            .unwrap_or(0)
    };
    let mut best: Option<Link> = None;
    for link in batch.links_in(artifact_id, Some(names::link::CHANGED))? {
        let link = link?;
        if text(&link.properties, "checksum_after").is_none() {
            continue;
        }
        let better = match &best {
            None => true,
            Some(b) => seq(&link) > seq(b) || (seq(&link) == seq(b) && link.from < b.from),
        };
        if better {
            best = Some(link);
        }
    }
    Ok(best)
}

/// Record how a file's checksum came to be on it, `measured` or `asserted`, on the file and on the acceptance in
/// force when that acceptance holds the same checksum (reflow2's `set_checksum_basis`).
pub(crate) fn set_checksum_basis(
    batch: &mut dyn Writer,
    artifact_id: &str,
    basis: &str,
) -> Result<(), Refused> {
    if batch
        .record(names::record::ARTIFACT, artifact_id)?
        .is_none()
    {
        return Err(Refused::Refusal(crate::common::fields::not_found(
            names::record::ARTIFACT,
            artifact_id,
        )));
    }
    if !matches!(basis, "measured" | "asserted") {
        return Err(Refused::Refusal(format!(
            "Validation error on Artifact.checksum_basis: checksum_basis must be `measured` or `asserted`, got \
             {basis:?}"
        )));
    }
    let mut set = Properties::new();
    set.insert("checksum_basis".into(), Value::String(basis.into()));
    batch.change_record(names::record::ARTIFACT, artifact_id, set, &[])?;
    let current = batch
        .record(names::record::ARTIFACT, artifact_id)?
        .and_then(|r| stored_checksum(&r).map(str::to_string));
    if let Some(current) = current
        && let Some(link) = current_acceptance(batch, artifact_id)?
        && text(&link.properties, "checksum_after") == Some(current.as_str())
    {
        let mut props = link.properties;
        props.insert("checksum_basis".into(), Value::String(basis.into()));
        batch.put_link(
            names::link::CHANGED,
            names::record::CHANGE_EVENT,
            &link.from,
            names::record::ARTIFACT,
            artifact_id,
            props,
        )?;
    }
    Ok(())
}

/// What a new checksum means (reflow2's `DriftDisposition`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Disposition {
    /// The change carries no design meaning; `change_type` says what the movement was.
    DesignHolds { change_type: String },
    /// The design moved with it, in the change event named.
    DesignUpdated { change_event_id: String },
    /// The file had no checksum and is getting its first one: nothing moved.
    BaselineEstablished,
}

/// Read a disposition with the fields that belong to it (reflow2's `parse_disposition`), in its words.
pub(crate) fn parse_disposition(
    disposition: &str,
    change_type: Option<&str>,
    design_change_event_id: Option<&str>,
    has_baseline: bool,
) -> Result<Disposition, String> {
    match disposition {
        "design_holds" => {
            if design_change_event_id.is_some() {
                return Err("design_change_event_id belongs to disposition=design_updated; with design_holds it \
                            would be silently ignored, so it is refused"
                    .into());
            }
            let Some(change_type) = change_type else {
                if has_baseline {
                    return Err(
                        "design_holds needs `change_type`: why did the code move? A repair says `defect_fix` (the \
                         design was right and the code was wrong) or `test_failure_fix` (a check caught it) — those \
                         two enter the population fix_without_recorded_cause asks about, so use them only for a \
                         repair. A reconcile pass says what the movement was: `refactor`, `documentation`, \
                         `performance_optimization`, or `resync` (the record caught up with the code). It used to \
                         default to `test_failure_fix`, which filed every reconcile pass as a fix owing a cause."
                            .into(),
                    );
                }
                return Ok(Disposition::DesignHolds {
                    change_type: BASELINE_ESTABLISHED.into(),
                });
            };
            parse_enum(change_type, "change type", CHANGE_TYPES)?;
            Ok(Disposition::DesignHolds {
                change_type: change_type.into(),
            })
        }
        "design_updated" => match design_change_event_id {
            Some(id) => Ok(Disposition::DesignUpdated {
                change_event_id: id.into(),
            }),
            None => Err("disposition=design_updated requires design_change_event_id — the ChangeEvent recorded \
                         when the design was updated. Without it the claim 'the design was updated' would stand \
                         with nothing behind it"
                .into()),
        },
        "baseline_established" => {
            if design_change_event_id.is_some() {
                return Err("design_change_event_id belongs to disposition=design_updated; baseline_established \
                            records that NOTHING moved, so there is no design-side change for it to point at"
                    .into());
            }
            if change_type.is_some() {
                return Err("change_type belongs to disposition=design_holds. baseline_established is not a change \
                            — the artifact was registered without a checksum and is getting its first one — so it \
                            records `baseline_established` and naming any other type would put a change that never \
                            happened on the record"
                    .into());
            }
            Ok(Disposition::BaselineEstablished)
        }
        other => Err(format!(
            "unknown disposition '{other}': pass `design_holds` (the change carries no design meaning), \
             `design_updated` (the design moved with it), or `baseline_established` (this artifact had no checksum \
             and is getting its first one — nothing moved)"
        )),
    }
}

/// The checksum an item names, or reflow2's refusal for a file it could not measure: with no checksum given, a
/// file is measured nowhere here (choice K6), as on a reflow2 server that does not hold the project's files.
pub(crate) fn given_checksum(
    batch: &dyn Writer,
    artifact_id: &str,
    given: Option<&str>,
) -> Result<String, Refused> {
    if let Some(c) = given {
        return Ok(c.to_string());
    }
    let located = batch
        .record(names::record::ARTIFACT, artifact_id)?
        .is_some_and(|r| text(&r.properties, "location").is_some());
    if located {
        Err(Refused::Refusal(format!(
            "`{artifact_id}` was not measured: {NOT_MEASURED} — pass `checksum` to assert one"
        )))
    } else {
        Err(Refused::Refusal(format!(
            "`{artifact_id}` has no location, so there is nothing to measure — pass `checksum` to assert one"
        )))
    }
}

/// Why no file is measured here, in reflow2's words for a server that does not hold the project's files
/// (`NotMeasured::NoTree`).
pub const NOT_MEASURED: &str = "this server does not hold the project tree (an in-memory or registry-served design, \
     or a shared server on another machine), so nothing can be measured here — pass the checksum to assert it, or \
     reconcile with `observed`";

/// The id reflow2 gives the change event an acceptance makes for itself: `{prefix}-` and a hash of the file and
/// its checksum, so the same acceptance made twice is one event. The hash is reflow2's `nodes::fnv1a`, held once in
/// `schema` and handed on by `graph`.
fn event_id(prefix: &str, artifact_id: &str, checksum: &str) -> String {
    format!(
        "chg:{prefix}-{:016x}",
        fnv1a(&format!("{artifact_id}|{checksum}"))
    )
}

/// Accept `checksum` as a file's baseline with what it meant (reflow2's `set_artifact_checksum`). Answers the file
/// as written and the change event that carries the acceptance.
pub(crate) fn accept_checksum(
    batch: &mut dyn Writer,
    artifact_id: &str,
    checksum: &str,
    disposition: Disposition,
    note: Option<&str>,
    at: Option<&str>,
) -> Result<(Record, String), String> {
    let graph = |e: GraphError| e.to_string();
    let Some(existing) = batch
        .record(names::record::ARTIFACT, artifact_id)
        .map_err(graph)?
    else {
        return Err(format!(
            "Node not found: {} {artifact_id}",
            names::record::ARTIFACT
        ));
    };
    let mut checksum = canonical_checksum(checksum);
    let recorded = stored_checksum(&existing).map(canonical_checksum);
    let had_baseline = recorded.is_some();
    let would_move = recorded
        .as_deref()
        .is_some_and(|r| !checksums_agree(r, &checksum));
    if let Some(r) = recorded.as_deref()
        && !would_move
        && r.len() > checksum.len()
    {
        checksum = r.to_string();
    }
    let first_baseline_note = (!had_baseline
        && matches!(
            disposition,
            Disposition::DesignHolds { .. } | Disposition::DesignUpdated { .. }
        ))
    .then(|| {
        format!(
            "Recorded as a FIRST BASELINE (baseline_established): '{artifact_id}' had no checksum, so the \
             disposition passed could claim nothing about a movement nobody observed. Nothing moved and the design \
             took no position.{}",
            note.map(|n| format!(" Caller's note: {n}")).unwrap_or_default()
        )
    });
    let disposition = if first_baseline_note.is_some() {
        Disposition::BaselineEstablished
    } else {
        disposition
    };
    let note = first_baseline_note.as_deref().or(note);
    if disposition == Disposition::BaselineEstablished && had_baseline && would_move {
        return Err(format!(
            "Validation error on Artifact.checksum: '{artifact_id}' already has a baseline and this would move it, \
             so it is not a first one. `baseline_established` says NOTHING MOVED; using it here would accept a real \
             change without answering what the change meant, which is the silent accept `dec:two-sided-accept` \
             exists to prevent. Pass `design_holds` (the change carries no design meaning) or `design_updated` (the \
             design moved with it)"
        ));
    }

    let event = match disposition {
        Disposition::DesignHolds { change_type } => {
            let id = event_id("accept", artifact_id, &checksum);
            let name =
                note.unwrap_or("Accepted a new baseline: the change carries no design meaning");
            new_event(batch, &id, name, &change_type, "system", at).map_err(graph)?;
            id
        }
        Disposition::DesignUpdated { change_event_id } => {
            if batch
                .record(names::record::CHANGE_EVENT, &change_event_id)
                .map_err(graph)?
                .is_none()
            {
                return Err(format!(
                    "Node not found: {} {change_event_id}",
                    names::record::CHANGE_EVENT
                ));
            }
            change_event_id
        }
        Disposition::BaselineEstablished => {
            let id = event_id("baseline", artifact_id, &checksum);
            let name = note.unwrap_or(
                "First baseline recorded: the artifact was registered without a checksum and nothing was compared",
            );
            new_event(batch, &id, name, BASELINE_ESTABLISHED, "record", at).map_err(graph)?;
            id
        }
    };

    resolve_drift(batch, artifact_id).map_err(graph)?;
    stamp_acceptance(batch, &event, artifact_id, &checksum).map_err(graph)?;
    let mut set = Properties::new();
    set.insert("checksum".into(), Value::String(checksum));
    batch
        .change_record(names::record::ARTIFACT, artifact_id, set, &[])
        .map_err(graph)?;
    answered(batch, artifact_id).map_err(graph)?;
    let artifact = batch
        .record(names::record::ARTIFACT, artifact_id)
        .map_err(graph)?
        .ok_or_else(|| format!("Node not found: {} {artifact_id}", names::record::ARTIFACT))?;
    Ok((artifact, event))
}

/// Mark a file as having answered: a checksum was accepted for it, or it was given its first one (interface 13,
/// section 2, "Marked as having answered"). `graph` writes the time whether or not anything of the file changed,
/// so a checksum accepted again as it stands still moves it: the acceptance was made again. reflow2 0.105.0 keeps
/// no such time; no property and no reply is touched.
pub(crate) fn answered(batch: &mut dyn Writer, artifact_id: &str) -> Result<(), GraphError> {
    batch.mark_answered(names::record::ARTIFACT, artifact_id)
}

/// Write the change event an acceptance makes for itself, when it is not there yet (reflow2 writes nothing for one
/// already there).
fn new_event(
    batch: &mut dyn Writer,
    id: &str,
    name: &str,
    change_type: &str,
    subject: &str,
    at: Option<&str>,
) -> Result<(), GraphError> {
    if batch.record(names::record::CHANGE_EVENT, id)?.is_some() {
        return Ok(());
    }
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(name.into()));
    set.insert("change_type".into(), Value::String(change_type.into()));
    set.insert("subject".into(), Value::String(subject.into()));
    if let Some(at) = at {
        set.insert("detected_at".into(), Value::String(at.into()));
    }
    revise_or_create(batch, names::record::CHANGE_EVENT, id, set)?;
    Ok(())
}

/// Every unresolved drift recorded against the file is resolved by its acceptance.
fn resolve_drift(batch: &mut dyn Writer, artifact_id: &str) -> Result<(), GraphError> {
    let from: Vec<String> = batch
        .links_in(artifact_id, Some(names::link::DEPENDS_ON))?
        .map(|l| l.map(|l| l.from))
        .collect::<Result<_, _>>()?;
    for id in from {
        let Some(drift) = batch.record(names::record::DRIFT_EVENT, &id)? else {
            continue;
        };
        if drift.properties.get("resolved").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let mut set = Properties::new();
        set.insert("resolved".into(), Value::Bool(true));
        batch.change_record(names::record::DRIFT_EVENT, &id, set, &[])?;
    }
    Ok(())
}

/// Stamp the accepting change's `CHANGED` link with the checksum it accepted and its place in the order of
/// acceptances (reflow2's `accept_changed_edge` and `stamp_acceptance`). The link keeps every other property, and
/// an `added` action stays `added` (owner's word of 2026-12-08); a basis recorded for another checksum is dropped.
fn stamp_acceptance(
    batch: &mut dyn Writer,
    event_id: &str,
    artifact_id: &str,
    checksum: &str,
) -> Result<(), GraphError> {
    let mut max_seq = 0;
    let mut existing: Option<Properties> = None;
    for link in batch.links_in(artifact_id, Some(names::link::CHANGED))? {
        let link = link?;
        if text(&link.properties, "checksum_after").is_some() {
            max_seq = max_seq.max(
                link.properties
                    .get("accepted_seq")
                    .and_then(Value::as_i64)
                    .unwrap_or(0),
            );
        }
        if link.from == event_id {
            existing = Some(link.properties);
        }
    }
    let already_current = current_acceptance(batch, artifact_id)?.is_some_and(|c| {
        c.from == event_id && text(&c.properties, "checksum_after") == Some(checksum)
    });
    let seq = if already_current {
        max_seq
    } else {
        max_seq + 1
    };
    let mut props = existing.unwrap_or_default();
    if text(&props, "checksum_after") != Some(checksum) {
        props.remove("checksum_basis");
    }
    if text(&props, "action") != Some("added") {
        props.insert("action".into(), Value::String("modified".into()));
    }
    props.insert("accepted_baseline".into(), Value::Bool(true));
    props.insert("checksum_after".into(), Value::String(checksum.into()));
    props.insert("accepted_seq".into(), Value::Int(seq));
    batch.put_link(
        names::link::CHANGED,
        names::record::CHANGE_EVENT,
        event_id,
        names::record::ARTIFACT,
        artifact_id,
        props,
    )?;
    Ok(())
}

/// `set_artifact_checksums`' arguments (reflow2's `SetChecksumsReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetChecksums {
    #[serde(default)]
    pub check_only: bool,
    pub accepts: Vec<Accept>,
}

/// One file's new checksum and what it meant (reflow2's `ChecksumAcceptReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accept {
    pub artifact_id: String,
    #[serde(default)]
    pub checksum: Option<String>,
    pub disposition: String,
    #[serde(default)]
    pub change_type: Option<String>,
    #[serde(default)]
    pub design_change_event_id: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub at: Option<String>,
}

/// An item accepted: the file as written and the change event carrying the acceptance.
#[derive(Debug, Clone, PartialEq)]
pub struct Accepted {
    pub artifact: Record,
    pub change_event_id: String,
}

/// What `set_artifact_checksums` did.
#[derive(Debug, Clone, PartialEq)]
pub enum Checksums {
    /// Every item was accepted and written.
    Applied {
        items: Vec<Accepted>,
        /// The files whose checksums were taken, each as asserted, in the order given.
        measured: Vec<String>,
    },
    /// `check_only`: every item was tried and nothing was written.
    Checked {
        accepted: usize,
        failures: Vec<Failure>,
        measured: Vec<String>,
    },
    /// An item failed, so nothing was written.
    Rejected { failures: Vec<Failure> },
}

/// Accept each item's checksum, all or nothing (reflow2's `set_artifact_checksums`). Every item is tried and every
/// failure named (choice K8): first each item's disposition and checksum are read, against the design as the call
/// found it, as reflow2's handler read them; then each item that passed is accepted in order. Any failure, or
/// `check_only`, takes the batch back to where it was.
pub fn set_artifact_checksums(
    batch: &mut dyn Writer,
    args: SetChecksums,
) -> Result<Checksums, Refused> {
    let start = batch.mark();
    let mut failures = Vec::new();
    let mut ready = Vec::new();
    for (index, a) in args.accepts.iter().enumerate() {
        let has_baseline = batch
            .record(names::record::ARTIFACT, &a.artifact_id)?
            .is_some_and(|r| stored_checksum(&r).is_some_and(|c| !c.trim().is_empty()));
        let read = parse_disposition(
            &a.disposition,
            a.change_type.as_deref(),
            a.design_change_event_id.as_deref(),
            has_baseline,
        )
        .map_err(Refused::Refusal)
        .and_then(|d| {
            Ok((
                d,
                given_checksum(batch, &a.artifact_id, a.checksum.as_deref())?,
            ))
        });
        match read {
            Ok((disposition, checksum)) => ready.push((index, a, disposition, checksum)),
            Err(Refused::Refusal(error)) => failures.push(Failure {
                index,
                id: a.artifact_id.clone(),
                error,
            }),
            Err(failure) => return Err(failure),
        }
    }
    let measured: Vec<String> = ready
        .iter()
        .map(|(_, a, _, _)| a.artifact_id.clone())
        .collect();
    let mut items = Vec::new();
    for (index, a, disposition, checksum) in ready {
        let mark = batch.mark();
        match accept_checksum(
            batch,
            &a.artifact_id,
            &checksum,
            disposition,
            a.note.as_deref(),
            a.at.as_deref(),
        ) {
            Ok((artifact, change_event_id)) => items.push(Accepted {
                artifact,
                change_event_id,
            }),
            Err(error) => {
                batch.go_back(&mark);
                failures.push(Failure {
                    index,
                    id: a.artifact_id.clone(),
                    error,
                });
            }
        }
    }
    failures.sort_by_key(|f| f.index);
    if args.check_only {
        batch.go_back(&start);
        return Ok(Checksums::Checked {
            accepted: items.len(),
            failures,
            measured,
        });
    }
    if !failures.is_empty() {
        batch.go_back(&start);
        return Ok(Checksums::Rejected { failures });
    }
    for id in &measured {
        set_checksum_basis(batch, id, "asserted")?;
    }
    Ok(Checksums::Applied { items, measured })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put};
    use graph::Reader as _;

    fn accept(id: &str, checksum: Option<&str>, disposition: &str) -> Accept {
        Accept {
            artifact_id: id.into(),
            checksum: checksum.map(Into::into),
            disposition: disposition.into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_bare_digest_is_sha256_and_a_short_form_agrees_with_its_long_one() {
        assert_eq!(canonical_checksum("ab12"), "sha256:ab12");
        assert_eq!(canonical_checksum("md5:ab12"), "md5:ab12");
        assert!(checksums_agree("sha256:ab12cd", "sha256:ab12"));
        assert!(!checksums_agree("sha256:ab12cd", "sha256:ab13"));
        assert!(!checksums_agree("sha256:", "sha256:ab"));
    }

    #[test]
    fn a_first_checksum_is_a_baseline_with_its_own_event_and_basis() {
        let (d, _s) = design();
        put(&d, names::record::ARTIFACT, "art:a", &[("name", "A")]);
        let mut b = batch(&d);
        let out = set_artifact_checksums(
            &mut b,
            SetChecksums {
                check_only: false,
                accepts: vec![accept("art:a", Some("aa11"), "design_holds")],
            },
        )
        .unwrap();
        let Checksums::Applied { items, .. } = out else {
            panic!("{out:?}")
        };
        assert!(items[0].change_event_id.starts_with("chg:baseline-"));
        let a = b.record(names::record::ARTIFACT, "art:a").unwrap().unwrap();
        assert_eq!(
            a.properties["checksum"],
            Value::String("sha256:aa11".into())
        );
        assert_eq!(
            a.properties["checksum_basis"],
            Value::String("asserted".into())
        );
        let link = b
            .link("CHANGED", &items[0].change_event_id, "art:a")
            .unwrap()
            .unwrap();
        assert_eq!(link.properties["accepted_seq"], Value::Int(1));
        assert_eq!(
            link.properties["checksum_basis"],
            Value::String("asserted".into())
        );
    }

    /// An accepted checksum marks the file as having answered, and the same checksum accepted again, which changes
    /// nothing of the file, moves the time; a check of the call, and a call that is rejected, mark nothing.
    #[test]
    fn an_accepted_checksum_marks_the_file_answered_and_the_same_one_again_moves_the_time() {
        use crate::testing::answered;
        let art = names::record::ARTIFACT;
        let (d, _s) = design();
        put(&d, art, "art:a", &[("name", "A")]);
        let accepts = |checksum: &str, check_only: bool| SetChecksums {
            check_only,
            accepts: vec![accept("art:a", Some(checksum), "design_holds")],
        };
        let mut b = batch(&d);
        assert_eq!(answered(&b, art, "art:a"), None);
        set_artifact_checksums(&mut b, accepts("aa11", true)).unwrap();
        assert_eq!(answered(&b, art, "art:a"), None, "a check writes nothing");
        let out = set_artifact_checksums(&mut b, accepts("aa11", false)).unwrap();
        assert!(matches!(out, Checksums::Applied { .. }), "{out:?}");
        let first = answered(&b, art, "art:a").expect("the baseline answered");
        b.commit().unwrap();

        // The same checksum accepted again, as the baseline it is: its event is there, the file is as it was, the
        // commit's list of changes is empty, and the file answered again.
        let before = d.view().record(art, "art:a").unwrap().unwrap();
        let again = SetChecksums {
            check_only: false,
            accepts: vec![accept("art:a", Some("aa11"), "baseline_established")],
        };
        let mut b = batch(&d);
        let out = set_artifact_checksums(&mut b, again).unwrap();
        assert!(matches!(out, Checksums::Applied { .. }), "{out:?}");
        let second = answered(&b, art, "art:a").unwrap();
        assert!(second > first, "{second} after {first}");
        let receipt = b.commit().unwrap();
        assert!(receipt.committed, "the time is stored");
        assert!(receipt.changes.entries.is_empty(), "{:?}", receipt.changes);
        assert_eq!(d.view().record(art, "art:a").unwrap().unwrap(), before);

        // A moved checksum answers too; one that is rejected with another item of the call does not.
        let moved = |checksum: &str| Accept {
            change_type: Some("refactor".into()),
            ..accept("art:a", Some(checksum), "design_holds")
        };
        let mut b = batch(&d);
        let out = set_artifact_checksums(
            &mut b,
            SetChecksums {
                check_only: false,
                accepts: vec![moved("bb22")],
            },
        )
        .unwrap();
        assert!(matches!(out, Checksums::Applied { .. }), "{out:?}");
        let third = answered(&b, art, "art:a").unwrap();
        assert!(third > second);
        b.commit().unwrap();
        let mut b = batch(&d);
        let out = set_artifact_checksums(
            &mut b,
            SetChecksums {
                check_only: false,
                accepts: vec![
                    moved("cc33"),
                    accept("art:none", Some("cc"), "design_holds"),
                ],
            },
        )
        .unwrap();
        assert!(matches!(out, Checksums::Rejected { .. }), "{out:?}");
        assert_eq!(answered(&b, art, "art:a"), Some(third));
    }

    #[test]
    fn every_item_is_tried_and_every_failure_named_and_nothing_is_written() {
        let (d, _s) = design();
        put(
            &d,
            names::record::ARTIFACT,
            "art:a",
            &[("name", "A"), ("checksum", "sha256:aa")],
        );
        put(
            &d,
            names::record::ARTIFACT,
            "art:b",
            &[("name", "B"), ("location", "b.rs")],
        );
        let mut b = batch(&d);
        let out = set_artifact_checksums(
            &mut b,
            SetChecksums {
                check_only: false,
                accepts: vec![
                    accept("art:a", Some("bb"), "design_holds"),
                    accept("art:b", None, "baseline_established"),
                    accept("art:none", Some("cc"), "baseline_established"),
                    accept("art:a", Some("dd"), "baseline_established"),
                ],
            },
        )
        .unwrap();
        let Checksums::Rejected { failures } = out else {
            panic!("{out:?}")
        };
        let named: Vec<(usize, &str)> = failures
            .iter()
            .map(|f| (f.index, f.error.as_str()))
            .collect();
        assert_eq!(named.len(), 4, "{named:?}");
        assert!(named[0].1.starts_with("design_holds needs `change_type`"));
        assert!(
            named[1]
                .1
                .starts_with("`art:b` was not measured: this server does not hold")
        );
        assert_eq!(named[2].1, "Node not found: Artifact art:none");
        assert!(
            named[3].1.starts_with(
                "Validation error on Artifact.checksum: 'art:a' already has a baseline"
            )
        );
        let a = b.record(names::record::ARTIFACT, "art:a").unwrap().unwrap();
        assert_eq!(a.properties["checksum"], Value::String("sha256:aa".into()));
        let words = crate::common::bulk::rejected_words(&failures);
        assert!(words.contains("[1] art:b: `art:b` was not measured"));
    }

    #[test]
    fn an_acceptance_keeps_what_its_link_held_and_leaves_added_as_it_is() {
        let (d, _s) = design();
        put(
            &d,
            names::record::ARTIFACT,
            "art:a",
            &[("name", "A"), ("checksum", "sha256:aa")],
        );
        put(
            &d,
            names::record::CHANGE_EVENT,
            "chg:x",
            &[("name", "X"), ("change_type", "new_feature")],
        );
        let mut b = batch(&d);
        let mut props = Properties::new();
        props.insert("action".into(), Value::String("added".into()));
        props.insert("field".into(), Value::String("body".into()));
        b.put_link(
            "CHANGED",
            names::record::CHANGE_EVENT,
            "chg:x",
            names::record::ARTIFACT,
            "art:a",
            props,
        )
        .unwrap();
        let (_, event) = accept_checksum(
            &mut b,
            "art:a",
            "bb",
            Disposition::DesignUpdated {
                change_event_id: "chg:x".into(),
            },
            None,
            None,
        )
        .unwrap();
        assert_eq!(event, "chg:x");
        let link = b.link("CHANGED", "chg:x", "art:a").unwrap().unwrap();
        assert_eq!(link.properties["action"], Value::String("added".into()));
        assert_eq!(link.properties["field"], Value::String("body".into()));
        assert_eq!(
            link.properties["checksum_after"],
            Value::String("sha256:bb".into())
        );
    }
}
