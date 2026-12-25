//! What this program says of a line of reasoning in other words than reflow2 0.105.0, side by side, in this one place.
//!
//! reflow2 points to `add_inference`, which writes a step. It is not served here yet, and a text names only a tool that is
//! (interface 10, rule 7), so each sentence says what can be done now: `create_node` with links writes one. Once the tool is
//! served, reflow2's words go back in here, and nowhere else: a sentence of the unit that differs is put together from
//! [`ours`], and every comparison with reflow2 goes through [`REASONING_SAID_OTHERWISE`].
//!
//! Two more kinds are here. Where a line of reflow2's source was broken inside a text, its reply carries the run of
//! spaces that stood before the rest; one space is said here. And where reflow2 calls the program by its name, the name is
//! this program's.

/// The words of ours that stand in for reflow2's, by what they say.
macro_rules! ours {
    (how_a_step_is_confirmed) => {
        "(create_node on the step, with `confirmed_by` and `confirmed_how` —"
    };
    (how_an_assumption_is_discharged) => {
        "names it in `discharges` (create_node on the step —"
    };
    (how_an_assumption_is_held) => {
        "say how on the link by which a step assumes it (create_edge, PREMISE_OF): its `held_as` —"
    };
    (how_cases_are_exhaustive) => {
        "(create_node on the step, with `cases_exhaustive`:"
    };
    (how_a_hypothesis_is_taken_up) => {
        "(its PREMISE_OF link says `role: assumed`)"
    };
    (how_a_step_is_recorded) => {
        "as a step (an Inference written with create_node, with its rule and its warrant, a PREMISE_OF link from each \
         premise, and a CONCLUDES link to the claim);"
    };
    (never_checks_that_a_premise_is_true) => {
        "flo2-core never checks that"
    };
    (written_before_its_writes_were_stamped) => {
        "the order is not recorded: the prediction or the result was written before flo2-core stamped its writes"
    };
    (no_other_design_is_reached) => {
        "flo2-core reads another design's truth only where the server can reach that design — a registry serving both, \
         behind a host that hands over what the caller may read — and on this call it could not, so it is \
         unknown (unreachable), never read as holding"
    };
}
pub(super) use ours;

/// reflow2's words, and ours.
pub const REASONING_SAID_OTHERWISE: &[(&str, &str)] = &[
    // The tool that is not served yet.
    (
        "with add_inference (its premises, its rule and its warrant);",
        ours!(how_a_step_is_recorded),
    ),
    (
        "(add_inference with `confirmed_by` and `confirmed_how` —",
        ours!(how_a_step_is_confirmed),
    ),
    (
        "names it in `discharges` (add_inference —",
        ours!(how_an_assumption_is_discharged),
    ),
    (
        "say how on the step that assumes it: add_inference's `held_as` —",
        ours!(how_an_assumption_is_held),
    ),
    (
        "(add_inference's `cases_exhaustive`:",
        ours!(how_cases_are_exhaustive),
    ),
    (
        "(add_inference's `assumed`)",
        ours!(how_a_hypothesis_is_taken_up),
    ),
    // The runs of spaces.
    (
        "capabilit(ies) or                      interface(s)",
        "capabilit(ies) or interface(s)",
    ),
    (
        "which nobody                      has accepted",
        "which nobody has accepted",
    ),
    (
        "until the owner accepts                      them",
        "until the owner accepts them",
    ),
    (
        "an assumption it rests on does                      not hold",
        "an assumption it rests on does not hold",
    ),
    (
        "the decision this step                              concludes",
        "the decision this step concludes",
    ),
    (
        "that decision: the                              support",
        "that decision: the support",
    ),
    (
        "(whether it is                              delivered",
        "(whether it is delivered",
    ),
    (
        "set aside, not                              required now",
        "set aside, not required now",
    ),
    (
        ";                              whether it is built",
        "; whether it is built",
    ),
    (
        "has accepted a                              need for it",
        "has accepted a need for it",
    ),
    (
        "the decision this                                  step concludes",
        "the decision this step concludes",
    ),
    (
        "that decision: the                                  support",
        "that decision: the support",
    ),
    (
        "its owner has not                                  accepted it",
        "its owner has not accepted it",
    ),
    // The program's name.
    (
        "reflow2 never checks that",
        ours!(never_checks_that_a_premise_is_true),
    ),
    (
        "the order is not recorded: the prediction or the result was written before reflow2 stamped its writes",
        ours!(written_before_its_writes_were_stamped),
    ),
    ("reflow2 computes no truth", "flo2-core computes no truth"),
    (
        "reflow2 reads another design's truth only",
        "flo2-core reads another design's truth only",
    ),
    (
        "reflow2 cannot see a change",
        "flo2-core cannot see a change",
    ),
    (
        "reflow2 leaves every status",
        "flo2-core leaves every status",
    ),
    (
        "or a checker's, never reflow2's",
        "or a checker's, never flo2-core's",
    ),
];
