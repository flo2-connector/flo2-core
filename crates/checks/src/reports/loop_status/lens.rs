//! The lens `loop_status` gives: that `next` is written in flo2-core's nouns for the agent, and that a person reads
//! what it means for their design in their words; which people the design records, by id and name, with a role
//! written down or not; and where the reader's lens comes from, which is never the design.
//!
//! Drawn from reflow2 0.105.0's `claims.rs` (`ReaderLens`, `reader_lens`) and `skills.rs` (`lens_line`), with its
//! words (the owner's word of 2026-12-13: carried now, before the skills come). A contributor of kind
//! `automated_agent` is counted apart; one with no kind is a person. A Contributor that an accepted decision has
//! withdrawn is not among them (the owner's word of 2026-12-23), where reflow2's scan reads every one.

use schema::names;
use std::collections::BTreeMap;

use graph::Reader;

use crate::ChecksError;
use crate::gaps::common::text;
use crate::gaps::stands::Stands;

/// What the design records of who contributed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReaderLens {
    /// People with a description on record.
    pub with_background: Vec<String>,
    /// People with none.
    pub without_background: Vec<String>,
    /// Each person's name, by id, for those who carry one.
    pub names: BTreeMap<String, String>,
    /// Contributors of kind `automated_agent`.
    pub agents: Vec<String>,
}

/// The design's contributors, sorted into those four.
pub fn reader_lens(view: &dyn Reader) -> Result<ReaderLens, ChecksError> {
    let mut lens = ReaderLens::default();
    let stands = Stands::of(view, None);
    for c in view.records_of_type(names::record::CONTRIBUTOR)? {
        let c = c?;
        if stands.is_withdrawn(&c.id)? {
            continue;
        }
        if text(&c.properties, "kind") == Some("automated_agent") {
            lens.agents.push(c.id);
            continue;
        }
        let has_background =
            text(&c.properties, "description").is_some_and(|s| !s.trim().is_empty());
        if let Some(name) = text(&c.properties, "name")
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            lens.names.insert(c.id.clone(), name.to_string());
        }
        if has_background {
            lens.with_background.push(c.id);
        } else {
            lens.without_background.push(c.id);
        }
    }
    lens.with_background.sort();
    lens.without_background.sort();
    lens.agents.sort();
    Ok(lens)
}

/// The sentence on the lens (reflow2's `lens_line`): `get_skill` gives it as it is, beside a skill's text, and
/// `loop_status` inside [`lens_field`].
pub fn lens_line(lens: &ReaderLens) -> String {
    let rule = "Speak the reader's domain, never flo2-core's — say what it MEANS for their design, \
                and keep their own field's words (a systems engineer wants `requirement` and \
                `verification`; someone who knows livestock or baseball wants theirs). This is a \
                vocabulary swap, not simplification.";
    let whose = "THE READER'S LENS IS YOURS TO APPLY, AND THE DESIGN DOES NOT HOLD IT. Take it from \
                 your host — a host such as flo2 hands over the signed-in person's persona with the \
                 design — or, with no host, from your own memory of the person you are talking to. \
                 With neither, follow the words they use with you; you may ask once what they do \
                 day to day and what they trained in, and keep the answer yourself: never write it \
                 into the design, not on a Contributor and not in any other node.";
    let labelled = |ids: &[String]| -> String {
        ids.iter()
            .map(|id| match lens.names.get(id) {
                Some(name) => format!("{id} ({name})"),
                None => id.clone(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let people = |n: usize| {
        if n == 1 {
            "1 person".to_string()
        } else {
            format!("{n} people")
        }
    };
    let agents_left_out = match lens.agents.len() {
        0 => String::new(),
        n => format!(
            " {} {} recorded too and not counted here ({}) — an agent's description says what a \
             tool is, not whose words to use.",
            n,
            if n == 1 {
                "automated agent is"
            } else {
                "automated agents are"
            },
            lens.agents.join(", ")
        ),
    };
    let several = if lens.with_background.len() + lens.without_background.len() > 1 {
        " More than one person is recorded: match the git author you can see to a name here, \
         offer the match as an assumption in one sentence, and attribute what you capture to \
         that person."
    } else {
        ""
    };
    if lens.with_background.is_empty() {
        let who = if lens.without_background.is_empty() {
            "No person is recorded in this design yet.".to_string()
        } else {
            format!(
                "{} recorded here, with no role written down ({}) — attribution only: who wrote \
                 and who approved.",
                people(lens.without_background.len()),
                labelled(&lens.without_background)
            )
        };
        format!(
            "THIS DESIGN DOES NOT SAY WHO IS READING, AND IS NOT MEANT TO. {who}{several}\
             {agents_left_out} {whose} {rule}"
        )
    } else {
        let also = if lens.without_background.is_empty() {
            String::new()
        } else {
            format!(
                " Also recorded, with no role written down: {}.",
                labelled(&lens.without_background)
            )
        };
        format!(
            "Contributors with a description on record: {}.{also} A contributor's record is \
             attribution — who wrote and who approved what — and, where it matters, their role \
             on this design (`get_node` reads it); it is not the lens for whoever is reading, \
             and this says what the DESIGN holds, never who is at the keyboard.{several}\
             {agents_left_out} {whose} {rule}",
            labelled(&lens.with_background)
        )
    }
}

/// The `lens` field of `loop_status`' reply (reflow2's handler wording around `lens_line`).
pub fn lens_field(lens: &ReaderLens) -> String {
    format!(
        "`next` is the agent's to-do list, written in flo2-core's nouns; what a \
         person reads is what it MEANS for their design, in their words. {}",
        lens_line(lens)
    )
}
