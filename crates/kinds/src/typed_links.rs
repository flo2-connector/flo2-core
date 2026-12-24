//! The typed-links unit's reads (detailed design 6, section 2, the row "typed links and their review"): which
//! design and record a reference stands for.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/crosslink.rs` (`reference_target`, `DESIGN_NODE_REFERENCE`).
//! A link to a record in another design is a reference record in this one, written unchecked (choice K5); a search
//! hit's linked records name the design and record each reference stands for (detailed design 5, choice T6).
//!
//! The unit's registered rules (interface 4, section 7), each in a module of its own: a signature is the caller's
//! own ([`signature`]), the acting agent is recorded beside the person ([`acting`]), a delete does not lose a plan
//! that is not on the record ([`schedule`]), and the guards on a link of a line of reasoning with the note a record
//! in one carries when read ([`reasoning`]). [`register`] registers them,
//! once, while a design is put together; those choice X2 names run on an import too.

use graph::{GraphError, Reader, Rule, RunsRules, Scope, Value};
use schema::names;

pub mod acting;
pub mod draw;
pub mod flow_step;
pub mod govern;
pub mod link_tools;
pub mod reasoning;
pub mod review;
pub mod schedule;
pub mod signature;
pub mod spine;

/// The `resource_type` of a reference to a record in another design.
pub const DESIGN_NODE_REFERENCE: &str = "design-node-reference";

/// Whether the link is a SATISFIES that does not say how much of its requirement it covers: `coverage` is not there. It
/// is not read as all of it (the owner's word of 2026-12-23; interface 10, section 8), so a write that leaves one so
/// says it in its reply.
pub fn says_nothing_of_coverage(link: &graph::Link) -> bool {
    link.link_type == names::link::SATISFIES && !link.properties.contains_key("coverage")
}

/// The other design and record the reference `id` stands for, when `id` is one: an id starting `xref:` that names
/// a Resource of type `design-node-reference` with both ends stated.
pub fn reference_target<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Option<(String, String)>, GraphError> {
    if !id.starts_with("xref:") {
        return Ok(None);
    }
    let Some(record) = reader.record(names::record::RESOURCE, id)? else {
        return Ok(None);
    };
    let text = |key: &str| {
        record
            .properties
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
    };
    if text("resource_type").as_deref() != Some(DESIGN_NODE_REFERENCE) {
        return Ok(None);
    }
    Ok(text("design_graph_id").zip(text("design_node_id")))
}

