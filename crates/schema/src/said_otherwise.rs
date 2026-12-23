//! Where a description of the schema's names a tool or a skill of reflow2 0.105.0's that flo2-core does not keep, or
//! says a reading is worked out that flo2-core does not work out, flo2-core's words (interface 10, rule 7 and
//! section 8; since 2026-12-22). They are put in when the files are read, so the files stay as copied.
//!
//! What is not kept of a line of reasoning is its evaluation ([the reasoning
//! rules](../../../docs/reasoning-rules.md), section 5), the proof-search map with it: what a word means to a reader
//! stays, and what a reply was to say of it is left out.

use std::collections::BTreeMap;

use crate::{AlsoCalled, LoadError, Schema, TypeCode, load};

/// One edit: every place the words stand, reflow2's words, and flo2-core's. A place is `Type, its own words`,
/// `Type.property` for a property's, `Type, called term` for what a field's word means, and `LINK, read as value` for
/// the note on what a value makes of a link, `LINK, split by property` for the note on what the property's values divide.
type Edit = (&'static [&'static str], &'static str, &'static str);

/// Every edit, in the order they are made. reflow2's words stand once in each place an edit names and in no other,
/// which this module's tests hold, so an edit says every place it is made and one that finds nothing fails.
const SAID_OTHERWISE: &[Edit] = &[
    // Skills flo2-core does not serve.
    (
        &["Artifact.refuter"],
        "a small case where its bound fails (work-a-proof-hole).",
        "a small case where its bound fails.",
    ),
    (
        &["Capability.status"],
        "The retire-from-design skill (/retire-from-design) walks it, and asks the question that decides it: was \
         this ever true?",
        "The question that decides it: was this ever true?",
    ),
    (
        &["ChangeEvent.rationale_basis"],
        "the `why` skill's interview of a system's designer",
        "an interview of a system's designer",
    ),
    (
        &["OWNED_BY, its own words"],
        "by its own description, the parallel-work skill says release at checkout, and on a",
        "by its own description, and on a",
    ),
    // The project, its parts and its files: tools flo2-core does not keep, and the kept way where there is one.
    (
        &["Project.decomposition_levels"],
        "hierarchy_issues ranks by POSITION here",
        "detect_gaps ranks by POSITION here",
    ),
    (
        &["Component.level"],
        "REPORTED by hierarchy_issues as",
        "REPORTED by detect_gaps as",
    ),
    (
        &["Project.mode"],
        "flexible = apply_heal applies structural repairs; rigid = it proposes them and stops, so a human decides. \
         That one gate is ALL this currently changes —",
        "flexible = an agent may make structural repairs; rigid = it proposes them and stops, so a human decides. \
         That is the agent's to keep, for no tool here repairs a design —",
    ),
    (
        &["Project.mode"],
        "Set it with set_project_mode;",
        "Set it with genesis, or later with create_node;",
    ),
    (
        &["Project.closure_threshold"],
        " while the design does not close, and the release report says so.",
        " while the design does not close.",
    ),
    (
        &[
            "Requirement.aliases",
            "Capability.aliases",
            "Flow.aliases",
            "Component.aliases",
            "Interface.aliases",
        ],
        "ADDITIVE: record_alias merges, so learning a second word for a thing never costs the first.",
        "ADDITIVE: create_node replaces the list, so send the words already there with the new one, and learning a \
         second word for a thing never costs the first.",
    ),
    (
        &["Requirement.designation"],
        "Read by `export_surface`, which withholds every `internal` requirement and carries every `published` one, \
         so a promise travels with the boundary it constrains and every existing drift and reconcile check applies \
         to it unchanged.",
        "Read by `detect_gaps`, which reports published boundaries with no `published` requirement.",
    ),
    (
        &["Interface.designation"],
        ", so pair_designs counts and names every internal boundary rather than letting an unlabelled design \
         report a clean seam.",
        ".",
    ),
    (
        &["Interface.designation"],
        "req:modularity-computed) and by pairing.",
        "req:modularity-computed) and by detect_gaps, for a boundary with one side only.",
    ),
    (
        &["Interface.medium"],
        "Read by seam checking and by boundary pairing, where a wrong value is worse than an absent one:",
        "A wrong value is worse than an absent one:",
    ),
    (
        &["Interface.units"],
        "the seam check compares them quantity by quantity and reports a disagreement or a side that is silent.",
        "the two must agree quantity by quantity.",
    ),
    (
        &["Flow.flow_type"],
        ", and flow_report reads the flow back as instructions — each step's parts, joins, who performs it (an \
         Actor INTERACTS_WITH it, `interaction: performs`), its checks (VERIFIES) and its limits (CONSTRAINS), and \
         what is missing from them: a step that names no part and no join, one nobody performs, one nothing \
         checks, and a join between two of the flow's parts that no step closes. Every other type reads as it \
         always did.",
        ", with who performs it (an Actor INTERACTS_WITH it, `interaction: performs`), its checks (VERIFIES) and \
         its limits (CONSTRAINS).",
    ),
    (
        &["INTERACTS_WITH, read as performs"],
        "flow_report reads it as who performs a step of an assembly flow",
        "It says who performs a step of an assembly flow",
    ),
    (
        &["INTERACTS_WITH.interaction"],
        "flow_report names them as who performs each step of an assembly flow.",
        "who performs each step of an assembly flow.",
    ),
    (
        &["DriftEvent, its own words"],
        "(reconcile_artifacts, reconcile_deployment)",
        "(reconcile_artifacts, reconcile_verification)",
    ),
    (
        &["DesignEpoch.status"],
        "and set_epoch_status `planned` reopens it",
        "and add_epoch with `planned` reopens it",
    ),
    (
        &["DesignEpoch.close_reason"],
        "(set_epoch_status `planned`)",
        "(add_epoch with `planned`)",
    ),
    (
        &["DimensionAssessment, its own words"],
        " accumulate; `find_blind_spots` surfaces nodes with too few axes covered.",
        " accumulate.",
    ),
    (
        &["DUPLICATES, read as asserted"],
        "the only basis on which apply_heal merges them.",
        "the only basis on which they may be merged.",
    ),
    (
        &["DUPLICATES.basis"],
        "and therefore whether HEAL may merge them.",
        "and therefore whether they may be merged (no tool here merges).",
    ),
    (
        &["DUPLICATES.basis"],
        "which is the ONLY basis on which apply_heal will delete a node",
        "which is the ONLY basis on which either may be deleted",
    ),
    (
        &["EQUIVALENT_TO, its own words"],
        "offers them for a merge (propose_heal and apply_heal refuse it, as for COMPLEMENTS).",
        "offers them for a merge.",
    ),
    // Questions and who said what.
    (
        &["Question.question"],
        "`withdraw_question` is for the second.",
        "`status: withdrawn` (create_node) is for the second.",
    ),
    (
        &["Question.asked_of"],
        "Written by gap_to_prompt / gaps_to_prompts (`asked_of`)",
        "Written by gap_to_prompt (`asked_of`)",
    ),
    (
        &["Question.batch"],
        "(`batch` on gaps_to_prompts / gap_to_prompt)",
        "(`batch` on gap_to_prompt)",
    ),
    (
        &["ASKS_ABOUT, its own words"],
        "(`evidence` on gap_to_prompt / gaps_to_prompts:",
        "(`evidence` on gap_to_prompt:",
    ),
    (
        &["AUTHORED_BY.roles"],
        "from a compare_designs-built PR body",
        "from a PR body",
    ),
    (
        &["ACTS_FOR.route"],
        "(the session's writes_for declaration)",
        "(the session's own declaration)",
    ),
    // Budgets: `closure_report` and `detect_gaps` judge one, and nothing lists its undated or older parts.
    (
        &["Constraint.unit"],
        "budget_report adds a CONSTRAINS `contribution` to the total only when its `unit` matches this one, \
         reports a mismatch or a silent side, and the unit sweep",
        "closure_report leaves a CONSTRAINS `contribution` in another `unit` out of the total and counts it, and \
         the unit sweep",
    ),
    (
        &["Constraint.direction"],
        "budget_report reads it ungated and never exceeded",
        "closure_report never reads it as exceeded",
    ),
    (
        &["Constraint.composition"],
        "the rollup budget_report's verdict reads",
        "the rollup closure_report's verdict reads",
    ),
    (
        &["Constraint.composition"],
        "the verdict reads the sum as it always has, and the report names any path total it did not read.",
        "the verdict reads the sum as it always has.",
    ),
    (
        &["Constraint.margin"],
        "Read by closure_report's budgets leg; budget_report's verdict is against the bare limit.",
        "Read by closure_report's budgets leg.",
    ),
    (
        &["CONSTRAINS.unit"],
        "is reported by budget_report and left out of the total",
        "is counted by closure_report and left out of the total",
    ),
    (
        &["CONSTRAINS.basis"],
        "budget_report still reads an absent basis",
        "detect_gaps still reads an absent basis",
    ),
    (
        &["CONSTRAINS.measured_at"],
        "UNSTATED IS REPORTED, NEVER GUESSED: budget_report counts a `measured` contribution with no date as \
         undated rather than treating it as fresh,",
        "UNSTATED IS NEVER GUESSED: a `measured` contribution with no date is undated, not fresh,",
    ),
    (
        &["CONSTRAINS.source"],
        "and budget_report names it in `unsourced`.",
        "and detect_gaps names it (`quantity_without_source`).",
    ),
    // What a statement is: how it reads in a line of reasoning is not worked out.
    (
        &["Requirement.taken_as_given", "Constraint.taken_as_given"],
        " reads as a STATED FOUNDATION, never as an uncited premise, in reasoning_report, loop_status and \
         detect_gaps (req:",
        " is a STATED FOUNDATION, never an uncited premise (req:",
    ),
    (
        &["Requirement.taken_as_given", "Constraint.taken_as_given"],
        "whether the node holds: its truth is computed exactly as before.",
        "whether the node holds.",
    ),
    (
        &["Requirement.statement_kind", "Constraint.statement_kind"],
        "Read in reasoning_report and as `statement_reading` on get_node; it changes no truth by itself except \
         that a definition or axiom is taken as given, a cited result holds as cited, and a falsum is false.",
        "What a kind READS as, all through this description, is what the word means to whoever reads the line, and \
         no reply works it out: flo2-core stores a line of reasoning and does not evaluate it.",
    ),
    (
        &["Requirement.statement_kind", "Constraint.statement_kind"],
        " reads CONDITIONAL on it (`rests_on_bridges`),",
        " reads CONDITIONAL on it,",
    ),
    (
        &["Requirement.statement_kind", "Constraint.statement_kind"],
        "reasoning_report lists it under `bridges`, apart from cited theorems, definitions and uncited premises; \
         and a what-if that drops it leaves the formal statement standing while the claim it carried goes \
         unsupported (`bridges_lost`)).",
        "it stands apart from cited theorems, definitions and uncited premises; and without it the formal \
         statement still stands while the claim it carried goes unsupported).",
    ),
    (
        &["Requirement.statement_kind"],
        "(add_inference refuses it)",
        "(a link that would make it one is refused)",
    ),
    (
        &["Requirement.statement_kind"],
        " reasoning_report reads it in full under the claim it was a route to (`failed_routes`) and counts it in \
         the report's `failed_routes`; search_design finds it",
        " search_design finds it",
    ),
    (
        &["Requirement.confidence", "Constraint.confidence"],
        ", read back in reasoning_report and on get_node; it changes no truth, which stays what the judgement's \
         steps compute.",
        ", read back on get_node; it changes no truth.",
    ),
    (
        &["Requirement.silent_on", "Constraint.silent_on"],
        "(reasoning_report `silent_on`)",
        "(get_node)",
    ),
    (
        &["Requirement.same_formula_as", "Constraint.same_formula_as"],
        "each occurrence names the first, and the read-back groups them as one formula (reasoning_report \
         `formulas`).",
        "each occurrence names the first.",
    ),
    (
        &["Requirement.variables", "Constraint.variables"],
        " Read by the generalization check beside `fixes` and shown on a step that generalizes over one. Written",
        " Written",
    ),
    (
        &[
            "Requirement.claimed_by",
            "Constraint.claimed_by",
            "Inference.claimed_by",
        ],
        "never `unproven` or `open`; a what-if that drops the claimant's argument reads it `open` again. It \
         changes no truth: a claim is never read as shown.",
        "never `unproven` or `open`. It changes no truth: a claim is never read as shown. No reply works that out: \
         flo2-core stores a line of reasoning and does not evaluate it.",
    ),
    (
        &["Requirement.route_to"],
        "reasoning_report reads the route in full under that claim (`failed_routes`), and nothing about the \
         claim's own reading moves:",
        "Nothing about the claim's own reading moves:",
    ),
    (
        &["Requirement.route_to"],
        "THE ROUTE NAMES NO CLAIM, and the read-back says so.",
        "THE ROUTE NAMES NO CLAIM.",
    ),
    (
        &["Requirement.fails_at"],
        "NOBODY SAID, and the route is counted as not naming its step.",
        "NOBODY SAID.",
    ),
    (
        &["Requirement.fails_because"],
        "NOBODY SAID, and the route is counted as not naming its reason.",
        "NOBODY SAID.",
    ),
    (
        &["Requirement.would_hold_if"],
        " Read back with the route, under its claim. IT CHANGES",
        " IT CHANGES",
    ),
    (
        &["Requirement.would_hold_if"],
        "NOBODY SAID, and the route is never counted as missing it.",
        "NOBODY SAID.",
    ),
    (
        &["Requirement.route_rests_on"],
        "Read back with each one's name, so a reader sees",
        "Kept so a reader sees",
    ),
    (
        &["Requirement, called theorem"],
        " (`confirmed_how` is `person` or `checker`), computed by `proof_status` on the conclusion (",
        " (`confirmed_how` is `person` or `checker`) (",
    ),
    (
        &["SATISFIES.argued_by", "DEPENDS_ON.argued_by"],
        ", and the claim's computed truth is read BESIDE the edge (get_node's edges listing, `argument`; \
         reasoning_report's `argues_for`), so breaking the claim in a change walk names this edge (propagate_from \
         `arguments_lost`). It changes nothing",
        ". It changes nothing",
    ),
    (
        &["SATISFIES.argued_by", "DEPENDS_ON.argued_by"],
        " A claim whose premise is the target's delivery computed along this same edge reads `circular`. Written \
         by `satisfies` / `depends_on` `argued_by`, or create_edge.",
        " Written by `argued_by` on a `satisfies` / `depends_on` item of draw_edges, or create_edge.",
    ),
    // A proof hole and its routes: the search map is not carried.
    (
        &["Decision.hole"],
        " Read by reasoning_report's search map, which places the hole's routes and failed routes under it. A \
         PROPERTY",
        " A PROPERTY",
    ),
    (
        &["Decision.hole"],
        "ABSENT MEANS NOBODY SAID; the map then reads the claim from the hole's own failed routes (`route_to`), \
         and says so.",
        "ABSENT MEANS NOBODY SAID.",
    ),
    (
        &["Decision.serves"],
        "The search map nests the hole under that claim's own hole,",
        "The hole stands under that claim's own hole,",
    ),
    (
        &["Decision.closing_it"],
        "reasoning_report's search map reads it along the path from the hole to the target and says whether \
         closing the hole could close the target: `yes` only when every link closes or restates, `no` when any \
         narrows, `unsaid` otherwise.",
        "Read it along the path from the hole to the target: closing the hole could close the target only when \
         every link closes or restates, and not when any narrows.",
    ),
    (
        &["Decision.status"],
        " is not a defect, and its own truth reads unknown, never guessed.",
        " is not a defect.",
    ),
    (
        &["GOVERNED_BY.ruling"],
        "reasoning_report reads it as the held reading and the other governed routes as rivals.",
        "the other governed routes are its rivals.",
    ),
    (
        &["Artifact.refuter"],
        "REGISTERED UNDER A PROOF HOLE (register_alternative):",
        "REGISTERED UNDER A PROOF HOLE (add_artifact, GOVERNED_BY the hole's Decision):",
    ),
    (
        &["Artifact.refuter"],
        " The search map shows it beside the open route in one line. Searched. Written by register_alternative's \
         or add_artifact's `refuter`. ABSENT MEANS NOBODY SAID, and the map reads the open route's refuter as \
         unsaid.",
        " Searched. Written by add_artifact's `refuter`. ABSENT MEANS NOBODY SAID.",
    ),
    (
        &["Artifact.waiting"],
        " The search map lists it as waiting, ranks it by its promise, and lists its hole among the forks with an \
         untried branch. To work it",
        " To work it",
    ),
    (
        &["Artifact.waiting"],
        "Written by register_alternative's or add_artifact's `waiting`.",
        "Written by add_artifact's `waiting`.",
    ),
    (
        &["Artifact.promise"],
        " Read by the search map beside the branch. Searched. Written by register_alternative's or add_artifact's \
         `promise`.",
        " Searched. Written by add_artifact's `promise`.",
    ),
    (
        &["Artifact.promise_rank"],
        " The search map orders the untried branches anywhere on the chart by what closing them could do to the \
         target first (closes, then restates, then unsaid, then narrows), then by this rank, then by the higher \
         fork, and shows the top branches of each fork with their rank. Written by register_alternative's or \
         add_artifact's `promise_rank`;",
        " Written by add_artifact's `promise_rank`;",
    ),
    (
        &["Artifact.promise_rank"],
        "ABSENT MEANS UNRANKED, listed after the ranked branches of its class.",
        "ABSENT MEANS UNRANKED.",
    ),
    (
        &["Artifact.not_read"],
        "takes no claim off uncited_premises, what rests on that claim reads uncited, and a checksum on it pins \
         nothing. The Navier–Stokes map's two NOT READ artifacts took claims off uncited_premises until this \
         existed.",
        "leaves the claim uncited, and a checksum on it pins nothing.",
    ),
    // Checks: a kept record is read, a statistical test is not.
    (
        &["Verification.computed"],
        "As a premise of an Inference, a `passing` computed check reads `holds` only while it names a record:",
        "In loop_status a `passing` computed check counts as a result that came back only while it names a record:",
    ),
    (
        &["Verification.computed"],
        ", with no open drift on it, and that states the result (`outcome` on the PRODUCES edge, else the check's \
         `findings`). With no such record it reads `asserted`, so the premise is `unknown`.",
        ", with no open drift on it. With no such record it is somebody's word.",
    ),
    (
        &["Verification.hypothesis_test"],
        "Written by add_verification's `hypothesis_block`, which checks the block's shape and refuses one it \
         cannot read. Read, never re-computed",
        "Kept as it came, never re-computed",
    ),
    (
        &["Verification.hypothesis_test"],
        "a check carrying it is computed, so as a premise it counts only through its kept record, and then a test \
         that rejects H0 reads SUPPORTED AT α",
        "a test that rejects H0 is SUPPORTED AT α",
    ),
    (
        &["Verification.hypothesis_test"],
        "evidence and never `holds`, `shown` or `proven`, and one that does not reads NOT REJECTED AT α",
        "evidence and never `holds`, `shown` or `proven`, and one that does not is NOT REJECTED AT α",
    ),
    (
        &["Verification.criteria_at_data"],
        "FIRST attached its data (add_verification with `hypothesis_block`), as JSON",
        "FIRST attached its data, as JSON",
    ),
    (
        &["Verification.criteria_at_data"],
        "Written by add_verification itself, never passed by a caller; a later attachment keeps the first lock.",
        "No tool here takes the lock: it comes in with a design.",
    ),
    // A step of reasoning: stored, and not evaluated.
    (
        &["Inference, its own words"],
        "reflow2 CHECKS THE FORM, NEVER THE CONTENT: from each premise's computed truth (a requirement delivered \
         or met, a check passing, a decision accepted and live, a constraint not violated, another step's verdict; \
         a type with none of these is unknown, never guessed) it computes whether the rule holds, and reports a \
         conclusion whose claimed status is past what the step supports. Whether the rule was applied correctly to \
         what the statements SAY — whether Q really is what P → Q gives from P — is not checked here, and a false \
         premise passes the check. Written with add_inference.",
        "flo2-core stores a line of reasoning and does not evaluate it: whether the rule holds, and whether Q \
         really is what P → Q gives from P, is for whoever reads the step. Written with create_node, its links \
         with create_edge.",
    ),
    (
        &["Inference.name"],
        "Optional: add_inference composes one from the rule and the conclusion when none is given.",
        "Optional.",
    ),
    (
        &["Inference.rule"],
        "as a combination reflow2 checks over each premise's computed truth — holds, fails or unknown, evaluated \
         three-valued:",
        "as a combination of them, stored and not evaluated here:",
    ),
    (
        &["Inference.rule"],
        "A NAMED RULE IS CHECKED BY ITS COMBINATION:",
        "A NAMED RULE IS WRITTEN AS ITS COMBINATION:",
    ),
    (
        &["Inference.k"],
        "Required with that rule and refused with any other; 1 ≤ k ≤ the number of premises, checked when the step \
         is written with its premises (add_inference). A step whose premises were later removed below k reads \
         `unknown` and says why, never `holds`.",
        "1 ≤ k ≤ the number of premises. Nothing here checks it.",
    ),
    (
        &["Inference.discharges"],
        "no longer rests on the assumption: its truth, its foundations and the what-if read without it, and \
         reasoning_report shows it \"assumed, discharged by\" this step. An assumption that no step discharges is \
         reported (the `reasoning_not_as_stated` gap). Written by add_inference's `discharges`, refused unless the \
         step really rests on it as an assumption.",
        "no longer rests on the assumption. Nothing here checks that the step rests on it as one, or reports an \
         assumption no step discharges.",
    ),
    (
        &["Inference.generalizes_over"],
        "made checkable (Anthony's choice, 2026-10-17: declared and checked). reflow2 checks that NO premise",
        "declared (Anthony's choice, 2026-10-17). The step holds only when NO premise",
    ),
    (
        &["Inference.generalizes_over"],
        "A violation makes the step NOT HOLD — its verdict reads `unknown` with the reason, so its conclusion \
         reads unsupported, never refuted. A STRUCTURAL check, not a logic: a variable is the same variable \
         wherever the same name is used, and what the statements say is never read. Written by add_inference's \
         `generalizes_over`.",
        "A violation makes the step NOT HOLD, so its conclusion is unsupported, never refuted. Nothing here checks \
         it. A variable is the same variable wherever the same name is used.",
    ),
    (
        &["Inference.independent_of"],
        "reflow2 CHECKS THE STATEMENT: the two lines may share",
        "The two lines may share",
    ),
    (
        &["Inference.independent_of"],
        "A statement the structure does not bear out is reported (the `reasoning_not_as_stated` gap) and read on \
         the step's `independence`. Written by add_inference's `independent_of`.",
        "Nothing here checks it.",
    ),
    (
        &["Inference.independent_except"],
        " does not count against the statement. Written by add_inference's `independent_except`.",
        " does not count against the statement.",
    ),
    (
        &["Inference.cases"],
        "each must be assumed beneath it (add_inference refuses one that is not).",
        "each must be assumed beneath it.",
    ),
    (
        &["Inference.cases"],
        "without it the step does not hold and reads why. Written by add_inference's `cases`.",
        "without it the step does not hold. Nothing here checks it.",
    ),
    (
        &["Inference.cases_exhaustive"],
        "and it is read through that record's own computed truth —",
        "and it is as good as that record —",
    ),
    (
        &["Inference.cases_exhaustive"],
        "add_inference draws it as a premise of the step, so losing it reaches the step in a change walk. The step \
         reads `cases.declared` and the record's truth; while it does not hold,",
        "Draw it as a premise of the step too (PREMISE_OF), so losing it reaches the step in a change walk. While \
         it does not hold,",
    ),
    (
        &["Inference.cases_exhaustive"],
        "Written by add_inference's `cases_exhaustive`, refused unless it names a node of the design.",
        "Refused unless it names a node of the design.",
    ),
    (
        &["Inference.rule_node"],
        "and it holds only while its rule node holds too, so a what-if on the rule reaches every step that uses \
         it, while the rule is never listed as an uncited premise or among what a claim rests on. Written by \
         add_inference's `rule_node`.",
        "and it holds only while its rule node holds too.",
    ),
    (
        &["Inference.establishes"],
        "Read back on the step and on its conclusion; it changes no truth. Written by add_inference's \
         `establishes`.",
        "Read back on the step; it changes no truth.",
    ),
    (
        &["Inference.conclusion_form"],
        "the two directions). A what-if then reads which PART still stands when the whole loses its support. \
         Written by add_inference's `conclusion_form`.",
        "the two directions).",
    ),
    (
        &["PREMISE_OF.role"],
        "one of the grounds the step combines, read by its computed truth.",
        "one of the grounds the step combines.",
    ),
    (
        &["PREMISE_OF.role"],
        " Written by add_inference's `assumed`. NO DEFAULT",
        " NO DEFAULT",
    ),
    (
        &["PREMISE_OF.uses"],
        " Written by add_inference when its `premises` name one id more than once. ABSENT",
        " ABSENT",
    ),
    (
        &["PREMISE_OF.reads_as"],
        "Written by add_inference's `as_intent` and `as_delivery`.",
        "No reply works any of this out: flo2-core stores a line of reasoning and does not evaluate it.",
    ),
    (
        &["PREMISE_OF.held_as"],
        "left undischarged it is a `reasoning_not_as_stated` gap.",
        "left undischarged, the argument is not finished.",
    ),
    (
        &["PREMISE_OF.held_as"],
        "is never discharged by design: loop_status counts it under `assumptions_held_on_purpose`, never as NOT AS \
         STATED, and what rests on it still reads conditional on it.",
        "is never discharged by design, and what rests on it is still conditional on it.",
    ),
    (
        &["PREMISE_OF.held_as"],
        "Written by add_inference's `held_as`; refused as `principle` or `model` for a statement of kind \
         `hypothesis`, which is a supposition by its kind.",
        "A statement of kind `hypothesis` is a supposition by its kind.",
    ),
    (
        &["PREMISE_OF, called premise"],
        " Written with add_inference's `premises`. Under",
        " Under",
    ),
    (
        &["Inference, called inference step"],
        "reflow2 checks the FORM, whether the premises' computed truth gives the conclusion by that rule, and \
         never whether the statements really entail it.",
        "Whether the conclusion follows is not worked out here.",
    ),
    (
        &["Inference, called proof step"],
        "That the conclusion follows by form is computed; who confirmed it",
        "Who confirmed it",
    ),
    (
        &["Inference, called inference rule"],
        "and the combination it does check in `rule`",
        "and the combination in `rule`",
    ),
    (
        &["Inference, called rule of inference"],
        "and the combination reflow2 does check in `rule`",
        "and the combination in `rule`",
    ),
    (
        &["Inference, called follows from"],
        "reflow2 computes whether Q follows by that rule from the premises' computed truth, never whether P really \
         entails Q.",
        "Whether Q follows is not worked out here.",
    ),
    (
        &["Inference, called modus ponens"],
        "reflow2 checks that both premises hold, never that Q is what the implication gives.",
        "Whether both premises hold is not worked out here.",
    ),
    (
        &[
            "Inference, called proof by induction",
            "Inference, called proof by contradiction",
        ],
        "(add_inference's `assumed`)",
        "(`role: assumed`)",
    ),
    (
        &["CONTRADICTS, called counterexample"],
        "makes the target's computed truth `fails`, so every inference step resting on it is reported broken \
         (req:a-design-can-be-a-proof); one not yet established leaves the target `unknown`, contested;",
        "makes the target false, and with it every inference step resting on it (req:a-design-can-be-a-proof); one \
         not yet established leaves the target contested;",
    ),
    (
        &["CONTRADICTS, called refutes"],
        "When A holds, B's computed truth is `fails` and every step resting on B is reported broken; while A is \
         not yet established, B reads `unknown` (contested);",
        "When A holds, B is false and every step resting on B is broken; while A is not yet established, B is \
         contested;",
    ),
    (
        &["EQUIVALENT_TO, its own words"],
        " only restates the gap it would close, and reads `circular` (",
        " only restates the gap it would close (",
    ),
    (
        &["EQUIVALENT_TO.by"],
        "The equivalence reads by that record's computed truth — `cited`, `cited_unverified` (it holds only if the \
         citation says what it is recalled to say), shown or proven — beside the edge.",
        "The equivalence is as good as that record: cited, cited and unverified (it holds only if the citation \
         says what it is recalled to say), shown or proven.",
    ),
    (
        &["EQUIVALENT_TO.by"],
        "and the equivalence reads as asserted.",
        "and the equivalence is only asserted.",
    ),
    // A link that does not say how much it covers (the owner's word of 2026-12-23: a part is never read as the whole).
    (
        &["SATISFIES, split by coverage"],
        "Unset reads as `full`: the reading above, which counts toward delivery.",
        "`full` is the reading above, which counts toward delivery. Unset says nothing of how much is met: the \
         requirement reads as not said, not counted as delivery until somebody says.",
    ),
];

