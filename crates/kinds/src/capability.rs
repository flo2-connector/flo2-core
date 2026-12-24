//! The capability unit (detailed design 6, section 2): the work of `add_capability` and `set_capability_status`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_capability`, `declared_targets`,
//! `set_capability_status`), `service.rs` (`CapabilityReq`, `CapabilityStatusReq`) and reflow2-core `graph.rs`
//! (`add_capability`, `set_capability_status`). reflow2's order of steps is kept, with the changes of detailed design
//! 6, section 3: every argument, the ends of the thread included, is checked before anything is written, and a new
//! capability is scored by the near-match check before it is written (choice K2), so a refusal needs no undo. The
//! near-match refusal comes before the thread's, as in reflow2.

use graph::{Link, Properties, Record, Value, Writer};
use schema::names;
use search::ReadsAlike;
use serde::Deserialize;

use crate::common::drawn::Drawn;
use crate::common::fields::{
    not_found, refuse_nulled_required, required_text, required_to_create, revise_or_create,
    unset_nulled,
};
use crate::common::keep_prior::{Revision, preserve_prior, revision_of};
use crate::common::near_match::{
    self, JudgedDistinct, SearchFirst, Supersession, as_indexed, check_replaces, keep_the_choice,
    refuse_unless_deliberate,
};
use crate::common::prose::{ProseCurrency, prior_status, prose_currency};
use crate::typed_links::says_nothing_of_coverage;
use crate::{Refused, checked};

/// `add_capability`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `CapabilityReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddCapability {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub distinct_from: Option<Vec<String>>,
    pub replaces: Option<Vec<String>>,
    pub tier: Option<String>,
    pub satisfies: Option<String>,
    pub allocated_to: Option<String>,
    /// How much of the requirement `satisfies` names the capability covers. flo2-core's own argument (interface 10,
    /// section 11): it goes on the link, as a `satisfies` item of `draw_edges` puts it there.
    pub coverage: Option<String>,
}

/// What `add_capability` wrote: the record as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The links the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// Each record the call replaced.
    pub replaced: Vec<Supersession>,
    /// The `distinct_from` judgement the record keeps, when one was given.
    pub judged_distinct: Option<JudgedDistinct>,
    /// The kind's hint, in reflow2's words.
    pub loop_hint: &'static str,
    /// What the near-match check found, when it judged; a reply carries it only when it speaks.
    pub search_first: Option<SearchFirst>,
    /// What a revise moved, and where each earlier value is kept.
    pub revision: Option<Revision>,
    /// The fields a null unset.
    pub unset: Vec<String>,
    /// Any rebuild of the text index the check's ask made, to be reported beside the answer.
    pub rebuilt: Vec<search::Rebuilt>,
    /// The link to the requirement `satisfies` names, when it does not say how much of it is covered.
    pub coverage_not_said: Option<Link>,
}

/// The hint when the thread to a requirement is drawn in the call, by `satisfies` or by a replaced capability's
/// SATISFIES moving over (reflow2's, whole; `tools` words it without its end-of-batch hint when the call path's
/// table says the caller was offered that hint and has not acted on it, `tools::hints::worded`).
pub const THREAD_DRAWN_HINT: &str = "loop: the thread to its requirement is drawn in this call — run detect_gaps when the capture batch lands (detect-and-ask)";

/// The hint otherwise. reflow2 says "wire satisfies", which also names a tool flo2-core does not keep; here it names
/// the link, SATISFIES (interface 10, rule 7; the owner's word of 2026-12-09). Both hints name `detect_gaps`, so
/// neither is given until it is served.
pub const WIRE_SATISFIES_HINT: &str = "loop: wire SATISFIES to the requirement this serves, then run detect_gaps when the capture batch lands (detect-and-ask)";

