//! reflow2's words that flo2-core says otherwise in a finding, shared by the tests that compare findings with
//! reflow2's.

/// reflow2's words that flo2-core says otherwise in a finding, each a named difference (interface 10, section 8),
/// applied to reflow2's rows before they are compared.
pub const SAID_OTHERWISE: &[(&str, &str)] = &[
    (
        "One `allocate` call (this capability -> its component)",
        "One `draw_edges` item `allocate` (this capability -> its component)",
    ),
    // `propose_allocation` and `evaluate_allocation` are not kept: the sentence about them is left out.
    (
        " `propose_allocation` mechanises the PERFORMANCE answer only, and clusters capability-to-capability \
         `DEPENDS_ON`, which most designs have never declared — check it has edges to work with before trusting \
         it, and `evaluate_allocation` reports `modularity: null` when it has nothing to run on.",
        "",
    ),
    // `complies_with`, `violates_rule` and `constrains` are run here as `draw_edges` items.
    (
        "Say which element complies (complies_with, carrying the evidence when it was demonstrated), or flag what \
         does not (violates_rule).",
        "Say which element complies (a `draw_edges` item `complies_with`, carrying the evidence when it was \
         demonstrated), or flag what does not (a `draw_edges` item `violates_rule`).",
    ),
    (
        "For each, either complies_with the standard",
        "For each, either a `draw_edges` item `complies_with` to the standard",
    ),
    (
        "or violates_rule saying what format",
        "or a `draw_edges` item `violates_rule` saying what format",
    ),
    (
        "constrains with `unit` for a contribution",
        "a `draw_edges` item `constrains` with `unit` for a contribution",
    ),
    // `add_environment_rule` is not kept: a standard is recorded with `create_node`.
    (
        "Record it with add_environment_rule (rule_type `standard`, with `authority`, `reference` and `checker`) \
         and say the Project complies_with it.",
        "Record it with create_node with type `EnvironmentRule` (rule_type `standard`, with `authority`, \
         `reference` and `checker`) and say the Project complies with it (a `draw_edges` item `complies_with`).",
    ),
    // `set_violation_status` is not kept: a violation is triaged by drawing its link again (the owner's word of
    // 2026-12-12).
    (
        "Triage it with set_violation_status: `confirmed`",
        "Triage it by drawing the link again with create_edge, its `status` set and its other properties sent \
         again: `confirmed`",
    ),
    // `constrains`, `documents` and `deploy_to` are run here as `draw_edges` items.
    (
        "constrains with `source` beside the contribution",
        "a `draw_edges` item `constrains` with `source` beside the contribution",
    ),
    (
        "and `documents` to the Project",
        "and a `draw_edges` item `documents` to the Project",
    ),
    (
        "(deploy_to with the true status)",
        "(a `draw_edges` item `deploy_to` with the true status)",
    ),
    // `closure_report` and `reconcile_artifacts` are kept and not served yet: the sentences naming them are left out
    // until they are (the owner's word of 2026-12-12, for `closure_report`).
    (
        " Until then closure_report reads 'no closure criterion stated' and offers no verdict; it never closes on \
         silence and never supplies a default.",
        "",
    ),
    (
        " From then on the design can say the adapter exists and reconcile_artifacts notices when it drifts.",
        "",
    ),
    // `export_surface` and `set_requirement_designation` are not kept: the finding says what holds without them,
    // and a requirement is marked with `create_node` (the owner's word of 2026-12-12).
    (
        "a consumer mirroring this design gets contracts",
        "a consumer of this design gets contracts",
    ),
    (
        "`export_surface` carries published Interfaces, the artifacts that specify them, published Requirements and \
         the Project. ",
        "",
    ),
    (
        "so everything a consumer mirrors is structure",
        "so what it offers a consumer is structure",
    ),
    (
        " Measured on reflow2 itself 2026-09-22, a real consumer's mirror held 22 nodes and not one Requirement, \
         Capability or Decision.",
        "",
    ),
    (
        "with `set_requirement_designation` —",
        "with `create_node` (type `Requirement`, its id, `designation: published`) —",
    ),
    // The establish-taxonomy skill is not kept.
    (" (the establish-taxonomy skill)", ""),
    // A rule is delivered by `get_skill` and by `describe_schema` asked about one tool, its steps are set with
    // `create_node`, and `ci-gate` is not kept (the owner's word of 2026-12-12).
    (
        "get_skill and the tool list carry a rule ONLY",
        "get_skill, and describe_schema asked about one tool, carry a rule ONLY",
    ),
    (
        "(add_design_rule again with the same id)",
        "(create_node with type `DesignRule` and the same id, which keeps what it does not name)",
    ),
    (
        "adopt, link-artifacts, root-cause, ci-gate —",
        "adopt, link-artifacts, root-cause —",
    ),
    // `reconcile_deployment` and `reconcile_verification` are not kept.
    (
        " or fix the deployment, then reconcile_deployment again.",
        " or fix the deployment.",
    ),
    (
        ", or fix the thing under test, then reconcile_verification again.",
        ", or fix the thing under test.",
    ),
    // `release_report` is not kept (the owner's word of 2026-12-12).
    (
        "so release_report answers with an empty manifest and “does",
        "so “does",
    ),
    // `add_component` is not kept: a component's status is moved with `create_node`.
    (
        "Move each one with `add_component` — its id and `status`",
        "Move each one with `create_node` — type `Component`, its id and `status`",
    ), // `add_interface` is not kept: an interface is recorded with `create_node`, its links with `draw_edges` items.
    (
        "Record it with add_interface plus provides/consumes, or",
        "Record it with create_node (type `Interface`) and the `draw_edges` items `provides` and `consumes`, or",
    ),
    // `contains` is run here only as a `draw_edges` item.
    (
        "contain it under the Project with `contains` —",
        "contain it under the Project with a `draw_edges` item `contains` —",
    ),
    // `analyze_alternatives` and `collapse_decision` are not kept (the owner's word of 2026-12-13).
    (
        "Compare them with analyze_alternatives, then collapse_decision to settle it.",
        "Compare them, then settle it: set_decision_status to accepted, and draw OBSOLETES from the chosen alternative to each other one with review_relations.",
    ),
    // The link-ideas skill and `relation_candidates` are not kept (the owner's word of 2026-12-13).
    (
        "with the link-ideas skill (relation_candidates, then review_relations),",
        "with review_relations,",
    ),
    // `budget_report` is not kept.
    ("budget_report('", "The budget of '"),
    ("') = Exceeded:", "' reads Exceeded:"),
    // `invalidates` is run here only as a `draw_edges` item.
    (
        "(the `invalidates` tool)",
        "(a `draw_edges` item `invalidates`)",
    ),
    (
        "— the `invalidates` tool —",
        "— a `draw_edges` item `invalidates` —",
    ),
    // `set_violation_status` is not kept: the link is written again with `create_edge` (the owner's word of 2026-12-13).
    (
        "call `set_violation_status` with `status` `rejected` and `resolved_at` (the date it was fixed):",
        "write the VIOLATES_RULE link again with `create_edge`, its `props` carrying `status` `rejected` and `resolved_at` (the date it was fixed) beside every property it already has, since a link written again keeps none it is not given:",
    ),
    (
        "`set_violation_status` `confirmed` records",
        "`status` `confirmed` written the same way records",
    ),
    // `what_next` is kept and not served yet: it is left out until it is.
    (
        "(search results, what_next, a hub,",
        "(search results, a hub,",
    ),
    // `constrains` is run here only as a `draw_edges` item.
    (
        "a Constraint can `constrains` what it binds",
        "a Constraint can CONSTRAIN what it binds",
    ),
    (
        "and draw `constrains` to what it binds",
        "and join it to what it binds with a `draw_edges` item `constrains`",
    ),
    // `set_artifact_intent`, `set_interface_designation` and `set_interface_spec` are not kept: the property is set with `create_node`.
    (
        "`set_artifact_intent(audience: consumer)`",
        "`create_node` (type `Artifact`, its id, `audience: consumer`)",
    ),
    (
        "with set_interface_designation, or",
        "with create_node (type `Interface`, its id, `designation: published`), or",
    ),
    (
        "published surface, set_interface_designation says so.",
        "published surface, create_node (type `Interface`, its id, `designation: internal`) says so.",
    ),
    (
        "with set_interface_spec.",
        "with create_node (type `Interface`, its id, and each axis).",
    ),
];