/// Where a description calls the program reflow2, meaning the program the reader is talking to, flo2-core's own name,
/// each edit made after [`SAID_OTHERWISE`] and read as one there. The two sides differ in the name and in nothing else.
/// A sentence about reflow2 itself keeps the name: what was measured on its own design, and what it works out that
/// flo2-core does not (the owner's word of 2026-12-22, done on 2026-12-23; interface 10, section 8).
const OWN_NAME: &[Edit] = &[
    (
        &[
            "Requirement.aliases",
            "Capability.aliases",
            "Flow.aliases",
            "Component.aliases",
            "Interface.aliases",
        ],
        "the domain nouns that mean this node. reflow2's vocabulary",
        "the domain nouns that mean this node. flo2-core's vocabulary",
    ),
    (
        &["Project.decomposition_levels"],
        "is not answered here and reflow2 does not judge it",
        "is not answered here and flo2-core does not judge it",
    ),
    (
        &[
            "Requirement.source_reliability",
            "Constraint.source_reliability",
        ],
        "A grade the owner gives; reflow2 reads it back",
        "A grade the owner gives; flo2-core reads it back",
    ),
    (
        &["TemporalFact.confidence"],
        "NEVER COMPUTED BY REFLOW2",
        "NEVER COMPUTED BY FLO2-CORE",
    ),
    (
        &["Inference.warrant"],
        "a person can challenge. reflow2 records it",
        "a person can challenge. flo2-core records it",
    ),
    (
        &["Inference.cases_exhaustive"],
        "reflow2 never judges exhaustiveness",
        "flo2-core never judges exhaustiveness",
    ),
    (
        &[
            "Inference, called inference rule",
            "Inference, called rule of inference",
        ],
        "a label reflow2 never checks",
        "a label flo2-core never checks",
    ),
    (
        &["EnvironmentRule.checker"],
        "can re-run. reflow2 opens no file",
        "can re-run. flo2-core opens no file",
    ),
    (
        &["Verification.findings"],
        "NOT VALIDATED AND NOT PARSED — reflow2 records",
        "NOT VALIDATED AND NOT PARSED — flo2-core records",
    ),
    (
        &["GOVERNED_BY.ruling"],
        "(dec:report-dont-judge): reflow2 reads a ruling",
        "(dec:report-dont-judge): flo2-core reads a ruling",
    ),
    (
        &["ReadinessAssessment.assessed_at"],
        "this level was observed. reflow2 takes no clock",
        "this level was observed. flo2-core takes no clock",
    ),
    (
        &["Artifact, called reference"],
        "Not reflow2's cross-design reference",
        "Not flo2-core's cross-design reference",
    ),
    (
        &["REALIZES.conformance"],
        "REFLOW2 NEVER COMPUTES THIS",
        "FLO2-CORE NEVER COMPUTES THIS",
    ),
    (
        &["ANNOTATES, its own words"],
        "The reflow2 analog of",
        "The flo2-core analog of",
    ),
];

