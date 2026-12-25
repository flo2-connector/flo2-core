//! What this program says of a line of reasoning in other words than reflow2 0.105.0, side by side, in this one place.
//!
//! Two kinds are here. Where a line of reflow2's source was broken inside a text, its reply carries the run of
//! spaces that stood before the rest; one space is said here, in the refusals of a step written whole as well (`kinds`,
//! `typed_links/step.rs`). And where reflow2 calls the program by its name, the name is this program's: a sentence of the
//! unit that says it is put together from [`ours`]. Every comparison with reflow2 goes through
//! [`REASONING_SAID_OTHERWISE`].

/// The words of ours that stand in for reflow2's, by what they say.
macro_rules! ours {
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
    (
        "or                              link it first",
        "or link it first",
    ),
    (
        "inside the                              argument",
        "inside the argument",
    ),
    (
        "neither intent                              nor delivery",
        "neither intent nor delivery",
    ),
    (
        "that is a                              need (no",
        "that is a need (no",
    ),
    (
        "or an                              interface carries",
        "or an interface carries",
    ),
    (
        "a premise is                              read one way",
        "a premise is read one way",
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
