//! What the tools ask of `kinds`, as one trait ([`Kinds`]), which [`Below`](super::Below) includes: every function of it that
//! reads a design or writes one. A small function of its arguments alone, a value, an argument type and a constant are used
//! as they are (detailed design 11, section 3, "What the tools ask of the modules below").
//!
//! Each reads through `graph`'s traits and writes through them, so an answer to this trait is asked with whatever reader
//! or batch the call has.

use graph::dates::ClaimAge;
use graph::{CommitView, GraphError, Link, Properties, Reader, Record, Writer};
use kinds::{
    Refused, artifact, capability, change_event, claims, common, component, constraint, decision,
    epoch, finding, interface, project_start, question, requirement, typed_links, verification,
};
use search::ReadsAlike;
use views::{Results, ViewsError};

/// What a tool asks of `kinds`. The program's answer is `AsItRuns`.
pub trait Kinds {
    /// What the keeping of earlier content during one import remembers from one record to the next.
    type Keeping: Default;

    /// Keep what a record held before an import, when the import replaced some of it.
    fn keep_before_an_import(
        keeping: &mut Self::Keeping,
        batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<common::keep_prior::Kept, GraphError>;

    /// How what is built of a part reads.
    fn built_reading(
        views: &dyn Results,
        view: &dyn CommitView,
        component_id: &str,
    ) -> Result<artifact::BuiltReading, ViewsError>;

    /// Accept the checksums of registered files, each against its change.
    fn set_artifact_checksums(
        batch: &mut dyn Writer,
        args: artifact::checksums::SetChecksums,
    ) -> Result<artifact::checksums::Checksums, Refused>;

    /// Mark a registered file as seen to match at a time; whether it is there to mark.
    fn mark_confirmed(batch: &mut dyn Writer, artifact_id: &str, at: &str)
    -> Result<bool, Refused>;

    /// The sources this design says it describes, each with the version, in order of id.
    fn described_sources(
        reader: &dyn Reader,
    ) -> Result<Vec<common::described_source::DescribedSource>, GraphError>;

    /// Say that the design describes a source at a version from now on.
    fn describe_source(
        batch: &mut dyn Writer,
        source: &common::described_source::DescribedSource,
    ) -> Result<(), Refused>;

    /// Write a drift event and what it is about; whether it is new.
    fn record_drift_event(
        batch: &mut dyn Writer,
        event: &artifact::drift::DriftEvent<'_>,
    ) -> Result<bool, Refused>;

    /// Write a file's record.
    fn add_artifact(
        batch: &mut dyn Writer,
        args: artifact::register::AddArtifact,
        nulled: &[String],
    ) -> Result<artifact::register::Added, Refused>;

    /// Write a file's record and what it implements.
    fn link_artifact(
        batch: &mut dyn Writer,
        args: artifact::register::LinkArtifact,
        target_type: &str,
    ) -> Result<artifact::register::Linked, Refused>;

    /// Draw what a file implements.
    fn realizes(
        batch: &mut dyn Writer,
        artifact_id: &str,
        target_type: &str,
        target_id: &str,
        completeness: Option<&str>,
        conformance: Option<&str>,
    ) -> Result<Properties, GraphError>;

    /// Write a function.
    fn add_capability(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: capability::AddCapability,
        nulled: &[String],
    ) -> Result<capability::Added, Refused>;

    /// Move a function's status.
    fn set_capability_status(
        batch: &mut dyn Writer,
        args: capability::SetCapabilityStatus,
    ) -> Result<capability::StatusMoved, Refused>;

    /// Write a change and what it touched.
    fn add_change_event(
        batch: &mut dyn Writer,
        args: change_event::AddChangeEvent,
        nulled: &[String],
    ) -> Result<change_event::ChangeAdded, Refused>;

    /// Keep a record as it was, with the change that is about to be made.
    fn snapshot_before_change(
        batch: &mut dyn Writer,
        args: change_event::SnapshotBeforeChange,
    ) -> Result<change_event::Recorded, Refused>;

    /// Hold a region for a contributor, with the liveness of its seat as `liveness` reads it.
    fn claim_region(
        batch: &mut dyn Writer,
        claim: &claims::ClaimRegion<'_>,
        liveness: &dyn Fn(&str) -> claims::Liveness,
    ) -> Result<claims::Claim, Refused>;

    /// Take a claim off; whether there was one.
    fn release_claim(
        batch: &mut dyn Writer,
        contributor_id: &str,
        seed_id: &str,
    ) -> Result<bool, Refused>;

    /// How old what a record says of itself is.
    fn claim_age(reader: &dyn Reader, record: &Record, today: &str)
    -> Result<ClaimAge, GraphError>;

    /// The references a design keeps to records of others, each with its design and its id there.
    fn kept_references(reader: &dyn Reader) -> Result<Vec<(String, String, String)>, GraphError>;

    /// The references a design keeps, with what each holds.
    fn references(
        reader: &dyn Reader,
    ) -> Result<Vec<common::design_reference::Reference>, GraphError>;

    /// Write a record, new or as a revision; the record it replaced.
    fn revise_or_create(
        batch: &mut dyn Writer,
        record_type: &str,
        id: &str,
        set: Properties,
    ) -> Result<Option<Record>, GraphError>;

    /// Keep what a revision replaces.
    fn preserve_prior(
        batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<(), GraphError>;

    /// What a revision replaced, as a reply says it.
    fn revision_of(
        reader: &dyn Reader,
        prior: &Record,
        now: &Properties,
    ) -> Result<common::keep_prior::Revision, GraphError>;

    /// Which properties of a record differ from what it held when its content's hash began so, read from the versions kept
    /// of it; `None` when none of those looked through has that content.
    fn changed_since(
        reader: &dyn Reader,
        now: &Record,
        mark: &str,
    ) -> Result<Option<Vec<String>>, GraphError>;

    /// Whether the approver a call names is a contributor, or the words that refuse it.
    fn approver_must_exist(
        batch: &dyn Writer,
        approver: Option<&str>,
        tool: &str,
    ) -> Result<Result<(), String>, GraphError>;

    /// Whether the design has an owner whose word settles intent.
    fn owner_can_settle(batch: &dyn Writer) -> Result<bool, GraphError>;

    /// Whether this id is a contributor, or the words that refuse it.
    fn require_contributor(
        reader: &dyn Reader,
        id: &str,
        tool: &str,
        verb: &str,
    ) -> Result<Result<(), String>, GraphError>;

    /// Draw the approver's signature.
    fn sign_as_approver(
        batch: &mut dyn Writer,
        record_type: &str,
        id: &str,
        approver: Option<&str>,
        acted_at: Option<&str>,
    ) -> Result<Result<(), String>, GraphError>;

    /// Of the interfaces a pin's use crosses, the ones this design does not hold.
    fn interfaces_not_here(
        reader: &dyn Reader,
        pin: &common::pin::Pin,
    ) -> Result<Vec<String>, GraphError>;

    /// The designs this one pins.
    fn pins(reader: &dyn Reader) -> Result<Vec<common::pin::Pin>, GraphError>;

    /// The first type that holds a record of this id.
    fn first_type_holding(reader: &dyn Reader, id: &str) -> Result<Option<String>, GraphError>;

    /// The type of a record: the one given, or the one that holds the id.
    fn resolve(
        reader: &dyn Reader,
        given: Option<&str>,
        id: &str,
        field: &str,
    ) -> Result<String, common::resolve::Unresolved>;

    /// Whether this contributor is an agent.
    fn is_an_agent(reader: &dyn Reader, id: &str) -> Result<bool, GraphError>;

    /// Who acted, of an author link that does not say.
    fn on_link(
        reader: &dyn Reader,
        link: &Link,
    ) -> Result<Option<common::who_acted::WhoActed>, GraphError>;

    /// Who acted, of a record that does not say.
    fn on_record(
        reader: &dyn Reader,
        record: &Record,
    ) -> Result<Option<common::who_acted::WhoActed>, GraphError>;

    /// Write a part.
    fn add_component(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: component::AddComponent,
        nulled: &[String],
    ) -> Result<component::Added, Refused>;

    /// Write a limit.
    fn add_constraint(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: constraint::AddConstraint,
        nulled: &[String],
    ) -> Result<constraint::Added, Refused>;

    /// Write that a finding is acknowledged; the decision's id.
    fn record_acknowledgement(
        batch: &mut dyn Writer,
        ack: &decision::acknowledge::Acknowledge,
    ) -> Result<String, Refused>;

    /// Write a decision.
    fn add_decision(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        this_design: &str,
        args: decision::AddDecision,
        nulled: &[String],
    ) -> Result<decision::DecisionAdded, Refused>;

    /// Whether an accepted decision withdrew this record.
    fn discontinued(
        views: &dyn Results,
        view: &dyn CommitView,
        id: &str,
    ) -> Result<bool, ViewsError>;

    /// Write a quality target.
    fn set_quality_target(
        batch: &mut dyn Writer,
        args: decision::SetQualityTarget,
    ) -> Result<Record, Refused>;

    /// Move a decision's status.
    fn set_decision_status(
        batch: &mut dyn Writer,
        args: decision::SetDecisionStatus,
    ) -> Result<decision::StatusMoved, Refused>;

    /// Write an epoch.
    fn add_epoch(
        batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        planned: bool,
    ) -> Result<epoch::Written, Refused>;

    /// Write a release.
    fn add_release(
        batch: &mut dyn Writer,
        args: epoch::AddRelease,
        nulled: &[String],
    ) -> Result<epoch::Written, Refused>;

    /// Close an increment, with what is unfinished in it.
    fn close_increment(
        batch: &mut dyn Writer,
        args: planning::close::CloseIncrement,
        unfinished: &planning::close::Unfinished,
    ) -> Result<planning::close::Closed, Refused>;

    /// Put into a release what it holds.
    fn includes_all(
        batch: &mut dyn Writer,
        args: epoch::includes_all::IncludesAll,
    ) -> Result<epoch::includes_all::Manifest, Refused>;

    /// Plan an increment and its steps.
    fn plan_epoch(
        batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        steps: Vec<planning::plan::Step>,
    ) -> Result<planning::plan::Planned, Refused>;

    /// Write a finding.
    fn record_finding(
        batch: &mut dyn Writer,
        args: finding::RecordFinding,
        nulled: &[String],
    ) -> Result<finding::Recorded, Refused>;

    /// Write an interface.
    fn add_interface(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: interface::AddInterface,
        nulled: &[String],
    ) -> Result<interface::Added, Refused>;

    /// Write what an interface promises.
    fn set_interface_spec(
        batch: &mut dyn Writer,
        args: interface::SetInterfaceSpec,
    ) -> Result<Record, Refused>;

    /// Start a design.
    fn genesis(
        batch: &mut dyn Writer,
        args: project_start::Genesis,
    ) -> Result<project_start::Started, Refused>;

    /// Write what a design is finished by.
    fn set_closure_criterion(
        batch: &mut dyn Writer,
        args: project_start::SetClosureCriterion,
    ) -> Result<Record, Refused>;

    /// Write an answer.
    fn answer_question(
        batch: &mut dyn Writer,
        named: &str,
        args: question::AnswerQuestion,
    ) -> Result<question::Answered, Refused>;

    /// Write a question.
    fn ask_question(
        batch: &mut dyn Writer,
        args: question::AskQuestion,
    ) -> Result<question::Asked, Refused>;

    /// Write that a finding was put to a person; the question's id.
    fn record_put_for_finding(
        batch: &mut dyn Writer,
        put: &question::PutForFinding,
    ) -> Result<String, Refused>;

    /// Write a requirement.
    fn add_requirement(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: requirement::AddRequirement,
        nulled: &[String],
    ) -> Result<requirement::Added, Refused>;

    /// What this design took over from others.
    fn received(reader: &dyn Reader) -> Result<Vec<requirement::handoff::Received>, GraphError>;

    /// What this design handed on to others.
    fn sent(reader: &dyn Reader) -> Result<Vec<requirement::handoff::Sent>, GraphError>;

    /// Write what a requirement comes from.
    fn set_requirement_lineage(
        batch: &mut dyn Writer,
        args: requirement::SetRequirementLineage,
    ) -> Result<Record, Refused>;

    /// Move a requirement's status.
    fn set_requirement_status(
        batch: &mut dyn Writer,
        args: requirement::SetRequirementStatus,
    ) -> Result<requirement::StatusMoved, Refused>;

    /// Draw a batch of typed links, all or none.
    fn draw_edges(
        batch: &mut dyn Writer,
        items: &[typed_links::draw::Item],
        unfit: &[Option<String>],
        check_only: bool,
    ) -> Result<typed_links::draw::Drawn, Refused>;

    /// Draw who wrote or approved a record.
    fn authored_by(
        batch: &mut dyn Writer,
        args: typed_links::govern::AuthoredBy,
    ) -> Result<Link, Refused>;

    /// Draw what decision governs a record.
    fn governed_by(
        batch: &mut dyn Writer,
        args: typed_links::govern::GovernedBy,
    ) -> Result<typed_links::govern::Governed, Refused>;

    /// The design and the id a reference stands for.
    fn reference_target(
        reader: &dyn Reader,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError>;

    /// Settle links that were proposed.
    fn review_relations(
        batch: &mut dyn Writer,
        this_design: &str,
        args: typed_links::review::Review,
    ) -> Result<typed_links::review::Reviewed, Refused>;

    /// Schedule what was just accepted into an increment.
    fn schedule_accepted(
        batch: &mut dyn Writer,
        item_type: &str,
        item_id: &str,
        epoch_id: &str,
    ) -> Result<(), Refused>;

    /// Write a step of reasoning.
    fn add_inference(
        batch: &mut dyn Writer,
        args: &typed_links::step::AddInference,
        nulled: &[String],
        says_both: &dyn Fn(&Record) -> bool,
    ) -> Result<typed_links::step::StepWritten, Refused>;

    /// Write a check.
    fn add_verification(
        batch: &mut dyn Writer,
        args: verification::AddVerification,
        nulled: &[String],
        reads: &dyn Fn(&dyn Reader, &str) -> Result<String, Refused>,
    ) -> Result<verification::Added, Refused>;

    /// A record this design now holds, when another design may hold it too.
    fn written(
        view: &dyn Reader,
        record_type: &str,
        id: &str,
    ) -> Result<Option<common::held_elsewhere::Written>, GraphError>;

    /// The records of the design `design` that say the same as one of `written`, which the design `from` holds.
    fn held_alike(
        view: &dyn Reader,
        search: &dyn ReadsAlike,
        design: &str,
        from: &str,
        written: &[common::held_elsewhere::Written],
    ) -> Result<Vec<common::held_elsewhere::HeldAlike>, String>;

    /// Mark a drift event as resolved; whether it is there.
    fn mark_drift_resolved(batch: &mut dyn Writer, event_id: &str) -> Result<bool, Refused>;

    /// Mark what a check's comparison came to; whether it is there.
    fn stamp_compared(
        batch: &mut dyn Writer,
        verification_id: &str,
        outcome: &str,
        at: Option<&str>,
    ) -> Result<bool, Refused>;

    /// Write what a run of a check found.
    fn set_verification_status(
        batch: &mut dyn Writer,
        args: verification::SetVerificationStatus,
    ) -> Result<verification::StatusMoved, Refused>;
}
