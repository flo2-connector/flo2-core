# Interface 13: what a kind offers

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what the modules that may use `kinds` ask of
it directly.

**Built:** `kinds` holds code, since build 1 of 8. More of this document comes in build 7 of 8: the checks that need a
caller the gateway names: that an approver is the caller, and a settle with nobody established.

It is built on interfaces [4 (a kind's rules)](04-a-kinds-rules.md), [6 (a check)](06-a-check.md),
[7 (a tool)](07-a-tool.md) and [8 (find a design by its id)](08-find-a-design-by-its-id.md), and on the `kinds`
entry of the module list.

**How it stands to interface 4.** Interface 4 is what `kinds` registers with `graph`, and when `graph` runs it.
This document is the other half: what another module asks of a kind by calling it.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `kinds` | each kind's constructor and status moves, the writer's credit, and what a kind says about one of its records |
| Uses | `tools` | its handlers call a kind's constructor or status move; it has every unit register its rules, once, when it puts a design together |
| Uses | `callpath` | asks for the writer's credit, once per batch, before the commit |
| Uses | `checks` | asks what a kind says about one of its records, and writes through a kind's constructor |
| Uses | `hub` | makes its own records through a kind's constructor, as `checks` does (decided on 2026-12-04; section 2) |

```mermaid
flowchart TB
  tools["tools: a handler"]
  callpath["callpath"]
  checks["checks"]
  hub["hub"]
  kinds["kinds: one unit per kind"]
  batch["a write batch or a read view (interface 3)"]
  tools -- "make this record; move this status; draw this link" --> kinds
  callpath -- "credit the writer of this batch" --> kinds
  checks -- "what does this kind say about this record" --> kinds
  hub -- "make this record" --> kinds
  kinds -- "reads and writes" --> batch
  kinds -- "fields for the reply, or a refusal in the kind's words" --> tools
```

## 2. What crosses

### Asked by a handler in `tools`

| Ask | Given | Answer |
|---|---|---|
| Register your rules | the open design being put together | done (interface 4, section 4). Asked once for each unit |
| The definitions | nothing | the definitions `views` and `search` need, as data: the withdrawn set and the design network for `views`, the link types of a hit's linked records for `search`. `tools` hands them on when it attaches each (added 2026-12-05); and the network of a design's parts, which `checks` builds through `views` on each run (added 2026-12-13, build 5 step 7) |
| Make a record of this kind | a write batch, which carries the writer's facts; the tool's arguments | the record, and named fields for the reply; or a refusal in the kind's own words |
| Move a status | a write batch; the record; the status asked for; the tool's arguments | the same |
| State what an interface's consumer must agree with | a write batch; the interface's id; the fields given | the record as stored, every field not given kept; or a refusal: the interface is not there (added 2026-12-15, build 5 step 16) |
| Draw a typed link | a write batch; both ends; the tool's arguments | the same. For `draw_edges`, every item is checked and nothing is written if one fails |

These are the 37 tools the module list gives to `kinds` (33 until 2026-12-14). Which rules run in a constructor, and which are
registered with `graph` so that `create_node` meets them too, is the table in interface 4, section 7.

### Asked by `callpath`

| Ask | Given | Answer |
|---|---|---|
| Credit the writer | the batch; the records the batch touched; the writer's facts | done: `kinds` draws the author links through the batch, before the commit (interface 4, section 4) |
| Check the writer, before a write's batch is opened | a read view; who the write is for; the acting agent, if one is named | done; or the refusal in reflow2's words: no contributor has that id (with reflow2's hint when a name was given in place of an id), the id is an actor's where a contributor is needed, or the acting agent is not a contributor of the kind "automated agent". It reads by id and by the indexed `name`, and scans nothing (added 2026-12-05, [detailed design 12](../detailed-design/12-callpath.md)) |

### Asked by `checks`

| Ask | Given | Answer |
|---|---|---|
| What does this kind say about this record | a read view; the record | the kind's answer, for example whether a decision has been discontinued (interface 6, section 1) |
| Does this computed check count | a read view; the verification | whether it has its kept record. `kinds` holds the rule, and the checks that use it read it (interface 6, section 8) |
| Record an acknowledgement | a write batch; the findings' ids and reasons; the approver, if named | done: what reflow2 writes for `acknowledge_gaps`, by the decision unit (decided 2026-12-05, [detailed design 7](../detailed-design/07-checks.md), choice C3) |
| Record a question put for a finding | a write batch; the finding's id, the question and its evidence | done: what reflow2 writes on `gap_to_prompt`'s second pass, by the question unit (the same) |

### Asked by a handler in `tools`, for `reconcile`

`reconcile` may not use `kinds` and writes nothing: it returns what is to be recorded, and the handler asks these
of `kinds` ([interface 17](17-the-design-compared-with-what-the-outside-reports.md), sections 3 and 5; decided
2026-12-14). The first was listed under `checks` until `reconcile_artifacts` moved. The first two are built
(build 5 step 10, 2026-12-15: the artifact unit's `drift.rs`), and the two checksum answers of the last row are
public for the handler. The two of the verification unit are built too (step 13, 2026-12-15: its
`reconciled.rs`), and "record a drift event" draws the link to a check as it does to a file.

| Ask | Given | Answer |
|---|---|---|
| Record a drift event | a write batch; the event's id, what it is about and what drifted; the file or check it depends on, if any | done: what reflow2 writes for a divergence, once, with its link, by the artifact unit |
| Mark a file confirmed | a write batch; the file; the caller's time | done: the date the file was last confirmed, by the artifact unit |
| Stamp a check as compared | a write batch; the check; the outcome; the caller's time, if given | done: the outcome, the time, and the time of a failed run apart, by the verification unit. The check's status is not touched |
| Mark a drift event resolved | a write batch; the event | done: the event marked resolved, by the verification unit |
| Is this record withdrawn; do these two checksums agree | a read view and a record's id; two checksums | the two answers `reconcile` is handed, from the decision kind and the artifact unit |

### Asked by `hub`

| Ask | Given | Answer |
|---|---|---|
| Record a received requirement | a write batch; the requirement's id, name and words; the design and record it came from; the kind of hand-off; the sender, if named | done: what reflow2 writes for `receive_from_design`, by the requirement unit: the reference record, the proposed requirement with where it came from, its link for a piece or a derived requirement, the sender's author link (decided 2026-12-05, [detailed design 9](../detailed-design/09-hub.md), choice H1) |
| Record where a requirement or decision went | a write batch; the record; the design and record it went to; the kind of hand-off; the approver, if named | done: what reflow2 writes for `send_to_design`, by the requirement and decision units; a requirement moved out needs the owner's signature and is refused while still satisfied here (the same) |

## 3. Rules that hold

1. **A unit reads and writes through the batch or view it is handed, and through nothing else** (interface 4,
   section 2).
2. **A refusal is passed up unchanged.** Its words are the tool's behaviour (interface 4, rule 4).
3. **A unit is handed the writer's facts, never the session** (interface 4, rule 9).
4. **The writer's credit is drawn inside the batch, before the commit, and its failure fails the batch**
   (interface 4, rule 10 and section 9).
5. **A question from `checks` writes nothing** (interface 6, rules 1 and 2).
6. **A write made for a report, or by `hub`, meets the same rules as any other write.** An acknowledgement
   that names no approver is recorded with a note, as reflow2 records it, by the decision kind, in its own words,
   on a person's own machine; it is refused when the design is served for others and the gateway names nobody,
   as reflow2 refuses it there (interface 6, section 6; corrected 2026-12-05 from "refused", and on 2026-12-13,
   on the owner's word, from "refused when the call has nobody established": reflow2 0.105.0 refuses only when
   it is served for others, and records the acknowledgement with its note on a local design, where no writer is
   named). A requirement `hub` makes meets the registered rules every write meets, and not the near-match check, as in
   reflow2 (decided on 2026-12-05, [detailed design 9](../detailed-design/09-hub.md), choice H1, changing the 2026-12-04 wording that named the
   near-match check).
7. **The near-match check is the constructor's.** It asks `search` ([interface 15](15-text-search.md)) and also
   compares against the records the batch has made so far (interface 4, section 9).
8. **A unit does not scan.** Where it needs more than a key, a record's links or an indexed property give, it
   reads a derived result ([interface 14](14-derived-results.md); interface 4, rule 7). The exceptions are the
   reads listed in [detailed design 6](../detailed-design/06-kinds.md), section 6, each of one type and counted against a limit (added
   2026-12-05). Interface 4, rule 7, for registered rules, has no exceptions.

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| Refused by a kind's rule | a constructor, a status move or a typed link | the kind's refusal, unchanged |
| The credit failed | `callpath` asks for the writer's credit | the failure met; the batch fails with it |
| The writer or the acting agent cannot be recorded | `callpath` asks to check the writer | reflow2's words; no batch is opened and nothing is written |
| Storage failed, or stopped | any read or write | the failure, unchanged |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| Rules for one kind sit inside the general create, link and read functions | each rule is a unit's own, in its constructor or registered at a point | interface 4, section 8 |
| Every handler is a method of the one service type, and is handed the whole of it | a handler is handed a view or a batch and the caller's facts, and calls the kind's unit | interface 7, section 7 |
| The writer's credit is drawn when the call lets go of the design, and a failure there is only printed | it is asked for by `callpath` before the commit, and fails the batch | interface 4, section 8 |

## 6. Decided by the owner

Decided on 2026-12-03:

- **That this document be written**, with interfaces 14, 15 and 16, so that every allowed use between two modules
  has a document. No "may use" list is changed by it.

Decided on 2026-12-04:

- **`hub` makes its records through the kind's own constructor**, as `checks` does, so the same rules apply to
  every write (section 2; rule 6). No "may use" list is changed by it.

Decided on 2026-12-05, with [detailed design 6](../detailed-design/06-kinds.md):

- **The shape in which a unit is asked** (choice K1): a typed function for each tool, with an arguments type of
  its own, and one "register your rules" and one "the definitions" for all units. The handler in `tools` reads
  the tool's JSON into the arguments type.
- **What `kinds` writes for `views` and `search`**: "the definitions" (section 2), as decided with detailed
  designs 4 and 5 (choices V1 and T6).
- **The reads of every record of one type that a unit may make** (choice K4), listed in rule 8.

Decided on 2026-12-05, with [detailed design 7](../detailed-design/07-checks.md):

- **The three writes of `checks` are functions of the kind's units** (choice C3), each writing exactly what
  reflow2 writes, with reflow2's fixed ids; not the public constructors, whose ids and refusals differ (section 2).
- **The two writes of `hub`** (with [detailed design 9](../detailed-design/09-hub.md), choice H1): functions of the requirement and decision
  units that write what reflow2 writes. Read from reflow2 0.105.0's source: `receive_from_design` runs no
  near-match check, and the received requirement always lands proposed, so it settles nothing; `send_to_design`
  with `moved` needs the owner's signature. The registered rules run on both. This changes the 2026-12-04 point
  above, which named the near-match check.
- **An unsigned acknowledgement** is recorded with reflow2's note on a person's own machine, and refused when the
  design is served for others and the gateway names nobody (rule 6, corrected 2026-12-13).

Decided on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md):

- **`callpath` asks `kinds` to check the writer** (section 2), before a write's batch is opened. Interfaces 7
  (stage 4) and 9 (rule 1) said `callpath` checks the writer through `kinds`, and this document listed no ask
  for it.

## 7. Not decided

- **Which questions `checks` asks of each kind.** Each is listed when the check that asks it is brought over
  (interface 6, section 8).

## 8. What a check of this interface would show

For step 4.

- Each of the 37 tools the module list gives to `kinds` reaches its record through a unit of `kinds`; no handler
  writes such a record straight through the batch (read from the crates' sources).
- `callpath` asks for the writer's credit exactly once for each batch it commits (counted).
- A write naming a writer the design does not hold is refused before its batch is opened, and the read counter
  shows no read of every contributor.
- A question `checks` asks of a kind leaves the commit number as it was (*checked with build 5, step 6:
  `the_checks_leave_the_commit_number_where_it_was`*), and stays within a number of reads set for it (read
  counter; *checked with build 5, step 11, the owner's word of 2026-12-13: a reference's target, one read; a
  record's kept earlier versions, one read and three for each version kept; how built a component is, three reads
  and two for each capability, file or check linked to it. None asks for a whole type, and each reads the same at
  1,000 and at 10,000 records: `a_question_the_checks_ask_of_a_kind_stays_within_the_reads_set_for_it`*).
- An acknowledgement recorded by a report tool with no approver named, on a person's own machine, is recorded
  with reflow2's note (*checked with build 5, step 6, against reflow2's own replies*); on a design served for
  others where the gateway names nobody, it is refused in reflow2's words (*checked with build 7, which serves
  designs for others*). The two were the other way round until 2026-12-13 (the owner's word).
- No source of `hub` writes a requirement, a decision or another kind's record straight through the batch (read
  from the crate).
- `kinds` uses no code of a session, a connection or a gateway: no such crate, module or type (read from its
  dependencies and its imports). Quoting reflow2's words about the gateway, and reading how a writer was
  established, are not such code.

*Changed on the owner's word of 2026-12-12* (build 4's check sets): the last point said "The sources of `kinds` name
no session, connection or gateway (read from the crate)". As worded it would fail on what is allowed: `kinds`
quotes reflow2's refusal words about the trusted gateway, and its signature rule reads whether the gateway named
the caller, a fact `graph` hands in, not a session. The fourth and fifth points moved to builds 5 and 7 the same
day, since what they check comes with those builds.

## 9. The names in the code

Every name `kinds` makes public, beside the unit it belongs to. A test reads this section and fails when it and
the module's public names differ, either way (`crates/host/tests/public_names.rs`; `kinds` came under it on
2026-12-15). A name that is not here is private to the module. Each name has one path: a name is written by the
unit that defines it, and no unit hands on another's. Changing what `kinds` offers means changing this table in
the same pull request.