/// Every text of `schema` an edit may change, by its place.
fn texts(schema: &mut Schema) -> BTreeMap<String, &mut String> {
    fn called<'a>(
        name: &str,
        terms: &'a mut AlsoCalled,
        out: &mut BTreeMap<String, &'a mut String>,
    ) {
        for term in terms.values_mut().flatten() {
            out.insert(format!("{name}, called {}", term.term), &mut term.means);
        }
    }
    let mut out = BTreeMap::new();
    for (name, record) in &mut schema.record_types {
        for (property, def) in &mut record.properties {
            if let Some(words) = &mut def.description {
                out.insert(format!("{name}.{property}"), words);
            }
        }
        called(name, &mut record.also_called, &mut out);
        if let Some(words) = &mut record.hint {
            out.insert(format!("{name}, its own words"), words);
        }
    }
    for (name, link) in &mut schema.link_types {
        for (property, def) in &mut link.properties {
            if let Some(words) = &mut def.description {
                out.insert(format!("{name}.{property}"), words);
            }
        }
        called(name, &mut link.also_called, &mut out);
        for split in link.reading.iter_mut().flat_map(|r| &mut r.splits) {
            if let Some(words) = &mut split.note {
                out.insert(format!("{name}, split by {}", split.property), words);
            }
            for (value, reading) in &mut split.values {
                if let Some(words) = &mut reading.note {
                    out.insert(format!("{name}, read as {value}"), words);
                }
            }
        }
        if let Some(words) = &mut link.hint {
            out.insert(format!("{name}, its own words"), words);
        }
    }
    out
}

