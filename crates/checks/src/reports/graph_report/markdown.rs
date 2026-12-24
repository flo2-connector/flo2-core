//! The report as a document a person reads (reflow2's `GraphReport::to_markdown`), with its words. Its sentence
//! saying `maturity_report` carries the full trajectory is left out: flo2-core does not keep that tool (interface
//! 10, section 8).

use std::fmt::Write as _;

use super::GraphReport;

/// How many words of a gap's title the document shows (reflow2's `GAP_TITLE_WORDS`).
const GAP_TITLE_WORDS: usize = 20;

/// How many words of a gap's description the document shows (reflow2's `GAP_PROSE_WORDS`).
const GAP_PROSE_WORDS: usize = 40;

/// The text cut to `max_words`, and whether it was cut (reflow2's `clamp_words`).
fn clamp_words(text: &str, max_words: usize) -> (String, bool) {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() <= max_words {
        return (text.to_string(), false);
    }
    (format!("{} …", words[..max_words].join(" ")), true)
}

/// Each `(type, count)` as `type count`, joined.
fn breakdown<T: AsRef<str>>(counts: &[(T, usize)]) -> String {
    counts
        .iter()
        .map(|(t, n)| format!("{} {n}", t.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The report as Markdown.
pub fn markdown(r: &GraphReport) -> String {
    let mut m = String::new();
    let _ = writeln!(m, "# Design graph report\n");
    let _ = writeln!(m, "## Snapshot\n");
    if r.node_counts.is_empty() {
        let _ = writeln!(m, "_Empty graph — nothing designed yet._\n");
    } else {
        let _ = writeln!(
            m,
            "{} design nodes across {} type(s): {}.\n",
            r.design_nodes,
            r.node_counts.len(),
            breakdown(&r.node_counts)
        );
        if !r.other_counts.is_empty() {
            let _ = writeln!(
                m,
                "Plus {} supporting node(s) — provenance, questions, history: {}. **{} nodes in total.**\n",
                r.total_nodes - r.design_nodes,
                breakdown(&r.other_counts),
                r.total_nodes
            );
        }
        if let Some(c) = &r.requirement_certainty {
            let mut parts = Vec::new();
            for (n, label) in [
                (c.user_confirmed, "user-confirmed"),
                (c.asserted, "asserted, awaiting the user"),
                (
                    c.recovered,
                    "recovered from the artifact, awaiting the user",
                ),
                (
                    c.settled_out,
                    match c.withdrawn {
                        0 => "settled out (deferred/dropped)",
                        _ => "settled out (deferred/dropped/withdrawn)",
                    },
                ),
            ] {
                if n > 0 {
                    parts.push(format!("{n} {label}"));
                }
            }
            if !parts.is_empty() {
                let _ = writeln!(m, "Requirement certainty: {}.\n", parts.join(" · "));
            }
        }
        if let Some(d) = &r.delivery {
            let _ = write!(
                m,
                "Delivered: **{}** of {} requirement(s) ({} satisfied) — computed from the thread (something \
                 satisfies it, and that capability is built and currently passing), not from a status field.",
                d.delivered, d.requirements, d.satisfied
            );
            if d.inferred_only > 0 {
                let _ = write!(
                    m,
                    " {} further requirement(s) have a complete thread but were recovered by inference, so they are \
                     excluded: a requirement read back out of the code satisfying it proves nothing.",
                    d.inferred_only
                );
            }
            // flo2-core's own (interface 10, section 11): what a delivery line must not be read without.
            for (n, says) in [
                (
                    d.not_said,
                    "read as not said: what satisfies them is built and checked, and its link does not say how much \
                     of the need it covers. Ask, once for each, whether that is all of it",
                ),
                (
                    d.in_part,
                    "covered in part by what is built, by their own links, and not counted as delivered",
                ),
                (
                    d.on_a_check_that_shows_less,
                    "of the delivered rest on a check that says what it did not show",
                ),
            ] {
                if n > 0 {
                    let _ = write!(m, " **{n}** {says}.");
                }
            }
            if d.not_said + d.in_part + d.on_a_check_that_shows_less > 0 {
                let _ = write!(
                    m,
                    " `graph_report` as JSON names them in `delivery_standing`."
                );
            }
            let _ = writeln!(m, "\n");
        }
        let _ = writeln!(
            m,
            "{} open gap(s), {} structural defect(s).\n",
            r.gap_count, r.defect_count
        );
    }

    if !r.top_gaps.is_empty() {
        let _ = writeln!(m, "## Top gaps (look here first)\n");
        let mut cut = 0usize;
        for g in &r.top_gaps {
            let (title, t_cut) = clamp_words(&g.title, GAP_TITLE_WORDS);
            let (description, d_cut) = clamp_words(&g.description, GAP_PROSE_WORDS);
            if t_cut || d_cut {
                cut += 1;
            }
            let _ = writeln!(m, "- **[{:.2}]** {} — {}", g.severity, title, description);
        }
        if r.gaps_truncated > 0 {
            let _ = writeln!(m, "- _…and {} more._", r.gaps_truncated);
        }
        if cut > 0 {
            let _ = writeln!(
                m,
                "\n_{cut} gap(s) above are CUT SHORT — titles at {GAP_TITLE_WORDS} words, prose at \
                 {GAP_PROSE_WORDS}. `detect_gaps` carries the full text._"
            );
        }
        let _ = writeln!(m);
    }

    let inc = &r.open_increments;
    if inc.open > 0 {
        let _ = writeln!(m, "## Open increments\n");
        let _ = writeln!(
            m,
            "**{}** open (planned and never closed): {} done but not closed · {} overtaken · {} empty · {} showing \
             none of these. Oldest first.\n",
            inc.open, inc.done_but_not_closed, inc.overtaken, inc.empty, inc.no_signal
        );
        for i in &inc.increments {
            let _ = writeln!(m, "- {}", i.line());
        }
        if let Some(full) = &inc.full_list {
            let more = inc.open.saturating_sub(inc.increments.len());
            let _ = writeln!(m, "- _…and {more} more. {full}_");
        }
        let _ = writeln!(
            m,
            "\n_\"Changes since it moved\" counts the design's {} recorded change(s), newest first, back to the last \
             one that named anything scheduled for the increment or something that delivers it. Nothing is called \
             stalled._",
            inc.changes_recorded
        );
        if inc.increments_with_no_recorded_time > 0 {
            let _ = writeln!(
                m,
                "\n_The store kept no creation time for {} of the {} open increment(s): they are listed first, as \
                 the oldest, by id among themselves._",
                inc.increments_with_no_recorded_time, inc.open
            );
        }
        if inc.changes_with_no_recorded_time > 0 {
            let _ = writeln!(
                m,
                "\n_It kept none for {} of the {} change(s) either: they count as older than every change it kept \
                 one for, and a count that rests on one reads \"or more\"._",
                inc.changes_with_no_recorded_time, inc.changes_recorded
            );
        }
        let _ = writeln!(m);
    }

    if let Some(a) = &r.allocation {
        let _ = writeln!(m, "## Allocation health\n");
        match a.modularity {
            Some(v) => {
                let _ = writeln!(
                    m,
                    "Modularity **{:.2}** across {} component(s), measured over {} of them; {} misplaced \
                     capability(ies).",
                    v, a.component_count, a.components_with_coupling, a.misplaced_count
                );
            }
            None => {
                let _ = writeln!(
                    m,
                    "Modularity **not measurable**: {} of {} component(s) carry any coupling, so there is no \
                     partition to score. This is a fact about how much of the decomposition is modelled, NOT a poor \
                     result — and the 1.00 this used to print in the same situation is what let an \
                     almost-unmodelled decomposition read as perfect. {} misplaced capability(ies).",
                    a.components_with_coupling, a.component_count, a.misplaced_count
                );
            }
        }
        if a.god_components.is_empty() {
            let _ = writeln!(m, "No god-components.\n");
        } else {
            let _ = writeln!(m, "God-component(s): {}.\n", a.god_components.join(", "));
        }
    }

    if let Some(c) = &r.confirmation {
        let _ = writeln!(m, "## Confirmation\n");
        let _ = writeln!(
            m,
            "{} drifting · {} confirmed · {} unexamined (capabilities with built artifacts; unexamined = nobody has \
             ever checked the claim against reality)\n",
            c.drifting, c.confirmed, c.unexamined
        );
    }

    if !r.verification.is_empty() {
        let v = &r.verification;
        let _ = writeln!(m, "## Verification coverage\n");
        let component_clause = if v.capabilities_component_verified > 0 {
            format!(
                " ({} more at component granularity)",
                v.capabilities_component_verified
            )
        } else {
            String::new()
        };
        let _ = writeln!(
            m,
            "{}/{} capability(ies) verified{}; {}/{} artifact(s) carry a check of their own.\n",
            v.capabilities_verified,
            v.capabilities,
            component_clause,
            v.artifacts_verified,
            v.artifacts
        );
        if v.capabilities_verified > 0 {
            let _ = writeln!(
                m,
                "Of the {} verified, {} rest on a check something can re-run and {} on a claim nothing \
                 implements.\n",
                v.capabilities_verified,
                v.capabilities_verified_by_runnable_check,
                v.capabilities_verified - v.capabilities_verified_by_runnable_check
            );
        }
    }

    if let Some(frontier) = r.maturity.frontier {
        let _ = writeln!(m, "## Trajectory — function first, structure later\n");
        for b in &r.maturity.bands {
            let mark = if b.name == frontier {
                "  ← frontier"
            } else {
                ""
            };
            match b.ratio {
                Some(ratio) => {
                    let _ = writeln!(
                        m,
                        "- **{}** {:.0}% ({}/{}){}",
                        b.name,
                        ratio * 100.0,
                        b.present,
                        b.population,
                        mark
                    );
                }
                None => {
                    let _ = writeln!(m, "- **{}** — not measurable yet", b.name);
                }
            }
            if let Some(caveat) = b.caveat {
                let _ = writeln!(m, "  - _reads low when:_ {caveat}");
            }
        }
        if !r.maturity.ahead_of_frontier.is_empty() {
            let _ = writeln!(
                m,
                "\n_{} band(s) run ahead of the frontier ({}). That is the normal shape of a design that got function \
                 right first — not work done out of order._",
                r.maturity.ahead_of_frontier.len(),
                r.maturity.ahead_of_frontier.join(", ")
            );
        }
        let _ = writeln!(
            m,
            "\n_Where this design SHOULD be is deliberately not stated: a demonstrator may sit here forever and be \
             right._\n"
        );
    }

    if !r.granularity.is_empty() {
        let _ = writeln!(m, "## Granularity — what the build does not separate\n");
        for o in &r.granularity {
            let _ = writeln!(
                m,
                "- `{}`{}: realizes **{}** capabilities the design distinguishes; the median artifact realizes \
                 {:.0}. _[unusual {:.2}]_",
                o.artifact_id,
                o.location
                    .as_ref()
                    .map(|l| format!(" ({l})"))
                    .unwrap_or_default(),
                o.realizes_capabilities,
                r.granularity_median,
                o.unusual
            );
        }
        let _ = writeln!(
            m,
            "\n_Not a defect and not a size judgement — the build holds as one thing what the design holds as \
             several. Which side is wrong is yours to say._\n"
        );
    }

    if !r.surprising.is_empty() {
        let _ = writeln!(m, "## Surprising couplings\n");
        for s in &r.surprising {
            let _ = writeln!(
                m,
                "- `{}` → `{}` ({}): {}. _[surprise {:.2}]_",
                s.from_id,
                s.to_id,
                s.edge_type,
                s.reasons.join(", "),
                s.surprise
            );
        }
        if r.surprising_truncated > 0 {
            let _ = writeln!(m, "- _…and {} more._", r.surprising_truncated);
        }
        let _ = writeln!(m);
    }

    if !r.declining.is_empty() {
        let _ = writeln!(m, "## Quality drift (declining)\n");
        for d in &r.declining {
            let _ = writeln!(
                m,
                "- **{}** of `{}`: {:.2} → {:.2} over {} reading(s) _(slope {:.3})_",
                d.dimension, d.target_id, d.first_score, d.last_score, d.observation_count, d.slope
            );
        }
        if r.declining_truncated > 0 {
            let _ = writeln!(m, "- _…and {} more._", r.declining_truncated);
        }
        let _ = writeln!(m);
    }
    m
}
