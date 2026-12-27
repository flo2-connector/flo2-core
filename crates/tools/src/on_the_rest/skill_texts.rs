//! `get_skill` and `get_instructions`: the texts `skills` holds, served (detailed design 10, section 3; detailed design
//! 11, "`describe_schema`, `get_skill`, `get_instructions`"; interface 16). Build 6 of 8, step 3.
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/tools/skills_tools.rs` (`get_skill`, `get_instructions`), in
//! its words, with what flo2-core says otherwise named in interface 10, section 8:
//!
//! - The skills served are the twenty kept, build-gate among them since step 9 of build 6, which built its script
//!   (interface 16, section 2). A name that is not one of them is refused as reflow2 refuses it, listing those
//!   served.
//! - A skill reads its hosted or its local line by the way of running (reflow2's `Served::for_rule`): hosted, where
//!   no file is opened by a path (interface 9, section 2), and on a person's own machine otherwise.
//! - `get_skill` gives the reader's lens and the design's lessons for the skill beside its text, held to the size
//!   asked, as reflow2 does: the text whole, the lessons withheld whole from the end of their ranking. A lesson
//!   filed under reflow2's name for a skill kept under another (`onboarding`, `ci-gate`) is given at that skill.
//! - `get_instructions` serves the pointer beside the opening instructions and not reflow2's section for an agent
//!   that reaches it through a terminal command (detailed design 10, choice S3), and its note names `get_skill`
//!   alone where reflow2's names `list_skills`, which is not kept.

use crate::below::Below;
use serde_json::{Value, json};

use checks::reports::loop_status::{lens_line, reader_lens};

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, keep_ranked_rows_whole};
use crate::served::{Files, GivenOf};

/// The names reflow2 0.105.0 served a kept skill under, where flo2-core serves it under another (choices S5, S6): a
/// lesson whose `steps` name one was filed in reflow2 for that skill, and is given at it here.
const SERVED_IN_REFLOW2_AS: &[(&str, &str)] = &[
    ("where-does-it-go", "onboarding"),
    ("build-gate", "ci-gate"),
];

/// The names reflow2 0.105.0 gives the sections of the opening instructions whose heading names the program, each with
/// the section's own here: a caller that asks for one by reflow2's name is given it.
const SECTIONS_IN_REFLOW2: &[(&str, &str)] = &[
    (
        "speak-the-readers-domain-never-reflow2s",
        "speak-the-readers-domain-never-flo2-cores",
    ),
    (
        "if-reflow2-gets-in-your-way-say-so",
        "if-flo2-core-gets-in-your-way-say-so",
    ),
    (
        "tools-the-reflow2-mcp-server",
        "tools-the-flo2-core-mcp-server",
    ),
];

/// The skills served, in the order `skills` lists them: every kept skill, since step 9 of build 6 served build-gate
/// with its script (interface 16, section 2; detailed design 10, choice S6).
pub(crate) fn served_skills() -> impl Iterator<Item = &'static skills::Skill> {
    skills::NAMES.iter().filter_map(|name| skills::find(name))
}

/// The skill a name, slash command or other name means, when that skill is served.
fn served_skill(asked: &str) -> Option<&'static skills::Skill> {
    skills::find(asked)
}

/// The step names a skill's lessons are filed under: its own, and reflow2's for it where that differs.
fn steps_of(skill: &str) -> Vec<&str> {
    std::iter::once(skill)
        .chain(
            SERVED_IN_REFLOW2_AS
                .iter()
                .filter(|(ours, _)| *ours == skill)
                .map(|(_, theirs)| *theirs),
        )
        .collect()
}

/// The handler of `get_skill`.
pub(crate) fn get_skill<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let asked = given
        .args
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(skill) = served_skill(asked) else {
        // Say what would have worked: a command that names a tool, not a skill, gets the tool to call first.
        let known: Vec<&str> = served_skills().map(|s| s.name).collect();
        let bare = asked.trim().trim_start_matches('/');
        let hint = skills::find(bare)
            .is_none()
            .then(|| skills::alias_hint(bare))
            .flatten();
        let lead = match hint {
            Some(hint) => format!("no skill named '{asked}'. {hint} "),
            None => format!("no skill named '{asked}'. "),
        };
        return Answer::Refusal(format!(
            "{lead}This server carries {}: {}",
            known.len(),
            known.join(", ")
        ));
    };
    // The version for how this program runs: a line that differs when it is served for others is written both
    // ways in the text, and the reader is given the one true where they are.
    let served = if given.files == Files::NotServed {
        skills::Served::Hosted
    } else {
        skills::Served::Local
    };
    let mut payload = json!({
        "name": skill.name,
        "summary": skill.summary,
        "audience": skill.audience,
        "description": skill.description,
        "body": skill.served_body(served),
    });
    let Some(obj) = payload.as_object_mut() else {
        return Answer::Failure("a skill's reply is an object".into());
    };
    // Asked for by a slash command or another name: say so, so the caller learns the name.
    if asked != skill.name {
        obj.insert("requested_as".into(), json!(asked));
    }
    // The reminder rides the reply the agent reads just before the work. Best effort, as reflow2's: a skill is
    // served whether or not the design could be read.
    if let Ok(lens) = reader_lens(view) {
        obj.insert("lens".into(), json!(lens_line(&lens)));
    }
    // And so do the design's own lessons for this step, for the same reason, best effort too.
    let lessons = crate::lessons::for_step(view, &steps_of(skill.name)).unwrap_or_default();
    if !lessons.is_empty() {
        obj.insert(
            "lessons".into(),
            json!({
                "note": format!(
                    "{} lesson(s) THIS DESIGN holds for the `{}` step, recorded by earlier sessions on this \
                     project. Read them before the work; a lesson filed elsewhere was measured not to change the \
                     next call.",
                    lessons.len(),
                    skill.name
                ),
                "items": lessons,
            }),
        );
    }
    // Held to its size: the text whole, the lessons withheld whole from the end of their ranking.
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| {
        usize::try_from(b).unwrap_or(usize::MAX)
    });
    Answer::data(keep_ranked_rows_whole(
        payload,
        budget,
        "lessons",
        "items",
        "Read one with get_node on its id, or ask again with a larger budget_chars.",
    ))
}

/// The handler of `get_instructions`. It needs nothing of the design.
pub(crate) fn get_instructions<B: Below>(given: &GivenOf<'_, B>, _view: &B::View) -> Answer {
    let section = given.args.get("section").and_then(Value::as_str);
    let budget = given
        .budget_chars
        .map(|b| usize::try_from(b).unwrap_or(usize::MAX));
    match instructions(
        skills::INSTRUCTIONS,
        &skills::sections(),
        &skills::pointer_section(),
        section,
        budget,
    ) {
        Ok(reply) => Answer::data(reply),
        Err(why) => Answer::Refusal(why),
    }
}

/// The reply of `get_instructions` on a document: `whole`, split into `sections`, with `pointer` beside it.
fn instructions(
    whole: &str,
    sections: &[skills::Section],
    pointer: &skills::Section,
    section: Option<&str>,
    budget: Option<usize>,
) -> Result<Value, String> {
    let mut manifest: Vec<Value> = sections
        .iter()
        .map(|s| json!({"section": s.slug, "title": s.title, "bytes": s.body.len()}))
        .collect();
    // Listed beside the document's own sections, never inside them: the pointer is what a project holds, not part
    // of what it is told.
    manifest.push(json!({
        "section": pointer.slug, "title": pointer.title, "bytes": pointer.body.len(),
        "note": "not part of this document — the file to write into a project that has no instruction file \
                 (genesis / adopt step 0)"
    }));
    let (body, returned_section) = match section {
        None => (whole.to_string(), None),
        Some(want) if want == pointer.slug => (pointer.body.clone(), Some(pointer.slug.clone())),
        Some(want) => {
            let here = SECTIONS_IN_REFLOW2
                .iter()
                .find(|(theirs, _)| *theirs == want)
                .map_or(want, |(_, ours)| *ours);
            let Some(hit) = sections.iter().find(|s| s.slug == here) else {
                let legal: Vec<&str> = sections.iter().map(|s| s.slug.as_str()).collect();
                return Err(format!(
                    "get_instructions: no section {want:?}. The sections are: {}. Call with no `section` for the \
                     whole document and this manifest.",
                    legal.join(", ")
                ));
            };
            (hit.body.clone(), Some(hit.slug.clone()))
        }
    };
    // Not cut to a size: a document cut short reads like a whole one. Only a caller that names its own size is held
    // to it, and then the whole document is withheld, with the manifest to fetch it a section at a time, and the
    // first section beside it when that fits.
    if let Some(budget) = budget.filter(|b| returned_section.is_none() && body.len() > *b) {
        let mut reply = json!({
            "instructions": null,
            "section": null,
            "sections": manifest,
            "total_bytes": whole.len(),
            "returned_bytes": 0,
            "budget": {
                "applied": true,
                "budget_chars": budget,
                "full_chars": body.len(),
                "detail": "whole_document_withheld",
                "note": format!(
                    "WITHHELD WHOLE, NOT TRIMMED. The full instructions are {} characters against a budget of \
                     {budget}, and this document is not something a character limit can shorten honestly — half \
                     an instruction set reads exactly like a complete one. Nothing is lost: every section is \
                     listed in `sections`, and get_instructions {{\"section\": \"<slug>\"}} returns each in full. \
                     Raise `budget_chars` if this client really has the room.",
                    body.len()
                ),
            },
        });
        if let Some(first) = sections.first() {
            let mut with_first = reply.clone();
            with_first["instructions"] = json!(first.body);
            with_first["section"] = json!(first.slug);
            with_first["returned_bytes"] = json!(first.body.len());
            with_first["budget"]["detail"] = json!("first_section_only");
            with_first["budget"]["note"] = json!(format!(
                "THE FIRST SECTION, WHOLE, AND THE MANIFEST. The full instructions are {} characters against a \
                 budget of {budget}, so they come a section at a time: `instructions` holds section `{}` in full, \
                 and get_instructions {{\"section\": \"<slug>\"}} returns each of the others{}. Nothing was \
                 trimmed. Raise `budget_chars` if this client really has the room.",
                body.len(),
                first.slug,
                sections
                    .get(1)
                    .map(|n| format!(", starting with `{}`", n.slug))
                    .unwrap_or_default()
            ));
            if let Some(next) = sections.get(1) {
                with_first["next_section"] = json!(next.slug);
            }
            if serde_json::to_string(&with_first).map_or(usize::MAX, |t| t.chars().count())
                <= budget
            {
                reply = with_first;
            }
        }
        return Ok(reply);
    }
    Ok(json!({
        "instructions": body,
        "section": returned_section,
        "sections": manifest,
        "total_bytes": whole.len(),
        "returned_bytes": body.len(),
        "note": "Served from the flo2-core binary (req:thin-install), so upgrading flo2-core changes these \
                 instructions without changing anything in your repository. The skills they refer to come from \
                 get_skill. ⚠️ IF `instructions` IS SHORTER THAN `returned_bytes`, YOUR CLIENT CAPPED IT — this \
                 reply states its own length so a short read is detectable instead of silent. Fetch the parts you \
                 are missing with get_instructions {\"section\": \"<slug from sections>\"}.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skills_served_are_the_twenty_kept() {
        let served: Vec<&str> = served_skills().map(|s| s.name).collect();
        assert_eq!(served, skills::NAMES);
        for asked in ["build-gate", "/build-gate", "ci-gate", "/ci-gate"] {
            assert_eq!(served_skill(asked).map(|s| s.name), Some("build-gate"));
        }
        assert_eq!(
            served_skill("onboarding").map(|s| s.name),
            Some("where-does-it-go")
        );
    }

    #[test]
    fn a_skill_kept_under_another_name_is_given_the_lessons_filed_under_reflow2s() {
        assert_eq!(
            steps_of("where-does-it-go"),
            ["where-does-it-go", "onboarding"]
        );
        assert_eq!(steps_of("build-gate"), ["build-gate", "ci-gate"]);
        assert_eq!(steps_of("root-cause"), ["root-cause"]);
    }

    #[test]
    fn a_document_longer_than_the_size_named_is_withheld_whole_with_its_first_section_when_that_fits()
     {
        let sections = skills::sections();
        let pointer = skills::pointer_section();
        let whole = skills::INSTRUCTIONS;
        let reply = instructions(whole, &sections, &pointer, None, Some(100)).unwrap();
        assert_eq!(reply["budget"]["detail"], "whole_document_withheld");
        assert!(reply["instructions"].is_null());
        let reply = instructions(whole, &sections, &pointer, None, Some(whole.len() / 2)).unwrap();
        assert_eq!(reply["budget"]["detail"], "first_section_only");
        assert_eq!(reply["instructions"], json!(sections[0].body));
        assert_eq!(reply["next_section"], json!(sections[1].slug));
        // reflow2's name for a section whose heading names the program finds it too, and is answered with its own.
        for (asked, slug) in SECTIONS_IN_REFLOW2 {
            let by = |name| instructions(whole, &sections, &pointer, Some(name), None).unwrap();
            assert_eq!(by(asked)["section"], *slug);
            assert_eq!(by(asked), by(slug));
        }
        assert_eq!(
            sections
                .iter()
                .filter(|s| s.slug.contains("flo2-core"))
                .count(),
            SECTIONS_IN_REFLOW2.len()
        );
        // A section asked for is never held to a size.
        let reply = instructions(whole, &sections, &pointer, Some("pointer"), Some(1)).unwrap();
        assert_eq!(reply["instructions"], json!(pointer.body));
        assert!(reply.get("budget").is_none());
    }
}