/// Make or revise a capability through `batch` (reflow2's `add_capability`). `nulled` names the arguments the call
/// sent as null.
pub fn add(
    batch: &mut dyn Writer,
    search: &dyn ReadsAlike,
    args: AddCapability,
    nulled: &[String],
) -> Result<Added, Refused> {
    let tool = "add_capability";
    let id = args.id.clone();
    let prior = batch.record(names::record::CAPABILITY, &id)?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("name", args.name.as_deref()),
            ("description", args.description.as_deref()),
        ],
    );
    refuse_nulled_required(names::record::CAPABILITY, &["name", "description"], nulled)
        .map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(
            names::record::CAPABILITY,
            &id,
            &missing,
        )));
    }
    let replaces = args.replaces.clone().unwrap_or_default();
    let distinct_from = args.distinct_from.clone().unwrap_or_default();
    checked(check_replaces(
        &*batch,
        names::record::CAPABILITY,
        &id,
        &replaces,
        &distinct_from,
    ))?;

    // What reflow2's constructor had written when it searched: the name, description and status, then `tier`.
    let name = required.get("name").to_string();
    let description = required.get("description").to_string();
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(name.clone()));
    set.insert("description".into(), Value::String(description.clone()));
    if let Some(status) = args.status {
        set.insert("status".into(), Value::String(status));
    }
    if let Some(tier) = args.tier {
        set.insert("tier".into(), Value::String(tier));
    }
    // Each field is checked before the near-match check, as reflow2's write met them first.
    let schema = schema::the_schema();
    for field in ["name", "description", "status", "tier"] {
        if let Some(v) = set.get(field)
            && let Some(refusal) = schema.check_value(names::record::CAPABILITY, field, v)
        {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }

    // The near-match check, for a new capability only (reflow2 checked only a record that did not exist). The
    // thread's ends are declared targets, which never refuse.
    let mut search_first = None;
    let mut rebuilt = Vec::new();
    let declared: Vec<&str> = [args.satisfies.as_deref(), args.allocated_to.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    if prior.is_none() {
        let new = as_indexed(batch, names::record::CAPABILITY, &id, &set)?;
        let found =
            near_match::search_first(batch, search, &new, &format!("{name} {description}"))?;
        refuse_unless_deliberate(
            found.found.as_ref(),
            &distinct_from,
            &replaces,
            &id,
            names::record::CAPABILITY,
            false,
            &declared,
        )
        .map_err(Refused::Refusal)?;
        search_first = found.found;
        rebuilt = found.rebuilt;
    }

    // The thread: SATISFIES to a requirement, ALLOCATED_TO a component, each end checked before anything is
    // written, in reflow2's words.
    let mut thread: Vec<(&str, &str, &str)> = Vec::new();
    if args.coverage.is_some() && args.satisfies.is_none() {
        return Err(Refused::Refusal(
            "`coverage` says how much of the requirement `satisfies` names is covered, and this call names none, so \
             nothing was written. Send `satisfies` with it."
                .into(),
        ));
    }
    if let Some(r) = args.satisfies.as_deref() {
        thread.push((names::link::SATISFIES, names::record::REQUIREMENT, r));
    }
    if let Some(c) = args.allocated_to.as_deref() {
        thread.push((names::link::ALLOCATED_TO, names::record::COMPONENT, c));
    }
    for (_, ty, end) in &thread {
        if batch.record(ty, end)?.is_none() {
            return Err(Refused::Refusal(format!(
                "no {ty} '{end}' in this design, so the thread cannot be drawn and nothing was written. Create it \
                 first, or drop the parameter and draw the edge later."
            )));
        }
    }

    revise_or_create(batch, names::record::CAPABILITY, &id, set)?;
    let mut drawn = Drawn::default();
    let mut coverage_not_said = None;
    for (link_type, ty, end) in &thread {
        let there = drawn.classify(&*batch, &id, link_type, end)?;
        let covers = args
            .coverage
            .as_ref()
            .filter(|_| *link_type == names::link::SATISFIES);
        // A link already there keeps what it holds, with what the call says of its coverage laid over it.
        if !there || covers.is_some() {
            let mut properties = batch
                .link(link_type, &id, end)?
                .map(|l| l.properties)
                .unwrap_or_default();
            if let Some(covers) = covers {
                properties.insert("coverage".into(), Value::String(covers.clone()));
            }
            batch.put_link(
                link_type,
                names::record::CAPABILITY,
                &id,
                ty,
                end,
                properties,
            )?;
        }
        if *link_type == names::link::SATISFIES {
            coverage_not_said = batch
                .link(link_type, &id, end)?
                .filter(says_nothing_of_coverage);
        }
    }
    let kept = keep_the_choice(
        batch,
        names::record::CAPABILITY,
        &id,
        tool,
        &replaces,
        args.distinct_from.as_deref(),
        &mut drawn,
    )?;
    let unset = unset_nulled(batch, names::record::CAPABILITY, &id, nulled)?;
    let record = batch
        .record(names::record::CAPABILITY, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the Capability '{id}' was written and is not there"
            ))
        })?;
    let revision = match &prior {
        Some(prior) => {
            preserve_prior(batch, prior, &record.properties)?;
            Some(revision_of(&*batch, prior, &record.properties)?)
        }
        None => None,
    };
    let moved_satisfies = kept
        .replaced
        .iter()
        .any(|s| s.moved.iter().any(|m| m.contains(names::link::SATISFIES)));
    let loop_hint = if args.satisfies.is_some() || moved_satisfies {
        THREAD_DRAWN_HINT
    } else {
        WIRE_SATISFIES_HINT
    };
    Ok(Added {
        record,
        drawn,
        replaced: kept.replaced,
        judged_distinct: kept.judged,
        loop_hint,
        search_first,
        revision,
        unset,
        rebuilt,
        coverage_not_said,
    })
}