/// The descriptions of `schema` with [`SAID_OTHERWISE`] and then [`OWN_NAME`] said as flo2-core says them. A place
/// `schema` does not hold is passed over: a test's own small files declare none.
pub(crate) fn say_otherwise(schema: &mut Schema) {
    let mut texts = texts(schema);
    for (places, reflow2s, ours) in SAID_OTHERWISE.iter().chain(OWN_NAME) {
        for place in *places {
            if let Some(words) = texts.get_mut(*place) {
                **words = words.replace(reflow2s, ours);
            }
        }
    }
}

/// Each description flo2-core says otherwise, whole, with reflow2 0.105.0's own words for it: what a comparison with a
/// reply of reflow2's reads flo2-core's words back with. Two places in the same words are one entry; one
/// that ends in a line break is there without it too, as [`Schema::describe`] gives a type's own words.
///
/// # Errors
///
/// As [`crate::try_the_schema`], if the built-in files do not make a schema.
pub fn reflow2s_words() -> Result<BTreeMap<String, String>, LoadError> {
    let (_, files) = load::VERSIONS.last().copied().unwrap_or_default();
    let mut theirs = load::read(files, TypeCode::of_name)?;
    let mut ours = theirs.clone();
    say_otherwise(&mut ours);
    let theirs = texts(&mut theirs);
    Ok(texts(&mut ours)
        .into_iter()
        .filter(|(place, words)| *theirs[place] != **words)
        .flat_map(|(place, words)| {
            let (ours, theirs) = (words.as_str(), theirs[&place].as_str());
            [(ours, theirs), (ours.trim(), theirs.trim())]
                .map(|(a, b)| (a.to_string(), b.to_string()))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn read_twice() -> (Schema, Schema) {
        let (_, files) = load::VERSIONS.last().copied().expect("a version");
        let theirs = load::read(files, TypeCode::of_name).expect("reads");
        let ours = load::newest(load::VERSIONS, TypeCode::of_name).expect("reads");
        (theirs, ours)
    }

    fn owned(schema: &mut Schema) -> BTreeMap<String, String> {
        texts(schema)
            .into_iter()
            .map(|(place, words)| (place, words.clone()))
            .collect()
    }

    /// What is wrong with the places of `edits`: each edit's words of reflow2's stand once in each place it names in
    /// `said`, and in no other.
    fn not_where_named(edits: &[Edit], said: &BTreeMap<String, String>) -> Vec<String> {
        let mut wrong = Vec::new();
        for (places, reflow2s, ours) in edits {
            let found: BTreeMap<&str, usize> = said
                .iter()
                .map(|(place, words)| (place.as_str(), words.matches(reflow2s).count()))
                .filter(|(_, times)| *times > 0)
                .collect();
            let named: BTreeMap<&str, usize> = places.iter().map(|place| (*place, 1)).collect();
            if found != named || places.len() != named.len() {
                wrong.push(format!("{reflow2s:?} is found at {found:?}, not {named:?}"));
            }
            if reflow2s == ours {
                wrong.push(format!("{reflow2s:?}: an edit that changes nothing"));
            }
        }
        wrong
    }

    /// Make each of `edits` in the texts of `schema`, each once in each place.
    fn made(schema: &mut Schema, edits: &[Edit]) {
        for (places, reflow2s, instead) in edits {
            let mut texts = texts(schema);
            for place in *places {
                let words = texts.get_mut(*place).expect("a place of the schema's");
                assert_eq!(
                    words.matches(reflow2s).count(),
                    1,
                    "{place}: no edit undoes another"
                );
                **words = words.replacen(reflow2s, instead, 1);
            }
        }
    }

    #[test]
    fn each_edit_finds_reflow2s_words_once_in_each_place_it_names_and_in_no_other() {
        let (mut theirs, _) = read_twice();
        let mut wrong = not_where_named(SAID_OTHERWISE, &owned(&mut theirs));
        made(&mut theirs, SAID_OTHERWISE);
        wrong.extend(not_where_named(OWN_NAME, &owned(&mut theirs)));
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn the_programs_own_name_is_all_that_its_edits_change() {
        for (_, reflow2s, ours) in OWN_NAME {
            let named = reflow2s
                .replace("reflow2", "flo2-core")
                .replace("REFLOW2", "FLO2-CORE");
            assert_eq!(*ours, named);
        }
    }

    #[test]
    fn every_edit_is_made_and_nothing_else_of_the_schema_changes() {
        let (mut theirs, mut ours) = read_twice();
        // The counts interface 10, section 8, gives: of the words said otherwise, and of the program's own name.
        let counts = |edits: &[Edit]| {
            let places: BTreeSet<&str> = edits.iter().flat_map(|e| e.0).copied().collect();
            (places.len(), edits.len())
        };
        assert_eq!(counts(SAID_OTHERWISE), (106, 124));
        assert_eq!(counts(OWN_NAME), (20, 14));
        made(&mut theirs, SAID_OTHERWISE);
        made(&mut theirs, OWN_NAME);
        assert_eq!(owned(&mut ours), owned(&mut theirs));
        // Beside the texts: every type, property, value and rule.
        let whole = |s: &Schema| format!("{:?} {:?}", s.record_types, s.link_types);
        assert!(
            whole(&ours) == whole(&theirs),
            "more than a description differs"
        );
    }

    #[test]
    fn a_description_said_otherwise_is_read_back_into_reflow2s() {
        let (mut theirs, mut ours) = read_twice();
        let back = reflow2s_words().expect("reads");
        let (theirs, ours) = (owned(&mut theirs), owned(&mut ours));
        for (place, words) in &ours {
            assert_eq!(back.get(words).unwrap_or(words), &theirs[place], "{place}");
        }
        assert!(
            back.keys()
                .all(|words| ours.values().any(|w| w == words || w.trim() == words))
        );
    }
}
