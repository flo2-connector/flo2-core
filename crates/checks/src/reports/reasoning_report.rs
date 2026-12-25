//! `reasoning_report`: a whole line of reasoning read back, from one claim or over the whole design. Each claim is read
//! whole, in the order of a proof, a page at a time; the lists beside them are of everything the read went through, whatever
//! one page returns.
//!
//! The claims are the evaluator's readings ([`crate::reasoning`]), those that `get_node` puts beside a record, and are taken
//! as they come. What is worked out here is what they come to together: what the reasoning rests on, what of it cites no
//! source, what is still contested, what has no support ([`lists`]).
//!
//! Drawn from reflow2 0.105.0's `reasoning.rs` (`ReasoningReport`, `reasoning_report_walking`), with its fields and its
//! words, but where it calls the program by its name or points to a tool that is not served. What differs is the owner's
//! rule on what counts nowhere: a claim an accepted decision has withdrawn, or a requirement marked `dropped`, begins no
//! line and is in none of the lists but what the reasoning rests on, where a step takes it up. The map of a proof search
//! (reflow2's `map`) is not here, by the owner's word.

mod lists;

use std::collections::{BTreeMap, BTreeSet};

use graph::Reader;
use serde::Serialize;
use views::Kept;

use crate::check::ChecksError;
use crate::reasoning::claim::ClaimReading;
pub use crate::reasoning::{CITED_UNVERIFIED, EVIDENCE_UNVERIFIED};
use crate::reasoning::{NOTHING_TO_READ, Reasoning, WHAT_THIS_MEANS};
use lists::Lists;

/// How many claims a page returns when the caller does not say.
pub const DEFAULT_LIMIT: usize = 60;
/// The most a page returns, and the most the walk reads.
pub const MAX_LIMIT: usize = 500;

/// A line of reasoning, read back: one page of its claims, and what the whole of it comes to.
#[derive(Debug, Clone, Serialize)]
pub struct ReasoningReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    claim: Option<String>,
    /// Where the walk began.
    roots: Vec<String>,
    /// This page's claims.
    claims: Vec<ClaimReading>,
    offset: usize,
    total_claims: usize,
    remaining: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<usize>,
    #[serde(flatten)]
    lists: Lists,
    walked: usize,
    /// Whether the walk stopped before it had read everything it came to.
    capped: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    not_walked: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    not_walked_note: Option<String>,
    /// Why there is nothing to read.
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<&'static str>,
    what_this_means: &'static str,
}

/// Which part of the reasoning is asked for.
#[derive(Debug, Clone, Copy, Default)]
pub struct Asked<'q> {
    /// The claim to read under; the whole design when none is named.
    pub claim: Option<&'q str>,
    /// How many claims the page returns at most: [`DEFAULT_LIMIT`] when it does not say, never more than [`MAX_LIMIT`].
    pub limit: Option<usize>,
    /// Where in the walk the page begins.
    pub offset: Option<usize>,
}

/// The line of reasoning read back. None when no single record of the design holds the claim's id.
pub fn reasoning_report(
    view: &dyn Reader,
    kept: &dyn Kept,
    asked: Asked<'_>,
) -> Result<Option<ReasoningReport>, ChecksError> {
    read_at_most(view, kept, asked, MAX_LIMIT)
}

/// The same, reading `most` claims at most.
fn read_at_most(
    view: &dyn Reader,
    kept: &dyn Kept,
    asked: Asked<'_>,
    most: usize,
) -> Result<Option<ReasoningReport>, ChecksError> {
    let reasoning = Reasoning::of_the_design(view, Some(kept))?;
    let Some(walked) = reasoning.walked(asked.claim, most)? else {
        return Ok(None);
    };
    let mut claims = Vec::with_capacity(walked.order.len());
    for id in &walked.order {
        claims.push(reasoning.claim(id)?);
    }
    let failed_routes = reasoning.failed_routes_over(&mut claims, asked.claim.is_none())?;
    name_the_premises(&reasoning, &mut claims)?;
    let lists = lists::of(&reasoning, asked.claim, &mut claims, failed_routes)?;

    let total = claims.len();
    let limit = asked.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let start = asked.offset.unwrap_or(0).min(total);
    let end = start.saturating_add(limit).min(total);
    claims.truncate(end);
    claims.drain(..start);
    let not_walked = walked.not_walked;
    Ok(Some(ReasoningReport {
        claim: asked.claim.map(str::to_string),
        note: walked.roots.is_empty().then_some(NOTHING_TO_READ),
        roots: walked.roots,
        claims,
        offset: start,
        total_claims: total,
        remaining: total - end,
        next_offset: (end < total).then_some(end),
        lists,
        walked: total,
        capped: !not_walked.is_empty(),
        not_walked_note: (!not_walked.is_empty()).then(|| {
            format!(
                "NOT WALKED: the walk stopped at {most} records, so these {} were reached and not read. What rests under \
                 them is in none of `rests_on`, `stated_foundations` and `uncited_premises`, and those lists say nothing \
                 about it either way: not walked is not resting on nothing. Read one with reasoning_report on its id as \
                 `claim`.",
                not_walked.len()
            )
        }),
        not_walked,
        what_this_means: WHAT_THIS_MEANS,
    }))
}

/// Give each premise its name, so that a step reads with the words of what it rests on.
fn name_the_premises(
    reasoning: &Reasoning<'_>,
    claims: &mut [ClaimReading],
) -> Result<(), ChecksError> {
    for claim in claims {
        for step in &mut claim.support {
            for premise in &mut step.reading.premises {
                premise.name = reasoning.name_of(&premise.id)?;
            }
        }
    }
    Ok(())
}
