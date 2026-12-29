//! The project-start unit's tools: `genesis` and `set_closure_criterion` (detailed design 6 and 11).
//!
//! `genesis` answers reflow2's report (`GenesisReport`, `genesis.rs`) and `set_closure_criterion` the Project as
//! stored (reflow2's `NodeDto`, `capture.rs`). The next steps `genesis` hands back are reflow2's
//! (`genesis_next_steps`), with what they say of other tools held to the ones flo2-core serves (interface 10,
//! rule 7): a link tool flo2-core runs only as a `draw_edges` item is said to be drawn with `draw_edges`; where
//! reflow2 names `add_environment_rule`, which flo2-core does not keep, the words name `create_node` with the
//! record type, as the kept skill texts do, while it is served, and the record type alone until then; the pointer to
//! the establish-taxonomy skill, which flo2-core does not keep, is left out and the advice stays; and `detect_gaps`
//! and `gap_to_prompt` are named only while each is served.

use crate::below::Below;
use serde_json::{Value, json};

use super::{decode, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use crate::writers::is_served;
use kinds::project_start::{GENESIS_EPOCH_ID, Genesis, SetClosureCriterion};

/// reflow2's first step, with both links it names said to be drawn with `draw_edges`, and the parts that are known
/// already recorded at once.
const SEED: &str = "Extract the brief into P0/P1 only: add_requirement + add_capability + satisfies (link each to \
                    the Project with contains; draw both links with draw_edges). Do NOT guess at \
                    Components: record those the person already knows, or a guide for this kind of thing says to \
                    record first; for the rest, let DETECT surface the structure gap.";

/// reflow2's second step, as it is.
const CONTEXT: &str = "Capture deployment/consumer context as Requirements: target platform(s), the driving agent, \
                       how it is invoked, and where the design persists.";

/// reflow2's fourth step, without its pointer to the establish-taxonomy skill.
const TAXONOMY: &str = "Before recording many of one kind of thing, decide ONCE how an instance is encoded — its \
                        node type, the discriminator it carries (Component.kind, Interface.medium, \
                        Requirement.kind, Verification.method), the edges every instance has, its name pattern — as \
                        an accepted Decision the owner confirms, and govern every instance by it. Instances encoded \
                        differently under no decision are reported as encoding_undecided.";

/// reflow2's third step: how a standard is recorded, `create_node` named only while it is served.
fn standard_step(served: &impl Fn(&str) -> bool) -> String {
    let record = if served("create_node") {
        "create_node with type `EnvironmentRule`"
    } else {
        "an EnvironmentRule"
    };
    format!(
        "Ask what STANDARD the design's artifacts must be in — IFC for a building model, STEP for a part, Gerber \
         for a board, SysML for a systems model — who issues it, and what tool checks a file against it: {record} \
         with rule_type `standard`, `authority`, `reference` and `checker`, then complies_with from the Project, \
         drawn with draw_edges. `None known for this domain` is a real answer, recorded by acknowledging the \
         artifact_standard_undeclared finding with that reason; silence is not."
    )
}

/// reflow2's last step, said only while `detect_gaps` is served, and its hand-off to `gap_to_prompt` only while
/// that is served too.
fn detect_step(served: &impl Fn(&str) -> bool) -> Option<String> {
    if !served("detect_gaps") {
        return None;
    }
    let first = "Run detect_gaps for the first round (expect concept_without_design)";
    Some(if served("gap_to_prompt") {
        format!("{first}, then use gap_to_prompt to ask the user each surfaced gap.")
    } else {
        format!("{first}.")
    })
}

/// The checklist `genesis` hands back when it started the design.
fn next_steps(served: impl Fn(&str) -> bool) -> Vec<String> {
    let mut steps = vec![
        SEED.to_string(),
        CONTEXT.to_string(),
        standard_step(&served),
        TAXONOMY.to_string(),
    ];
    steps.extend(detect_step(&served));
    steps
}

/// What `genesis` hands back when the design was already started: `detect_gaps` named only while it is served.
fn already_started(served: impl Fn(&str) -> bool) -> Vec<String> {
    vec![if served("detect_gaps") {
        "This graph is already initialized. Skip scaffolding and run detect_gaps to see what to work on next."
    } else {
        "This graph is already initialized. Skip scaffolding."
    }
    .to_string()]
}

/// `genesis`.
pub(crate) fn genesis<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: Genesis = match decode("genesis", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let started = match B::genesis(batch, args) {
        Ok(started) => started,
        Err(r) => return refused(r),
    };
    let steps = if started.already_initialized {
        already_started(is_served)
    } else {
        next_steps(is_served)
    };
    Answer::data(json!({
        "project_id": started.project_id,
        "epoch_id": GENESIS_EPOCH_ID,
        "already_initialized": started.already_initialized,
        "created": !started.already_initialized,
        "project_mode": started.project_mode,
        "next_steps": steps,
    }))
}

/// `set_closure_criterion`.
pub(crate) fn set_closure_criterion<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let args: SetClosureCriterion = match decode("set_closure_criterion", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::set_closure_criterion(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// reflow2's checklist (`genesis_next_steps`, `genesis.rs`), word for word.
    const REFLOW2S: [&str; 5] = [
        "Extract the brief into P0/P1 only: add_requirement + add_capability + satisfies (link each to the Project \
         with contains). Do NOT create Components yet — let DETECT surface the structure gap.",
        "Capture deployment/consumer context as Requirements: target platform(s), the driving agent, how it is \
         invoked, and where the design persists.",
        "Ask what STANDARD the design's artifacts must be in — IFC for a building model, STEP for a part, Gerber for \
         a board, SysML for a systems model — who issues it, and what tool checks a file against it: \
         add_environment_rule with rule_type `standard`, `authority`, `reference` and `checker`, then complies_with \
         from the Project. `None known for this domain` is a real answer, recorded by acknowledging the \
         artifact_standard_undeclared finding with that reason; silence is not.",
        "Before recording many of one kind of thing, decide ONCE how an instance is encoded — its node type, the \
         discriminator it carries (Component.kind, Interface.medium, Requirement.kind, Verification.method), the \
         edges every instance has, its name pattern — as an accepted Decision the owner confirms, and govern every \
         instance by it (the establish-taxonomy skill). Instances encoded differently under no decision are \
         reported as encoding_undecided.",
        "Run detect_gaps for the first round (expect concept_without_design), then use gap_to_prompt to ask the \
         user each surfaced gap.",
    ];

    #[test]
    fn the_checklist_is_reflow2s_with_only_the_named_differences() {
        let all = next_steps(|_| true);
        assert_eq!(all.len(), 5);
        assert_eq!(all[1], REFLOW2S[1]);
        assert_eq!(all[4], REFLOW2S[4], "both tools served: reflow2's step");
        assert_eq!(
            all[0],
            REFLOW2S[0]
                .replace(
                    "with contains)",
                    "with contains; draw both links with draw_edges)"
                )
                .replace(
                    "Do NOT create Components yet — let DETECT",
                    "Do NOT guess at Components: record those the person already knows, or a guide for this kind of \
                     thing says to record first; for the rest, let DETECT"
                )
        );
        assert_eq!(
            all[2],
            REFLOW2S[2]
                .replace(
                    "add_environment_rule",
                    "create_node with type `EnvironmentRule`"
                )
                .replace(
                    "from the Project.",
                    "from the Project, drawn with draw_edges."
                )
        );
        assert_eq!(
            all[3],
            REFLOW2S[3].replace(" (the establish-taxonomy skill)", "")
        );

        let none = next_steps(|_| false);
        assert_eq!(
            none.len(),
            4,
            "no detect step while detect_gaps is not served"
        );
        assert_eq!(
            none[2],
            all[2].replace(
                "create_node with type `EnvironmentRule`",
                "an EnvironmentRule"
            )
        );
        let detect_only = next_steps(|t| t == "detect_gaps");
        assert_eq!(
            detect_only[4],
            "Run detect_gaps for the first round (expect concept_without_design)."
        );

        assert_eq!(
            already_started(|_| true),
            [
                "This graph is already initialized. Skip scaffolding and run detect_gaps to see what to work on next."
            ]
        );
        assert_eq!(
            already_started(|_| false),
            ["This graph is already initialized. Skip scaffolding."]
        );
    }
}