/// Register the unit's rules with `graph`, in a fixed order (interface 4, rule 6). The signature, acting-agent and
/// reasoning-link rules run on an import too (choice X2); the step's name and the read note do not concern one. The
/// rule that intent is settled only by a caller the server established runs on an import too, as reflow2 asks it at
/// every record write (since build 7 of 8, step 4).
pub fn register(design: &dyn RunsRules) -> Result<(), GraphError> {
    design.register_rule(
        Rule::before_link_put(
            signature::SIGNATURE_RULE,
            Scope::of(names::link::AUTHORED_BY),
            signature::check_write,
        )
        .on_import_too(),
    )?;
    design.register_rule(Rule::before_link_delete(
        signature::REMOVAL_RULE,
        Scope::of(names::link::AUTHORED_BY),
        signature::check_removal,
    ))?;
    signature::register_the_settle_rule(design)?;
    design.register_rule(Rule::before_link_delete(
        schedule::PLAN_RULE,
        Scope::of(names::link::SCHEDULED_FOR),
        schedule::check_unscheduling,
    ))?;
    for record_type in schedule::planned_types() {
        design.register_rule(Rule::before_record_delete(
            format!("{} ({record_type})", schedule::PLAN_RULE),
            Scope::of(record_type),
            schedule::check_record_deletion,
        ))?;
    }
    design.register_rule(
        Rule::after_write(
            acting::ACTING_RULE,
            Scope::of(names::link::AUTHORED_BY),
            acting::record_the_agent,
        )
        .on_import_too(),
    )?;
    for link_type in [names::link::PREMISE_OF, names::link::CONCLUDES] {
        design.register_rule(
            Rule::before_link_put(
                format!(
                    "a line of reasoning has no circle, and a step one conclusion ({link_type})"
                ),
                Scope::of(link_type),
                reasoning::check_step_link,
            )
            .on_import_too(),
        )?;
    }
    for link_type in [
        names::link::PREMISE_OF,
        names::link::CONCLUDES,
        names::link::CONTRADICTS,
    ] {
        design.register_rule(
            Rule::before_link_put(
                format!("a failed route supports nothing ({link_type})"),
                Scope::of(link_type),
                reasoning::check_failed_route_link,
            )
            .on_import_too(),
        )?;
    }
    design.register_rule(Rule::after_write(
        "a step's generated name follows its premises",
        Scope::of(names::link::PREMISE_OF),
        reasoning::refresh_step_name,
    ))?;
    design.register_rule(Rule::when_read(
        "a line of reasoning is stored and not evaluated",
        Scope::EveryType,
        reasoning::note,
    ))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reasoning::{NOTE, NOTE_FIELD};
    use super::*;
    use graph::Writer as _;
    use graph::stand_in::{StandInBatch, StandInDesign};
    use graph::{Established, Expect, GraphError, Properties, WriterFacts};
    use std::time::Duration;

    fn text(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect()
    }

    fn roles(names: &[&str]) -> Value {
        Value::List(names.iter().map(|r| Value::String((*r).into())).collect())
    }

    /// How a writer the trusted gateway named on the call is established.
    fn gateway_named() -> Established {
        Established::Gateway {
            name: "flo2.io".into(),
            owners: Vec::new(),
        }
    }

    fn facts(established: Established, writes_for: &str, agent: Option<&str>) -> WriterFacts {
        WriterFacts {
            writes_for: Some(writes_for.to_string()),
            established,
            acting_agent: agent.map(str::to_string),
        }
    }

    /// A design in memory with every kind's rules registered, three people, an agent, a requirement and a line of
    /// reasoning: `st:p` is a premise of the step `inf:s`, which concludes `st:c`. That the rules run on an import
    /// is tested through the import itself (`tools`' `exchange_handlers`): only `exchange` opens an import batch.
    fn design() -> StandInDesign {
        let d = crate::testing::empty();
        crate::register_rules(&d).unwrap();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        for (id, name) in [
            ("who:ann", "Ann"),
            ("who:bob", "Bob"),
            ("who:bot", "Bot"),
            ("who:bot2", "Bot two"),
        ] {
            b.put_record("Contributor", id, text(&[("name", name)]), Expect::New)
                .unwrap();
        }
        b.put_record(
            "Requirement",
            "req:a",
            text(&[("name", "A"), ("statement", "A holds.")]),
            Expect::New,
        )
        .unwrap();
        for (id, kind) in [
            ("st:p", "proposition"),
            ("st:q", "proposition"),
            ("st:c", "proposition"),
            ("st:d", "proposition"),
            ("st:f", "failed_route"),
        ] {
            b.put_record(
                "Requirement",
                id,
                text(&[("name", id), ("statement", id), ("statement_kind", kind)]),
                Expect::New,
            )
            .unwrap();
        }
        b.put_record(
            "Inference",
            "inf:s",
            text(&[
                ("name", "all of 2 premise(s) support st:c"),
                ("rule", "all"),
            ]),
            Expect::New,
        )
        .unwrap();
        for (link, from_type, from, to_type, to) in [
            (
                names::link::PREMISE_OF,
                "Requirement",
                "st:p",
                "Inference",
                "inf:s",
            ),
            (
                names::link::PREMISE_OF,
                "Requirement",
                "st:q",
                "Inference",
                "inf:s",
            ),
            (
                names::link::CONCLUDES,
                "Inference",
                "inf:s",
                "Requirement",
                "st:c",
            ),
        ] {
            b.put_link(link, from_type, from, to_type, to, Properties::new())
                .unwrap();
        }
        b.commit().unwrap();
        d
    }

    fn batch(d: &StandInDesign, facts: WriterFacts) -> StandInBatch {
        d.batch(Duration::from_secs(10), facts).unwrap()
    }

    fn sign(
        b: &mut StandInBatch,
        from: &str,
        who: &str,
        properties: Properties,
    ) -> Result<(), GraphError> {
        b.put_link(
            names::link::AUTHORED_BY,
            "Requirement",
            from,
            "Contributor",
            who,
            properties,
        )
        .map(|_| ())
    }

    fn author() -> Properties {
        Properties::from_iter([("roles".to_string(), roles(&["author"]))])
    }

    fn words(r: Result<impl std::fmt::Debug, GraphError>) -> String {
        match r {
            Err(e @ GraphError::RefusedByRule { .. }) => e.to_string(),
            other => panic!("not refused by a rule: {other:?}"),
        }
    }

    #[test]
    fn a_signature_is_the_callers_own_where_the_gateway_named_the_caller() {
        let d = design();
        // On a person's own machine the caller's word is taken, and nothing is checked.
        let mut b = batch(&d, facts(Established::CallerSaid, "who:ann", None));
        sign(&mut b, "req:a", "who:bob", author()).unwrap();
        b.commit().unwrap();

        let gateway = || facts(gateway_named(), "who:ann", None);
        let mut b = batch(&d, gateway());
        let refused = words(sign(
            &mut b,
            "req:a",
            "who:bob",
            text(&[("authored_at", "2026-12-01")]),
        ));
        assert_eq!(
            refused,
            "Validation error on AUTHORED_BY.contributor: REFUSED, and nothing was written: this call is who:ann's \
             (the trusted gateway `flo2.io` named them on this call in _meta[\"reflow2/writes_for\"]), and it would \
             record an AUTHORED_BY on 'req:a' naming who:bob (author) — a signature in someone else's name. On a \
             server that establishes who is calling, every AUTHORED_BY a call writes, author or approver, is the \
             caller's own. To sign this yourself, name who:ann. For who:bob's signature, who:bob makes the call \
             through their own sign-in; nobody signs for them here."
        );
        // A signature with no role reads as its author's (reflow2's legacy reading). Written again exactly as stored,
        // another's signature is no new signature; the caller's own is written.
        sign(&mut b, "req:a", "who:bob", author()).unwrap();
        sign(&mut b, "req:a", "who:ann", author()).unwrap();
        b.commit().unwrap();

        let mut b = batch(&d, gateway());
        assert_eq!(
            words(b.delete_link(names::link::AUTHORED_BY, "req:a", "who:bob")),
            "Validation error on AUTHORED_BY.to_id: REFUSED, and nothing was written: this call is who:ann's (the \
             trusted gateway `flo2.io` named them on this call in _meta[\"reflow2/writes_for\"]), and it would REMOVE \
             who:bob's AUTHORED_BY on 'req:a' (author). On a server that establishes who is calling, a signature is \
             the signer's own to write and to withdraw: who:bob withdraws it through their own sign-in. Your own \
             AUTHORED_BY (who:ann) is yours to remove."
        );
        assert!(
            b.delete_link(names::link::AUTHORED_BY, "req:a", "who:ann")
                .unwrap()
        );
        b.commit().unwrap();
        // With nobody named, nothing is checked either.
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        assert!(
            b.delete_link(names::link::AUTHORED_BY, "req:a", "who:bob")
                .unwrap()
        );
        b.commit().unwrap();
    }

    /// reflow2's `Signer::Nobody`: hosted, with nothing establishing the caller, a proposal is written and nothing
    /// is signed or settled, in reflow2's words; with the gateway naming the caller, a handler's question before its
    /// first write is answered by the same rule (build 7 of 8, step 4).
    #[test]
    fn with_nothing_establishing_the_caller_a_proposal_is_written_and_nothing_is_signed_or_settled()
    {
        let d = design();
        let why =
            "this server is served for others and declares no way of establishing who is calling.";
        let approval = || {
            Properties::from_iter([
                ("roles".to_string(), roles(&["approver"])),
                (
                    "approved_at".to_string(),
                    Value::String("2026-12-21".into()),
                ),
            ])
        };
        // An approval recorded on a person's own machine, to be guarded below.
        let mut b = batch(&d, facts(Established::CallerSaid, "who:ann", None));
        sign(&mut b, "req:a", "who:bob", approval()).unwrap();
        b.commit().unwrap();

        let unestablished = || facts(Established::NotEstablished(why.into()), "who:ann", None);
        let mut b = batch(&d, unestablished());
        // A proposal, and an author's signature, are written: they settle nothing.
        let mut proposed = text(&[
            ("name", "B"),
            ("statement", "B holds."),
            ("status", "proposed"),
        ]);
        b.put_record("Requirement", "req:b", proposed.clone(), Expect::New)
            .unwrap();
        sign(&mut b, "req:b", "who:bob", author()).unwrap();
        // An approval is neither given nor withdrawn, nor re-dated.
        assert_eq!(
            words(sign(&mut b, "req:b", "who:ann", approval())),
            format!(
                "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would change \
                 the approval who:ann carries on 'req:b', and {why}"
            )
        );
        assert_eq!(
            words(b.delete_link(names::link::AUTHORED_BY, "req:a", "who:bob")),
            format!(
                "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would remove \
                 who:bob's approval of 'req:a', and {why}"
            )
        );
        // Nothing moves into settled intent; writing a record again as it stands is no new settle.
        proposed.insert("status".into(), Value::String("accepted".into()));
        assert_eq!(
            words(b.put_record("Requirement", "req:b", proposed, Expect::Existing)),
            format!(
                "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would settle \
                 intent (Requirement req:b status=accepted), and {why}"
            )
        );
        let decided = text(&[("name", "D"), ("decision", "D."), ("status", "accepted")]);
        assert!(
            words(b.put_record("Decision", "dec:d", decided, Expect::New))
                .contains("this call would settle intent (Decision dec:d status=accepted)")
        );
        // A handler asks before its first write, and is answered by the same rule.
        assert_eq!(
            signature::may_sign(&b, "who:ann", "approver").unwrap_err(),
            format!(
                "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would record \
                 who:ann as the approver, and {why}"
            )
        );
        assert_eq!(signature::may_sign(&b, "who:ann", "author"), Ok(()));
        b.commit().unwrap();
        assert!(d.view().record("Requirement", "req:b").unwrap().is_some());

        // Behind the gateway, the caller may sign as themselves and for nobody else.
        let b = batch(&d, facts(gateway_named(), "who:ann", None));
        assert_eq!(signature::may_sign(&b, "who:ann", "approver"), Ok(()));
        assert_eq!(
            signature::may_sign(&b, "who:bob", "approver").unwrap_err(),
            "Validation error on AUTHORED_BY.contributor: REFUSED, and nothing was written: this call is who:ann's \
             (the trusted gateway `flo2.io` named them on this call in _meta[\"reflow2/writes_for\"]), and it would \
             record an AUTHORED_BY naming who:bob (approver) — a signature in someone else's name. On a server that \
             establishes who is calling, every AUTHORED_BY a call writes, author or approver, is the caller's own. \
             To sign this yourself, name who:ann. For who:bob's signature, who:bob makes the call through their own \
             sign-in; nobody signs for them here."
        );
        // On a person's own machine, nothing is asked.
        drop(b);
        let b = batch(&d, facts(Established::CallerSaid, "who:ann", None));
        assert_eq!(signature::may_sign(&b, "who:bob", "approver"), Ok(()));
    }

    #[test]
    fn the_acting_agent_is_recorded_beside_each_role_it_added_and_as_acting_for_the_person() {
        let d = design();
        let mut b = batch(&d, facts(gateway_named(), "who:ann", Some("who:bot")));
        let mut first = author();
        first.insert("authored_at".into(), Value::String("2026-12-01".into()));
        sign(&mut b, "req:a", "who:ann", first).unwrap();
        b.commit().unwrap();
        let v = d.view();
        let link = v
            .link(names::link::AUTHORED_BY, "req:a", "who:ann")
            .unwrap()
            .unwrap();
        assert_eq!(
            link.properties.get("authored_via"),
            Some(&roles(&["who:bot"]))
        );
        let acts = v
            .link(names::link::ACTS_FOR, "who:bot", "who:ann")
            .unwrap()
            .unwrap();
        assert_eq!(
            acts.properties.get("route"),
            Some(&Value::String("request".into()))
        );

        // Another agent adds a role: it is stamped beside that role alone.
        let mut b = batch(&d, facts(gateway_named(), "who:ann", Some("who:bot2")));
        let mut both = link.properties.clone();
        both.insert("roles".into(), roles(&["author", "reviewer"]));
        sign(&mut b, "req:a", "who:ann", both).unwrap();
        b.commit().unwrap();
        let v = d.view();
        let link = v
            .link(names::link::AUTHORED_BY, "req:a", "who:ann")
            .unwrap()
            .unwrap();
        assert_eq!(
            link.properties.get("authored_via"),
            Some(&roles(&["who:bot"]))
        );
        assert_eq!(
            link.properties.get("reviewed_via"),
            Some(&roles(&["who:bot2"]))
        );
        assert!(
            v.link(names::link::ACTS_FOR, "who:bot2", "who:ann")
                .unwrap()
                .is_some()
        );

        // Written again unchanged, no role was added or re-dated, and nothing is stamped.
        let mut b = batch(&d, facts(gateway_named(), "who:bob", Some("who:bot")));
        sign(&mut b, "req:a", "who:bob", author()).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d, facts(gateway_named(), "who:bob", Some("who:bot2")));
        let stored = d
            .view()
            .link(names::link::AUTHORED_BY, "req:a", "who:bob")
            .unwrap()
            .unwrap()
            .properties;
        sign(&mut b, "req:a", "who:bob", stored).unwrap();
        b.commit().unwrap();
        let v = d.view();
        let link = v
            .link(names::link::AUTHORED_BY, "req:a", "who:bob")
            .unwrap()
            .unwrap();
        assert_eq!(
            link.properties.get("authored_via"),
            Some(&roles(&["who:bot"]))
        );
        assert!(
            v.link(names::link::ACTS_FOR, "who:bot2", "who:bob")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_line_of_reasoning_takes_no_circle_and_a_step_one_conclusion() {
        let d = design();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        let mut link = |t: &str, from_type: &str, from: &str, to_type: &str, to: &str| {
            b.put_link(t, from_type, from, to_type, to, Properties::new())
                .map(|_| ())
        };
        assert_eq!(
            words(link(
                names::link::CONCLUDES,
                "Inference",
                "inf:s",
                "Requirement",
                "st:d"
            )),
            "Validation error on edge CONCLUDES.endpoints: 'inf:s' already concludes 'st:c'. One Inference \
             concludes exactly one node; to support 'st:d' too, record a second step"
        );
        let circle = words(link(
            names::link::PREMISE_OF,
            "Requirement",
            "st:c",
            "Inference",
            "inf:s",
        ));
        assert!(
            circle.starts_with(
                "Validation error on edge PREMISE_OF.endpoints: this would be circular reasoning: 'inf:s' already \
                 supports 'st:c' (inf:s → st:c)"
            ),
            "{circle}"
        );
        // A link already stored is written again.
        link(
            names::link::PREMISE_OF,
            "Requirement",
            "st:p",
            "Inference",
            "inf:s",
        )
        .unwrap();
        b.discard();
    }

    #[test]
    fn a_failed_route_supports_nothing_and_refutes_nothing() {
        let d = design();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        let premise = words(b.put_link(
            names::link::PREMISE_OF,
            "Requirement",
            "st:f",
            "Inference",
            "inf:s",
            Properties::new(),
        ));
        assert!(
            premise.starts_with(
                "Validation error on edge PREMISE_OF.endpoints: 'st:f' is a failed route (statement_kind \
                 `failed_route`)"
            ),
            "{premise}"
        );
        assert!(
            premise.contains("never a premise or an assumption of a step"),
            "{premise}"
        );
        let objection = words(b.put_link(
            names::link::CONTRADICTS,
            "Requirement",
            "st:f",
            "Requirement",
            "st:c",
            Properties::new(),
        ));
        assert!(
            objection.contains("so it is never an objection"),
            "{objection}"
        );
        // As corroboration it is allowed.
        b.put_link(
            names::link::CONTRADICTS,
            "Requirement",
            "st:f",
            "Requirement",
            "st:c",
            text(&[("alignment", "supporting")]),
        )
        .unwrap();
        b.discard();
    }

    #[test]
    fn a_steps_generated_name_follows_its_premises_when_one_is_taken_away() {
        let d = design();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        assert!(
            b.delete_link(names::link::PREMISE_OF, "st:q", "inf:s")
                .unwrap()
        );
        b.commit().unwrap();
        let name = |d: &StandInDesign| {
            d.view()
                .record(names::record::INFERENCE, "inf:s")
                .unwrap()
                .unwrap()
                .properties["name"]
                .clone()
        };
        assert_eq!(
            name(&d),
            Value::String("all of 1 premise(s) support st:c".into())
        );
        // A name somebody wrote is theirs, and is kept.
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        b.put_record(
            names::record::INFERENCE,
            "inf:s",
            text(&[("name", "Modus ponens on the pump"), ("rule", "all")]),
            Expect::Existing,
        )
        .unwrap();
        b.put_link(
            names::link::PREMISE_OF,
            "Requirement",
            "st:q",
            "Inference",
            "inf:s",
            Properties::new(),
        )
        .unwrap();
        b.commit().unwrap();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        assert!(
            b.delete_link(names::link::PREMISE_OF, "st:q", "inf:s")
                .unwrap()
        );
        b.commit().unwrap();
        assert_eq!(name(&d), Value::String("Modus ponens on the pump".into()));
    }

    #[test]
    fn a_record_in_a_line_of_reasoning_reads_with_the_note_that_it_is_not_evaluated() {
        let d = design();
        let v = d.view();
        let note = vec![(NOTE_FIELD.to_string(), Value::String(NOTE.into()))];
        for (record_type, id) in [
            ("Requirement", "st:c"),
            ("Requirement", "st:p"),
            (names::record::INFERENCE, "inf:s"),
        ] {
            let reading = v.reading(record_type, id).unwrap().unwrap();
            assert_eq!(reading.fields, note, "{id}");
            assert!(reading.failed_rules.is_empty());
        }
        let plain = v.reading("Requirement", "req:a").unwrap().unwrap();
        assert!(plain.fields.is_empty(), "{:?}", plain.fields);
        assert!(v.reading("Requirement", "req:none").unwrap().is_none());
    }
}
