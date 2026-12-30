//! What stands in for `kinds` ([`Kinds`]): what each function was asked is kept, and it answers what the test wrote out for it
//! ([`answers`](crate::stand_ins::answers)). A read nobody wrote an answer for finds nothing. A few do a little of their own
//! on the stand-in design, where a test reads what they left: a record written, the type an id is found under, and an
//! acknowledgement that leaves something behind.

use graph::dates::ClaimAge;
use graph::{ById, CommitView, Expect, GraphError, Link, Properties, Reader, Record, Writer};
use kinds::common::resolve::Unresolved;
use kinds::{
    Refused, artifact, capability, change_event, claims, common, component, constraint, decision,
    epoch, finding, interface, project_start, question, requirement, typed_links, verification,
};
use search::ReadsAlike;
use tools::below::Kinds;
use views::{Results, ViewsError};

use crate::stand_ins::{StandsIn, refusable, stored, the_answer, told};

/// The answer a test wrote out for this ask, which it must have.
fn says<T: Clone + 'static>(ask: &'static str) -> T {
    the_answer(ask).unwrap_or_else(|| panic!("the test says what {ask} answers"))
}

impl Kinds for StandsIn {
    /// How many records were kept.
    type Keeping = usize;

    fn keep_before_an_import(
        keeping: &mut usize,
        _batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<common::keep_prior::Kept, GraphError> {
        *keeping += 1;
        stored(
            "keep_before_an_import",
            &format!("{keeping} {} {now:?}", prior.id),
        )?;
        Ok(says("keep_before_an_import"))
    }

    fn built_reading(
        _views: &dyn Results,
        _view: &dyn CommitView,
        component_id: &str,
    ) -> Result<artifact::BuiltReading, ViewsError> {
        stored("built_reading", component_id)?;
        Ok(says("built_reading"))
    }

    fn set_artifact_checksums(
        _batch: &mut dyn Writer,
        args: artifact::checksums::SetChecksums,
    ) -> Result<artifact::checksums::Checksums, Refused> {
        refusable("set_artifact_checksums", &format!("{args:?}"))?;
        Ok(says("set_artifact_checksums"))
    }

    fn mark_confirmed(
        _batch: &mut dyn Writer,
        artifact_id: &str,
        at: &str,
    ) -> Result<bool, Refused> {
        refusable(
            "mark_confirmed",
            &format!("artifact_id={artifact_id:?} at={at:?}"),
        )?;
        Ok(true)
    }

    fn described_sources(
        _reader: &dyn Reader,
    ) -> Result<Vec<common::described_source::DescribedSource>, GraphError> {
        stored("described_sources", "")?;
        Ok(the_answer("described_sources").unwrap_or_default())
    }

    fn describe_source(
        _batch: &mut dyn Writer,
        source: &common::described_source::DescribedSource,
    ) -> Result<(), Refused> {
        refusable(
            "describe_source",
            &format!("{} {:?} at {}", source.id, source.name, source.version),
        )
    }

    fn record_drift_event(
        _batch: &mut dyn Writer,
        event: &artifact::drift::DriftEvent<'_>,
    ) -> Result<bool, Refused> {
        refusable("record_drift_event", &format!("{event:?}"))?;
        Ok(true)
    }

    fn add_artifact(
        _batch: &mut dyn Writer,
        args: artifact::register::AddArtifact,
        nulled: &[String],
    ) -> Result<artifact::register::Added, Refused> {
        refusable("add_artifact", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_artifact"))
    }

    fn link_artifact(
        _batch: &mut dyn Writer,
        args: artifact::register::LinkArtifact,
        target_type: &str,
    ) -> Result<artifact::register::Linked, Refused> {
        refusable(
            "link_artifact",
            &format!("{args:?} target_type={target_type:?}"),
        )?;
        Ok(says("link_artifact"))
    }

    fn realizes(
        _batch: &mut dyn Writer,
        artifact_id: &str,
        target_type: &str,
        target_id: &str,
        completeness: Option<&str>,
        conformance: Option<&str>,
    ) -> Result<Properties, GraphError> {
        stored(
            "realizes",
            &format!("{artifact_id} {target_type} {target_id} {completeness:?} {conformance:?}"),
        )?;
        Ok(says("realizes"))
    }

    fn add_capability(
        _batch: &mut dyn Writer,
        _search: &dyn ReadsAlike,
        args: capability::AddCapability,
        nulled: &[String],
    ) -> Result<capability::Added, Refused> {
        refusable("add_capability", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_capability"))
    }

    fn set_capability_status(
        _batch: &mut dyn Writer,
        args: capability::SetCapabilityStatus,
    ) -> Result<capability::StatusMoved, Refused> {
        refusable("set_capability_status", &format!("{args:?}"))?;
        Ok(says("set_capability_status"))
    }

    fn add_change_event(
        _batch: &mut dyn Writer,
        args: change_event::AddChangeEvent,
        nulled: &[String],
    ) -> Result<change_event::ChangeAdded, Refused> {
        refusable("add_change_event", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_change_event"))
    }

    fn snapshot_before_change(
        _batch: &mut dyn Writer,
        args: change_event::SnapshotBeforeChange,
    ) -> Result<change_event::Recorded, Refused> {
        refusable("snapshot_before_change", &format!("{args:?}"))?;
        Ok(says("snapshot_before_change"))
    }

    fn claim_region(
        _batch: &mut dyn Writer,
        claim: &claims::ClaimRegion<'_>,
        liveness: &dyn Fn(&str) -> claims::Liveness,
    ) -> Result<claims::Claim, Refused> {
        refusable("claim_region", &format!("{claim:?}"))?;
        let mut held: claims::Claim = says("claim_region");
        held.liveness = liveness(claim.seat);
        Ok(held)
    }

    fn release_claim(
        _batch: &mut dyn Writer,
        contributor_id: &str,
        seed_id: &str,
    ) -> Result<bool, Refused> {
        refusable(
            "release_claim",
            &format!("contributor_id={contributor_id:?} seed_id={seed_id:?}"),
        )?;
        Ok(says("release_claim"))
    }

    fn claim_age(
        _reader: &dyn Reader,
        record: &Record,
        today: &str,
    ) -> Result<ClaimAge, GraphError> {
        stored("claim_age", &format!("{} {today}", record.id))?;
        Ok(the_answer("claim_age").unwrap_or_default())
    }

    fn kept_references(_reader: &dyn Reader) -> Result<Vec<(String, String, String)>, GraphError> {
        stored("kept_references", "")?;
        Ok(the_answer("kept_references").unwrap_or_default())
    }

    fn references(
        _reader: &dyn Reader,
    ) -> Result<Vec<common::design_reference::Reference>, GraphError> {
        stored("references", "")?;
        Ok(the_answer("references").unwrap_or_default())
    }

    fn revise_or_create(
        batch: &mut dyn Writer,
        record_type: &str,
        id: &str,
        set: Properties,
    ) -> Result<Option<Record>, GraphError> {
        stored("revise_or_create", &format!("{record_type} {id}"))?;
        let before = batch.record(record_type, id)?;
        match &before {
            Some(prior) => {
                let mut properties = prior.properties.clone();
                properties.extend(set);
                batch.put_record(record_type, id, properties, Expect::Existing)?;
            }
            None => {
                batch.put_record(record_type, id, set, Expect::New)?;
            }
        }
        Ok(before)
    }

    fn preserve_prior(
        _batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<(), GraphError> {
        stored("preserve_prior", &format!("{} {now:?}", prior.id))
    }

    fn revision_of(
        _reader: &dyn Reader,
        prior: &Record,
        now: &Properties,
    ) -> Result<common::keep_prior::Revision, GraphError> {
        stored("revision_of", &format!("{} {now:?}", prior.id))?;
        Ok(says("revision_of"))
    }

    fn changed_since(
        _reader: &dyn Reader,
        now: &Record,
        mark: &str,
    ) -> Result<Option<Vec<String>>, GraphError> {
        stored("changed_since", &format!("{} {mark}", now.id))?;
        Ok(None)
    }

    fn approver_must_exist(
        _batch: &dyn Writer,
        approver: Option<&str>,
        tool: &str,
    ) -> Result<Result<(), String>, GraphError> {
        stored("approver_must_exist", &format!("{approver:?} {tool}"))?;
        Ok(match the_answer::<&str>("approver_must_exist") {
            Some(words) => Err(words.into()),
            None => Ok(()),
        })
    }

    fn owner_can_settle(_batch: &dyn Writer) -> Result<bool, GraphError> {
        stored("owner_can_settle", "")?;
        Ok(the_answer("owner_can_settle").unwrap_or_default())
    }

    fn require_contributor(
        _reader: &dyn Reader,
        id: &str,
        tool: &str,
        verb: &str,
    ) -> Result<Result<(), String>, GraphError> {
        stored("require_contributor", &format!("{id} {tool} {verb}"))?;
        Ok(match the_answer::<&str>("require_contributor") {
            Some(words) => Err(words.into()),
            None => Ok(()),
        })
    }

    fn sign_as_approver(
        _batch: &mut dyn Writer,
        record_type: &str,
        id: &str,
        approver: Option<&str>,
        acted_at: Option<&str>,
    ) -> Result<Result<(), String>, GraphError> {
        stored(
            "sign_as_approver",
            &format!("{record_type} {id} {approver:?} {acted_at:?}"),
        )?;
        Ok(match the_answer::<&str>("sign_as_approver") {
            Some(words) => Err(words.into()),
            None => Ok(()),
        })
    }

    fn interfaces_not_here(
        _reader: &dyn Reader,
        pin: &common::pin::Pin,
    ) -> Result<Vec<String>, GraphError> {
        stored("interfaces_not_here", &pin.id)?;
        Ok(the_answer("interfaces_not_here").unwrap_or_default())
    }

    fn pins(_reader: &dyn Reader) -> Result<Vec<common::pin::Pin>, GraphError> {
        stored("pins", "")?;
        Ok(the_answer("pins").unwrap_or_default())
    }

    fn first_type_holding(reader: &dyn Reader, id: &str) -> Result<Option<String>, GraphError> {
        stored("first_type_holding", id)?;
        Ok(match reader.record_by_id(id)? {
            ById::One(record) => Some(record.record_type),
            _ => None,
        })
    }

    fn resolve(
        reader: &dyn Reader,
        given: Option<&str>,
        id: &str,
        field: &str,
    ) -> Result<String, common::resolve::Unresolved> {
        told("resolve", &format!("{given:?} {id} {field}"))
            .map_err(|words| Unresolved::Refusal(words.into()))?;
        match (given, reader.record_by_id(id)) {
            (Some(given), _) => Ok(given.into()),
            (None, Ok(ById::One(record))) => Ok(record.record_type),
            (None, _) => Err(Unresolved::Failure(format!("nothing is {id}"))),
        }
    }

    fn is_an_agent(_reader: &dyn Reader, id: &str) -> Result<bool, GraphError> {
        stored("is_an_agent", id)?;
        Ok(the_answer("is_an_agent").unwrap_or_default())
    }

    fn on_link(
        _reader: &dyn Reader,
        link: &Link,
    ) -> Result<Option<common::who_acted::WhoActed>, GraphError> {
        stored(
            "on_link",
            &format!("{} {} {}", link.link_type, link.from, link.to),
        )?;
        Ok(the_answer("on_link").unwrap_or_default())
    }

    fn on_record(
        _reader: &dyn Reader,
        record: &Record,
    ) -> Result<Option<common::who_acted::WhoActed>, GraphError> {
        stored("on_record", &record.id)?;
        Ok(the_answer("on_record").unwrap_or_default())
    }

    fn add_component(
        _batch: &mut dyn Writer,
        _search: &dyn ReadsAlike,
        args: component::AddComponent,
        nulled: &[String],
    ) -> Result<component::Added, Refused> {
        refusable("add_component", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_component"))
    }

    fn add_constraint(
        _batch: &mut dyn Writer,
        _search: &dyn ReadsAlike,
        args: constraint::AddConstraint,
        nulled: &[String],
    ) -> Result<constraint::Added, Refused> {
        refusable("add_constraint", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_constraint"))
    }

    fn record_acknowledgement(
        batch: &mut dyn Writer,
        ack: &decision::acknowledge::Acknowledge,
    ) -> Result<String, Refused> {
        // It finds what the items before it left, and leaves a record behind even when it refuses.
        let found = batch.count_records(Some("Actor"))?;
        let left = graph::props! {"name" => "Left"};
        batch.put_record("Actor", &format!("who:left-{found}"), left, Expect::New)?;
        refusable("record_acknowledgement", &format!("found={found} {ack:?}"))?;
        Ok(says("record_acknowledgement"))
    }

    fn add_decision(
        _batch: &mut dyn Writer,
        _search: &dyn ReadsAlike,
        this_design: &str,
        args: decision::AddDecision,
        nulled: &[String],
    ) -> Result<decision::DecisionAdded, Refused> {
        refusable(
            "add_decision",
            &format!("this_design={this_design:?} {args:?} nulled={nulled:?}"),
        )?;
        Ok(says("add_decision"))
    }

    fn discontinued(
        _views: &dyn Results,
        _view: &dyn CommitView,
        id: &str,
    ) -> Result<bool, ViewsError> {
        stored("discontinued", id).map_err(ViewsError::Read)?;
        Ok(the_answer("discontinued").unwrap_or_default())
    }

    fn set_quality_target(
        _batch: &mut dyn Writer,
        args: decision::SetQualityTarget,
    ) -> Result<Record, Refused> {
        refusable("set_quality_target", &format!("{args:?}"))?;
        Ok(says("set_quality_target"))
    }

    fn set_decision_status(
        _batch: &mut dyn Writer,
        args: decision::SetDecisionStatus,
    ) -> Result<decision::StatusMoved, Refused> {
        refusable("set_decision_status", &format!("{args:?}"))?;
        Ok(says("set_decision_status"))
    }

    fn add_epoch(
        _batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        planned: bool,
    ) -> Result<epoch::Written, Refused> {
        refusable(
            "add_epoch",
            &format!("{args:?} nulled={nulled:?} planned={planned:?}"),
        )?;
        Ok(says("add_epoch"))
    }

    fn add_release(
        _batch: &mut dyn Writer,
        args: epoch::AddRelease,
        nulled: &[String],
    ) -> Result<epoch::Written, Refused> {
        refusable("add_release", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_release"))
    }

    fn close_increment(
        _batch: &mut dyn Writer,
        args: planning::close::CloseIncrement,
        unfinished: &planning::close::Unfinished,
    ) -> Result<planning::close::Closed, Refused> {
        refusable(
            "close_increment",
            &format!("{args:?} unfinished={unfinished:?}"),
        )?;
        Ok(says("close_increment"))
    }

    fn includes_all(
        _batch: &mut dyn Writer,
        args: epoch::includes_all::IncludesAll,
    ) -> Result<epoch::includes_all::Manifest, Refused> {
        refusable("includes_all", &format!("{args:?}"))?;
        Ok(says("includes_all"))
    }

    fn plan_epoch(
        _batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        steps: Vec<planning::plan::Step>,
    ) -> Result<planning::plan::Planned, Refused> {
        refusable(
            "plan_epoch",
            &format!("{args:?} nulled={nulled:?} steps={steps:?}"),
        )?;
        Ok(says("plan_epoch"))
    }

    fn record_finding(
        _batch: &mut dyn Writer,
        args: finding::RecordFinding,
        nulled: &[String],
    ) -> Result<finding::Recorded, Refused> {
        refusable("record_finding", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("record_finding"))
    }

    fn add_interface(
        _batch: &mut dyn Writer,
        _search: &dyn ReadsAlike,
        args: interface::AddInterface,
        nulled: &[String],
    ) -> Result<interface::Added, Refused> {
        refusable("add_interface", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_interface"))
    }

    fn set_interface_spec(
        _batch: &mut dyn Writer,
        args: interface::SetInterfaceSpec,
    ) -> Result<Record, Refused> {
        refusable("set_interface_spec", &format!("{args:?}"))?;
        Ok(says("set_interface_spec"))
    }

    fn genesis(
        _batch: &mut dyn Writer,
        args: project_start::Genesis,
    ) -> Result<project_start::Started, Refused> {
        refusable("genesis", &format!("{args:?}"))?;
        Ok(says("genesis"))
    }

    fn set_closure_criterion(
        _batch: &mut dyn Writer,
        args: project_start::SetClosureCriterion,
    ) -> Result<Record, Refused> {
        refusable("set_closure_criterion", &format!("{args:?}"))?;
        Ok(says("set_closure_criterion"))
    }

    fn answer_question(
        _batch: &mut dyn Writer,
        named: &str,
        args: question::AnswerQuestion,
    ) -> Result<question::Answered, Refused> {
        refusable("answer_question", &format!("named={named:?} {args:?}"))?;
        Ok(says("answer_question"))
    }

    fn ask_question(
        _batch: &mut dyn Writer,
        args: question::AskQuestion,
    ) -> Result<question::Asked, Refused> {
        refusable("ask_question", &format!("{args:?}"))?;
        Ok(says("ask_question"))
    }

    fn record_put_for_finding(
        _batch: &mut dyn Writer,
        put: &question::PutForFinding,
    ) -> Result<String, Refused> {
        refusable("record_put_for_finding", &format!("{put:?}"))?;
        Ok(says("record_put_for_finding"))
    }

    fn add_requirement(
        _batch: &mut dyn Writer,
        _search: &dyn ReadsAlike,
        args: requirement::AddRequirement,
        nulled: &[String],
    ) -> Result<requirement::Added, Refused> {
        refusable("add_requirement", &format!("{args:?} nulled={nulled:?}"))?;
        Ok(says("add_requirement"))
    }

    fn received(_reader: &dyn Reader) -> Result<Vec<requirement::handoff::Received>, GraphError> {
        stored("received", "")?;
        Ok(the_answer("received").unwrap_or_default())
    }

    fn sent(_reader: &dyn Reader) -> Result<Vec<requirement::handoff::Sent>, GraphError> {
        stored("sent", "")?;
        Ok(the_answer("sent").unwrap_or_default())
    }

    fn set_requirement_lineage(
        _batch: &mut dyn Writer,
        args: requirement::SetRequirementLineage,
    ) -> Result<Record, Refused> {
        refusable("set_requirement_lineage", &format!("{args:?}"))?;
        Ok(says("set_requirement_lineage"))
    }

    fn set_requirement_status(
        _batch: &mut dyn Writer,
        args: requirement::SetRequirementStatus,
    ) -> Result<requirement::StatusMoved, Refused> {
        refusable("set_requirement_status", &format!("{args:?}"))?;
        Ok(says("set_requirement_status"))
    }

    fn draw_edges(
        _batch: &mut dyn Writer,
        items: &[typed_links::draw::Item],
        unfit: &[Option<String>],
        check_only: bool,
    ) -> Result<typed_links::draw::Drawn, Refused> {
        refusable(
            "draw_edges",
            &format!("items={items:?} unfit={unfit:?} check_only={check_only:?}"),
        )?;
        Ok(says("draw_edges"))
    }

    fn authored_by(
        _batch: &mut dyn Writer,
        args: typed_links::govern::AuthoredBy,
    ) -> Result<Link, Refused> {
        refusable("authored_by", &format!("{args:?}"))?;
        Ok(says("authored_by"))
    }

    fn governed_by(
        _batch: &mut dyn Writer,
        args: typed_links::govern::GovernedBy,
    ) -> Result<typed_links::govern::Governed, Refused> {
        refusable("governed_by", &format!("{args:?}"))?;
        Ok(says("governed_by"))
    }

    fn reference_target(
        _reader: &dyn Reader,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError> {
        stored("reference_target", id)?;
        Ok(the_answer("reference_target").unwrap_or_default())
    }

    fn review_relations(
        _batch: &mut dyn Writer,
        this_design: &str,
        args: typed_links::review::Review,
    ) -> Result<typed_links::review::Reviewed, Refused> {
        refusable(
            "review_relations",
            &format!("this_design={this_design:?} {args:?}"),
        )?;
        Ok(says("review_relations"))
    }

    fn schedule_accepted(
        _batch: &mut dyn Writer,
        item_type: &str,
        item_id: &str,
        epoch_id: &str,
    ) -> Result<(), Refused> {
        refusable(
            "schedule_accepted",
            &format!("item_type={item_type:?} item_id={item_id:?} epoch_id={epoch_id:?}"),
        )
    }

    fn add_inference(
        batch: &mut dyn Writer,
        args: &typed_links::step::AddInference,
        nulled: &[String],
        says_both: &dyn Fn(&Record) -> bool,
    ) -> Result<typed_links::step::StepWritten, Refused> {
        let both = |record_type: &str, id: &str| {
            let record = batch.record(record_type, id).ok().flatten();
            record.is_some_and(|record| says_both(&record))
        };
        let both = (
            both("Requirement", "req:said"),
            both("Requirement", "req:not-said"),
        );
        refusable(
            "add_inference",
            &format!("{args:?} nulled={nulled:?} both={both:?}"),
        )?;
        Ok(says("add_inference"))
    }

    fn add_verification(
        batch: &mut dyn Writer,
        args: verification::AddVerification,
        nulled: &[String],
        reads: &dyn Fn(&dyn Reader, &str) -> Result<String, Refused>,
    ) -> Result<verification::Added, Refused> {
        let read = reads(&*batch, "req:said")?;
        refusable(
            "add_verification",
            &format!("{args:?} nulled={nulled:?} reads={read}"),
        )?;
        Ok(says("add_verification"))
    }

    fn written(
        _view: &dyn Reader,
        record_type: &str,
        id: &str,
    ) -> Result<Option<common::held_elsewhere::Written>, GraphError> {
        stored("written", &format!("{record_type} {id}"))?;
        Ok(the_answer("written").unwrap_or_default())
    }

    fn held_alike(
        _view: &dyn Reader,
        _search: &dyn ReadsAlike,
        design: &str,
        from: &str,
        written: &[common::held_elsewhere::Written],
    ) -> Result<Vec<common::held_elsewhere::HeldAlike>, String> {
        let ids: Vec<&str> = written.iter().map(|w| w.id.as_str()).collect();
        told("held_alike", &format!("{design} {from} {ids:?}")).map_err(str::to_string)?;
        Ok(the_answer("held_alike").unwrap_or_default())
    }

    fn mark_drift_resolved(_batch: &mut dyn Writer, event_id: &str) -> Result<bool, Refused> {
        refusable("mark_drift_resolved", &format!("{event_id:?}"))?;
        Ok(true)
    }

    fn stamp_compared(
        _batch: &mut dyn Writer,
        verification_id: &str,
        outcome: &str,
        at: Option<&str>,
    ) -> Result<bool, Refused> {
        refusable(
            "stamp_compared",
            &format!("verification_id={verification_id:?} outcome={outcome:?} at={at:?}"),
        )?;
        Ok(true)
    }

    fn set_verification_status(
        _batch: &mut dyn Writer,
        args: verification::SetVerificationStatus,
    ) -> Result<verification::StatusMoved, Refused> {
        refusable("set_verification_status", &format!("{args:?}"))?;
        Ok(says("set_verification_status"))
    }
}