A unit's constructor takes its arguments as one type and answers with another, so most rows hold a function, the
type it is handed and the type it answers with. Two units each have a type named `Drawn`: the one among the shared parts holds the sentences a reply says of
links drawn, and the one among the typed links holds what `draw_edges` answers.

| What it belongs to | Names in `kinds` |
|---|---|
| Registering every unit's rules once, while a design is put together ([interface 4](04-a-kinds-rules.md), rule 6), and a unit's refusal (section 4) | `kinds::Refused`, `kinds::register_rules` |
| The unit of a Requirement: `add_requirement`, `set_requirement_status`, `set_requirement_lineage`, and where a failed check routes | `kinds::requirement::AddRequirement`, `kinds::requirement::Added`, `kinds::requirement::LOOP_HINT`, `kinds::requirement::SetRequirementLineage`, `kinds::requirement::SetRequirementStatus`, `kinds::requirement::StatusMoved`, `kinds::requirement::add`, `kinds::requirement::route_to`, `kinds::requirement::set_lineage`, `kinds::requirement::set_status` |
| A Requirement handed to another design and received from one (`send_to_design`, `receive_from_design`) | `kinds::requirement::handoff::Handoff`, `kinds::requirement::handoff::Handoff::as_str`, `kinds::requirement::handoff::ReceiveFromDesign`, `kinds::requirement::handoff::Received`, `kinds::requirement::handoff::SendToDesign`, `kinds::requirement::handoff::Sent`, `kinds::requirement::handoff::receive`, `kinds::requirement::handoff::send` |
| The unit of a Capability: `add_capability`, `set_capability_status`, and the hints its replies end with | `kinds::capability::AddCapability`, `kinds::capability::Added`, `kinds::capability::SetCapabilityStatus`, `kinds::capability::StatusMoved`, `kinds::capability::THREAD_DRAWN_HINT`, `kinds::capability::WIRE_SATISFIES_HINT`, `kinds::capability::add`, `kinds::capability::set_status` |
| The unit of a Component: `add_component` | `kinds::component::AddComponent`, `kinds::component::Added`, `kinds::component::add` |
| The unit of an Interface: `add_interface`, `set_interface_spec` | `kinds::interface::AddInterface`, `kinds::interface::Added`, `kinds::interface::SetInterfaceSpec`, `kinds::interface::add`, `kinds::interface::set_spec` |
| The unit of a Constraint: `add_constraint` | `kinds::constraint::AddConstraint`, `kinds::constraint::Added`, `kinds::constraint::LOOP_HINT`, `kinds::constraint::Target`, `kinds::constraint::add` |
| The unit of a Decision: `add_decision`, `set_decision_status`, `set_quality_target`, sending one on, and whether a status reads discontinued | `kinds::decision::AddDecision`, `kinds::decision::DecisionAdded`, `kinds::decision::SetDecisionStatus`, `kinds::decision::SetQualityTarget`, `kinds::decision::StatusMoved`, `kinds::decision::add`, `kinds::decision::discontinued`, `kinds::decision::landing_hint`, `kinds::decision::send`, `kinds::decision::set_quality_target`, `kinds::decision::set_status` |
| The accepted Decision that acknowledges a finding, as the report tools record it ([interface 6](06-a-check.md), section 4) | `kinds::decision::acknowledge::Acknowledge`, `kinds::decision::acknowledge::record_acknowledgement` |
| The unit of a Question: `ask_question`, `answer_question`, and the question that records a finding was put to someone | `kinds::question::AnswerQuestion`, `kinds::question::AnswerQuestion::named`, `kinds::question::Answered`, `kinds::question::AskQuestion`, `kinds::question::Asked`, `kinds::question::PutForFinding`, `kinds::question::answer`, `kinds::question::ask`, `kinds::question::record_put_for_finding` |
| The unit of a finding: `record_finding` | `kinds::finding::RecordFinding`, `kinds::finding::Recorded`, `kinds::finding::record` |
| The unit of a Verification: `add_verification`, `set_verification_status` | `kinds::verification::AddVerification`, `kinds::verification::Added`, `kinds::verification::SetVerificationStatus`, `kinds::verification::StatusMoved`, `kinds::verification::VerifyTarget`, `kinds::verification::add`, `kinds::verification::set_status` |
| What a comparison with the outside stamps on a Verification and marks on a drift, for `reconcile` ([interface 17](17-the-design-compared-with-what-the-outside-reports.md)) | `kinds::verification::reconciled::mark_drift_resolved`, `kinds::verification::reconciled::stamp_compared` |
| How built a Component is, read from its files and checks, as `checks` and `views` ask it (section 2) | `kinds::artifact::BuildState`, `kinds::artifact::BuiltReading`, `kinds::artifact::ComponentBuild`, `kinds::artifact::ComponentBuild::has_evidence`, `kinds::artifact::ComponentBuild::reading`, `kinds::artifact::ComponentBuild::state`, `kinds::artifact::built_reading`, `kinds::artifact::component_build`, `kinds::artifact::is_built_status` |
| The unit of an Artifact: `add_artifact`, `link_artifact`, `realizes` | `kinds::artifact::register::AddArtifact`, `kinds::artifact::register::Added`, `kinds::artifact::register::InputArg`, `kinds::artifact::register::LINK_LOOP_HINT`, `kinds::artifact::register::LinkArtifact`, `kinds::artifact::register::Linked`, `kinds::artifact::register::Realizes`, `kinds::artifact::register::RecordedInput`, `kinds::artifact::register::add_artifact`, `kinds::artifact::register::link_artifact`, `kinds::artifact::register::realizes` |
| An Artifact's checksums: `set_artifact_checksums`, a checksum's one spelling, and whether two agree | `kinds::artifact::checksums::Accept`, `kinds::artifact::checksums::Accepted`, `kinds::artifact::checksums::Checksums`, `kinds::artifact::checksums::NOT_MEASURED`, `kinds::artifact::checksums::SetChecksums`, `kinds::artifact::checksums::canonical_checksum`, `kinds::artifact::checksums::checksums_agree`, `kinds::artifact::checksums::set_artifact_checksums` |
| A drift between a file and its record, as `reconcile` records it, and a file marked confirmed ([interface 17](17-the-design-compared-with-what-the-outside-reports.md), rule 7) | `kinds::artifact::drift::DependsOn`, `kinds::artifact::drift::DriftEvent`, `kinds::artifact::drift::mark_confirmed`, `kinds::artifact::drift::record_drift_event` |
| The unit of a ChangeEvent: `add_change_event`, `snapshot_before_change`, `pin_at_epoch`, and what a recorded change changed | `kinds::change_event::AddChangeEvent`, `kinds::change_event::Affected`, `kinds::change_event::AnswerArg`, `kinds::change_event::ChangeAdded`, `kinds::change_event::ChangeFile`, `kinds::change_event::Recorded`, `kinds::change_event::SnapshotBeforeChange`, `kinds::change_event::UNDATED`, `kinds::change_event::add_change_event`, `kinds::change_event::changed`, `kinds::change_event::pin_at_epoch`, `kinds::change_event::snapshot_before_change` |
| The unit of a DesignEpoch and of a Release: `add_epoch`, `add_release`, and whether a status reads closed | `kinds::epoch::AddEpoch`, `kinds::epoch::AddRelease`, `kinds::epoch::Written`, `kinds::epoch::add`, `kinds::epoch::add_release`, `kinds::epoch::is_closed_status` |
| `release_includes_all`: a Release's whole manifest in one call | `kinds::epoch::includes_all::Disposition`, `kinds::epoch::includes_all::Entry`, `kinds::epoch::includes_all::IncludesAll`, `kinds::epoch::includes_all::Manifest`, `kinds::epoch::includes_all::Outcome`, `kinds::epoch::includes_all::SnapshotReport`, `kinds::epoch::includes_all::StoredAs`, `kinds::epoch::includes_all::includes_all` |
| How a design starts: `genesis`, the first epoch's id, and `set_closure_criterion` with its five legs | `kinds::project_start::CLOSURE_LEGS`, `kinds::project_start::GENESIS_EPOCH_ID`, `kinds::project_start::Genesis`, `kinds::project_start::SetClosureCriterion`, `kinds::project_start::Started`, `kinds::project_start::genesis`, `kinds::project_start::set_closure_criterion` |
| The typed links: registering their rules, and what a reference to another design's record points at | `kinds::typed_links::DESIGN_NODE_REFERENCE`, `kinds::typed_links::reference_target`, `kinds::typed_links::register` |
| `draw_edges`: many typed links in one call, each run as its own tool, all or nothing | `kinds::typed_links::draw::Drawn`, `kinds::typed_links::draw::Drew`, `kinds::typed_links::draw::Failure`, `kinds::typed_links::draw::Item`, `kinds::typed_links::draw::RUNS`, `kinds::typed_links::draw::draw_edges`, `kinds::typed_links::draw::draw_one` |
| The typed link tools `draw_edges` runs that are not served on their own: each one's arguments and its body | `kinds::typed_links::link_tools::Allocate`, `kinds::typed_links::link_tools::Answers`, `kinds::typed_links::link_tools::CalibratedAgainst`, `kinds::typed_links::link_tools::CompliesWith`, `kinds::typed_links::link_tools::Constrains`, `kinds::typed_links::link_tools::Consumes`, `kinds::typed_links::link_tools::Contains`, `kinds::typed_links::link_tools::Decomposes`, `kinds::typed_links::link_tools::DependsOn`, `kinds::typed_links::link_tools::DeployTo`, `kinds::typed_links::link_tools::Documents`, `kinds::typed_links::link_tools::Imposes`, `kinds::typed_links::link_tools::Invalidates`, `kinds::typed_links::link_tools::Linked`, `kinds::typed_links::link_tools::OperatesIn`, `kinds::typed_links::link_tools::OwnedBy`, `kinds::typed_links::link_tools::PerformedIn`, `kinds::typed_links::link_tools::PinAtEpoch`, `kinds::typed_links::link_tools::Precedes`, `kinds::typed_links::link_tools::Provides`, `kinds::typed_links::link_tools::ReleaseIncludes`, `kinds::typed_links::link_tools::RequireResource`, `kinds::typed_links::link_tools::Satisfies`, `kinds::typed_links::link_tools::ViolatesRule`, `kinds::typed_links::link_tools::allocate`, `kinds::typed_links::link_tools::answers`, `kinds::typed_links::link_tools::calibrated_against`, `kinds::typed_links::link_tools::complies_with`, `kinds::typed_links::link_tools::constrains`, `kinds::typed_links::link_tools::consumes`, `kinds::typed_links::link_tools::contains`, `kinds::typed_links::link_tools::decomposes`, `kinds::typed_links::link_tools::depends_on`, `kinds::typed_links::link_tools::deploy_to`, `kinds::typed_links::link_tools::documents`, `kinds::typed_links::link_tools::imposes`, `kinds::typed_links::link_tools::invalidates`, `kinds::typed_links::link_tools::operates_in`, `kinds::typed_links::link_tools::owned_by`, `kinds::typed_links::link_tools::performed_in`, `kinds::typed_links::link_tools::pin_at_epoch`, `kinds::typed_links::link_tools::precedes`, `kinds::typed_links::link_tools::provides`, `kinds::typed_links::link_tools::release_includes`, `kinds::typed_links::link_tools::require_resource`, `kinds::typed_links::link_tools::satisfies`, `kinds::typed_links::link_tools::violates_rule` |
| `governed_by` and `authored_by` | `kinds::typed_links::govern::AuthoredBy`, `kinds::typed_links::govern::Governed`, `kinds::typed_links::govern::GovernedBy`, `kinds::typed_links::govern::Parks`, `kinds::typed_links::govern::authored_by`, `kinds::typed_links::govern::governed_by` |
| `schedule_for`, and a moment's plan as it stands and as a snapshot holds it | `kinds::typed_links::schedule::Plan`, `kinds::typed_links::schedule::ScheduleFor`, `kinds::typed_links::schedule::live_plan`, `kinds::typed_links::schedule::schedule_for`, `kinds::typed_links::schedule::snapshot_plan` |
| `move_component` and `contain_component`, and the rungs of the containment spine | `kinds::typed_links::spine::ContainComponent`, `kinds::typed_links::spine::DEFAULT_RUNGS`, `kinds::typed_links::spine::MoveComponent`, `kinds::typed_links::spine::Moved`, `kinds::typed_links::spine::contain_component`, `kinds::typed_links::spine::ladder`, `kinds::typed_links::spine::move_component` |
| `part_of_flow` | `kinds::typed_links::flow_step::PartOfFlow`, `kinds::typed_links::flow_step::part_of_flow` |
| `review_relations`, and the relations a review may judge | `kinds::typed_links::review::REVIEW_RELATIONS`, `kinds::typed_links::review::Review`, `kinds::typed_links::review::ReviewLink`, `kinds::typed_links::review::Reviewed`, `kinds::typed_links::review::review` |
| The note a record taking part in a line of reasoning carries when read | `kinds::typed_links::reasoning::NOTE`, `kinds::typed_links::reasoning::note` |
| The rule that a signature is the caller's own, by the name `graph` reports it under | `kinds::typed_links::signature::SIGNATURE_RULE` |
| The definitions `views` and `search` are handed as data when a design is put together, and the table an import settles with ([interface 14](14-derived-results.md); [interface 15](15-text-search.md)) | `kinds::common::definitions::COUPLING_LINKS`, `kinds::common::definitions::LEFT_OUT`, `kinds::common::definitions::OPERATING_TYPES`, `kinds::common::definitions::REVIEW_RELATIONS`, `kinds::common::definitions::network_definition`, `kinds::common::definitions::part_network_definition`, `kinds::common::definitions::search_definitions`, `kinds::common::definitions::settle_definitions`, `kinds::common::definitions::view_definitions` |
| The writer's credit and the writer's check, as `callpath` asks them once for each batch (section 2) | `kinds::common::credit::check_writer`, `kinds::common::credit::credit` |
| The owner's word: which stored values settle intent, who may settle them, and the signature a settling write needs | `kinds::common::owners_word::NOBODYS_NAME`, `kinds::common::owners_word::SETTLING`, `kinds::common::owners_word::SettleWhen`, `kinds::common::owners_word::SettleWhen::settles`, `kinds::common::owners_word::Settling`, `kinds::common::owners_word::Unsigned`, `kinds::common::owners_word::approver_must_exist`, `kinds::common::owners_word::authored_by`, `kinds::common::owners_word::authored_roles`, `kinds::common::owners_word::gate`, `kinds::common::owners_word::newly_settles`, `kinds::common::owners_word::owner_can_settle`, `kinds::common::owners_word::require_contributor`, `kinds::common::owners_word::role_via`, `kinds::common::owners_word::settles_intent`, `kinds::common::owners_word::settling_property`, `kinds::common::owners_word::sign_as_approver` |
| The near-match check before a new record of a kind is made: what was searched, what was kept, and a caller's judgement that two are distinct | `kinds::common::near_match::Checked`, `kinds::common::near_match::JudgedDistinct`, `kinds::common::near_match::Kept`, `kinds::common::near_match::NearMatch`, `kinds::common::near_match::SearchFirst`, `kinds::common::near_match::SearchFirst::speaks`, `kinds::common::near_match::Supersession`, `kinds::common::near_match::judged_distinct`, `kinds::common::near_match::search_first` |
| Keeping a revised record's earlier content, and reading the kept versions back | `kinds::common::keep_prior::Coverage`, `kinds::common::keep_prior::ReplacedField`, `kinds::common::keep_prior::Revision`, `kinds::common::keep_prior::Revision::edge_aware`, `kinds::common::keep_prior::ShortenedField`, `kinds::common::keep_prior::preserve_prior`, `kinds::common::keep_prior::revision_of`, `kinds::common::keep_prior::snapshots_of` |
| A record's fields: one required to create it, a record not found, and revising or creating | `kinds::common::fields::Required`, `kinds::common::fields::Required::get`, `kinds::common::fields::not_found`, `kinds::common::fields::revise_or_create`, `kinds::common::fields::source_note` |
| The type of the record an id names, when a call leaves it out | `kinds::common::resolve::Unresolved`, `kinds::common::resolve::first_type_holding`, `kinds::common::resolve::resolve`, `kinds::common::resolve::type_named_by_prefix` |
| A reply's sentences for the links a call drew and the ones already there | `kinds::common::drawn::Drawn`, `kinds::common::drawn::Drawn::classify`, `kinds::common::drawn::Drawn::drew`, `kinds::common::drawn::Drawn::extend`, `kinds::common::drawn::Drawn::found`, `kinds::common::drawn::Drawn::is_empty`, `kinds::common::drawn::sentence` |
| A bulk write's words: an item that failed, and the refusal that names every one | `kinds::common::bulk::Failure`, `kinds::common::bulk::checked_note`, `kinds::common::bulk::rejected_words` |
| Prose a status move may have left behind, as a reply and a check read it | `kinds::common::prose::AbsorbedMarkup`, `kinds::common::prose::EXCERPT_CHARS`, `kinds::common::prose::NameStillReadsOpen`, `kinds::common::prose::OpenProse`, `kinds::common::prose::ProseCurrency`, `kinds::common::prose::SettledQuestionProse`, `kinds::common::prose::absorbed_markup`, `kinds::common::prose::name_leads_with_open`, `kinds::common::prose::name_still_reads_open`, `kinds::common::prose::prose_currency` |
| How old a record's claim is, and what overturned it | `kinds::common::claim_age::claim_age` |