/// `set_capability_status`'s arguments (reflow2's `CapabilityStatusReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetCapabilityStatus {
    #[serde(alias = "id", alias = "node_id")]
    pub capability_id: String,
    pub status: String,
}

/// A capability's status moved: the record as stored, and the prose written under the earlier status.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusMoved {
    pub record: Record,
    /// reflow2's `prose_currency`.
    pub prose_currency: Option<ProseCurrency>,
}

/// Move a capability's status (reflow2's `set_capability_status`): any of the schema's statuses may follow any
/// other, and `realized` or `verified` needs no check here (`loop_status` reports a claim no passing check
/// supports). Every other property is kept; no link, no signature, no snapshot.
pub fn set_status(
    batch: &mut dyn Writer,
    args: SetCapabilityStatus,
) -> Result<StatusMoved, Refused> {
    let id = args.capability_id;
    let prior = prior_status(&*batch, names::record::CAPABILITY, &id)?;
    if batch.record(names::record::CAPABILITY, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(names::record::CAPABILITY, &id)));
    }
    let set = Properties::from_iter([("status".to_string(), Value::String(args.status))]);
    batch.change_record(names::record::CAPABILITY, &id, set, &[])?;
    let record = batch
        .record(names::record::CAPABILITY, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the Capability '{id}' was written and is not there"
            ))
        })?;
    let prose_currency = prose_currency(&record.properties, prior.as_deref());
    Ok(StatusMoved {
        record,
        prose_currency,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInDesign;

    const NAME: &str = "Readings survive a lost message";
    const DESCRIPTION: &str = "The outdoor unit sends running totals rather than deltas, so a reading lost on the way is made good by the next.";

    fn args(id: &str) -> AddCapability {
        AddCapability {
            id: id.into(),
            name: Some(NAME.into()),
            description: Some(DESCRIPTION.into()),
            ..Default::default()
        }
    }

    fn a_requirement(d: &StandInDesign) {
        put(
            d,
            "Requirement",
            "req:a",
            &[
                ("name", "No reading is lost"),
                ("statement", "Every reading taken reaches the store."),
            ],
        );
    }

    #[test]
    fn a_new_capability_lands_planned_with_its_thread_drawn() {
        let (d, s) = design();
        a_requirement(&d);
        let mut b = batch(&d);
        let mut a = args("cap:a");
        a.satisfies = Some("req:a".into());
        let added = add(&mut b, &s, a, &[]).unwrap();
        b.commit().unwrap();
        assert_eq!(
            added.record.properties["status"],
            Value::String("planned".into())
        );
        assert_eq!(added.drawn.drawn.len(), 1);
        assert_eq!(added.loop_hint, THREAD_DRAWN_HINT);
        assert!(
            d.view()
                .link("SATISFIES", "cap:a", "req:a")
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn without_a_thread_the_hint_asks_for_one() {
        let (d, s) = design();
        let mut b = batch(&d);
        let added = add(&mut b, &s, args("cap:a"), &[]).unwrap();
        assert!(added.drawn.is_empty());
        assert_eq!(added.loop_hint, WIRE_SATISFIES_HINT);
    }

    #[test]
    fn a_thread_drawn_again_is_kept_and_listed_as_already_present() {
        let (d, s) = design();
        a_requirement(&d);
        let mut b = batch(&d);
        b.put_record(
            names::record::CAPABILITY,
            "cap:a",
            Properties::from_iter([
                ("name".to_string(), Value::String(NAME.into())),
                ("description".to_string(), Value::String(DESCRIPTION.into())),
            ]),
            graph::Expect::New,
        )
        .unwrap();
        let weight = Properties::from_iter([("weight".to_string(), Value::Float(0.5))]);
        b.put_link(
            "SATISFIES",
            names::record::CAPABILITY,
            "cap:a",
            "Requirement",
            "req:a",
            weight.clone(),
        )
        .unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let mut a = args("cap:a");
        a.satisfies = Some("req:a".into());
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert!(added.drawn.drawn.is_empty());
        assert_eq!(added.drawn.already_present.len(), 1);
        assert_eq!(
            b.link("SATISFIES", "cap:a", "req:a")
                .unwrap()
                .unwrap()
                .properties,
            weight
        );
    }

    #[test]
    fn a_thread_end_that_is_not_there_is_refused_and_nothing_is_written() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("cap:a");
        a.allocated_to = Some("comp:none".into());
        assert_eq!(
            refusal(add(&mut b, &s, a, &[])),
            "no Component 'comp:none' in this design, so the thread cannot be drawn and nothing was written. Create \
             it first, or drop the parameter and draw the edge later."
        );
        assert!(
            b.record(names::record::CAPABILITY, "cap:a")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_status_not_in_the_schema_is_refused_before_the_near_match_check() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, args("cap:a"), &[]).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let mut a = args("cap:b");
        a.status = Some("done".into());
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.starts_with("Validation error on Capability.status:"),
            "{words}"
        );
    }

    #[test]
    fn a_near_match_is_refused_before_the_thread_unless_judged_distinct() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, args("cap:a"), &[]).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let mut a = args("cap:b");
        a.satisfies = Some("req:none".into());
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.starts_with(
                "The design already says something close to this, so `cap:b` was NOT created."
            ),
            "{words}"
        );
        assert!(
            b.record(names::record::CAPABILITY, "cap:b")
                .unwrap()
                .is_none()
        );
        let mut a = args("cap:b");
        a.distinct_from = Some(vec!["cap:a".into()]);
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert!(added.judged_distinct.is_some());
    }

    #[test]
    fn a_status_move_quotes_the_prose_written_under_the_earlier_status() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, args("cap:a"), &[]).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let moving = |status: &str| SetCapabilityStatus {
            capability_id: "cap:a".into(),
            status: status.into(),
        };
        let moved = set_status(&mut b, moving("realized")).unwrap();
        assert_eq!(
            moved.record.properties["status"],
            Value::String("realized".into())
        );
        let note = moved.prose_currency.unwrap();
        assert_eq!(note.field, "description");
        assert_eq!(note.written_under_status, "planned");
        assert_eq!(note.status_now, "realized");
        assert_eq!(
            set_status(&mut b, moving("realized"))
                .unwrap()
                .prose_currency,
            None
        );
        let words = refusal(set_status(&mut b, moving("done")));
        assert!(
            words.starts_with("Validation error on Capability.status:"),
            "{words}"
        );
        let words = refusal(set_status(
            &mut b,
            SetCapabilityStatus {
                capability_id: "cap:none".into(),
                status: "realized".into(),
            },
        ));
        assert!(
            words.starts_with("Node not found: Capability cap:none."),
            "{words}"
        );
    }
}
