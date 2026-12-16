//! `propagate_from`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `propagate_from` and
//! `propagate_change_kept`; `service.rs`, `radius_value`, `bound_radius` and `RADIUS_ROWS`).
//!
//! Three ways in, as reflow2 has them: seeds; one recorded change's id alone, which walks from what it CHANGED and
//! reads the notes on their links beside it; and `arriving_from`, a change carried on from another design, which
//! this design's own pins of it say where it enters. The reply is the summary unless `full` is asked, and is held
//! to its size by rows, each whole.
//!
//! A walk into another design is `hub`'s (interface 8). reflow2 carries one on only for a call that came through a
//! hub's address, and leaves every other reply as it was, as this one is.

use graph::Reader;
use schema::names;
use serde_json::{Map, Value, json};

use checks::reports::propagate::{
    BlastRadius, DEFAULT_DEPTH, NO_PRIOR_STATE, change_seeds, propagate_arriving,
    propagate_from as walk, stale_edge_evidence,
};

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_rows_first};
use crate::served::Given;

/// The short pointer each record no snapshot covers carries, to the one note said for them all.
const SILENT_POINTER: &str = "No prior snapshot: see stale_edge_evidence_silent_on.";

/// The lists a walk's reply withholds rows from, whole, to fit its size: the walk's own lists, and each group of
/// the redo list (reflow2's `RADIUS_ROWS`).
pub(crate) const RADIUS_ROWS: [&str; 14] = [
    "seeds",
    "stale_edge_evidence",
    "stale_edge_evidence_silent_on.seeds",
    "inferences",
    "impacted",
    "direct_ring",
    "risk_crossings",
    "across_designs",
    "redo_list.computations",
    "redo_list.decisions_and_limits",
    "redo_list.parts",
    "redo_list.quantities",
    "redo_list.models",
    "redo_list.drawings",
];

/// Room kept back for the page's `shown` and `next_offset`, which are known only once the rows are chosen.
const PAGE_FIELDS: usize = 48;

const TOOL: &str = "propagate_from";

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The arguments, as `propagate_from` reads them.
struct Asked {
    seeds: Vec<String>,
    arriving_from: Option<String>,
    interfaces: Vec<String>,
    max_depth: usize,
    full: bool,
    offset: Option<usize>,
    budget: Option<usize>,
}

impl Asked {
    fn of(given: &Given<'_>) -> Self {
        let a = &given.args;
        Asked {
            seeds: strings(a.get("seed_ids")),
            arriving_from: a
                .get("arriving_from")
                .and_then(Value::as_str)
                .filter(|f| !f.trim().is_empty())
                .map(str::to_string),
            interfaces: strings(a.get("interfaces")),
            max_depth: a
                .get("max_depth")
                .and_then(Value::as_u64)
                .map_or(DEFAULT_DEPTH, to_usize),
            full: a.get("full").and_then(Value::as_bool).unwrap_or(false),
            offset: a.get("offset").and_then(Value::as_u64).map(to_usize),
            budget: given.budget_chars.map(to_usize),
        }
    }
}

/// `propagate_from`: what a change to some records reaches.
pub(crate) fn propagate_from(given: &Given<'_>, view: &graph::View) -> Answer {
    match answer(given, view) {
        Ok(a) => a,
        Err(e) => Answer::Failure(e.to_string()),
    }
}

fn answer(given: &Given<'_>, view: &graph::View) -> Result<Answer, checks::ChecksError> {
    let asked = Asked::of(given);
    let here = given.design.id.as_str();
    if let Some(from) = &asked.arriving_from {
        if !asked.seeds.is_empty() {
            return Ok(Answer::BadArguments(
                "propagate_from: pass `seed_ids` OR `arriving_from`, not both. With `arriving_from` this \
                 design's own pins of that design say where the ripple enters."
                    .into(),
            ));
        }
        let Some(arriving) = propagate_arriving(
            view,
            &given.views.of(view),
            here,
            from,
            &asked.interfaces,
            asked.max_depth,
        )?
        else {
            let given_interfaces = if asked.interfaces.is_empty() {
                "none were given".to_string()
            } else {
                asked.interfaces.join(", ")
            };
            return Ok(Answer::data(json!({
                "arrived": false,
                "design": here,
                "arriving_from": from,
                "note": format!(
                    "Nothing in this design records a way in from '{from}': no pin of it says `part_of`, and \
                     no `uses` pin names an interface the ripple reached ({given_interfaces}). The ripple does \
                     not continue here by a recorded relation."
                ),
            })));
        };
        let mut out = match radius_value(&arriving.radius, asked.full, asked.offset) {
            Ok(v) => v,
            Err(words) => return Ok(Answer::BadArguments(words)),
        };
        if let Some(obj) = out.as_object_mut() {
            obj.insert("arrived".into(), json!(true));
            obj.insert("arriving_from".into(), json!(from));
            obj.insert("arrived_via".into(), json!(arriving.arrivals));
        }
        return Ok(Answer::data(bound_radius(out, asked.budget)));
    }
    if asked.seeds.is_empty() {
        return Ok(Answer::BadArguments(
            "propagate_from: name the `seed_ids` to walk from, or `arriving_from` (another design's id) to \
             carry a ripple on from that design."
                .into(),
        ));
    }
    let mut changes: Vec<&str> = Vec::new();
    for id in &asked.seeds {
        if view.record(names::record::CHANGE_EVENT, id)?.is_some() {
            changes.push(id);
        }
    }
    if let [change] = changes[..]
        && asked.seeds.len() == 1
    {
        return change_spread(given, view, &asked, change);
    }
    let radius = walk(
        view,
        &given.views.of(view),
        here,
        &asked.seeds,
        asked.max_depth,
    )?;
    let mut out = match radius_value(&radius, asked.full, asked.offset) {
        Ok(v) => v,
        Err(words) => return Ok(Answer::BadArguments(words)),
    };
    if !changes.is_empty()
        && let Some(obj) = out.as_object_mut()
    {
        obj.insert(
            "change_seeds_walked_as_nodes".into(),
            json!({
                "ids": changes,
                "note": "Among several seeds a ChangeEvent is walked as a node, as any seed is. Pass one \
                         ChangeEvent's id alone to read that change's blast radius from the nodes it CHANGED, \
                         with its stale edge prose.",
            }),
        );
    }
    Ok(Answer::data(bound_radius(out, asked.budget)))
}

/// One recorded change's spread: from what it CHANGED, with the notes on their links that still use words they
/// dropped (reflow2's `propagate_change_kept`).
fn change_spread(
    given: &Given<'_>,
    view: &graph::View,
    asked: &Asked,
    change: &str,
) -> Result<Answer, checks::ChecksError> {
    let seeds = change_seeds(view, change)?.unwrap_or_default();
    let radius = walk(
        view,
        &given.views.of(view),
        &given.design.id,
        &seeds,
        asked.max_depth,
    )?;
    let mut edge_prose = Map::new();
    let mut silent: Vec<&str> = Vec::new();
    for seed in &radius.seeds {
        // A failed read here must not cost the caller the spread they asked for: it rides along.
        match stale_edge_evidence(view, seed) {
            Ok(report) if report.findings.is_empty() && report.coverage_note.is_none() => {}
            Ok(mut report) if report.findings.is_empty() && report.no_prior_state => {
                silent.push(seed);
                report.coverage_note = Some(SILENT_POINTER.to_string());
                edge_prose.insert(seed.clone(), json!(report));
            }
            Ok(report) => {
                edge_prose.insert(seed.clone(), json!(report));
            }
            Err(_) => {}
        }
    }
    let mut out = match radius_value(&radius, asked.full, asked.offset) {
        Ok(v) => v,
        Err(words) => return Ok(Answer::BadArguments(words)),
    };
    if let Some(obj) = out.as_object_mut() {
        if !edge_prose.is_empty() {
            obj.insert("stale_edge_evidence".into(), Value::Object(edge_prose));
        }
        if !silent.is_empty() {
            obj.insert(
                "stale_edge_evidence_silent_on".into(),
                json!({
                    "count": silent.len(),
                    "seeds": silent,
                    "coverage_note": NO_PRIOR_STATE,
                }),
            );
        }
    }
    let mut answer = Answer::data(bound_radius(out, asked.budget));
    if let Answer::Reply(crate::answer::Reply::Data(map)) = &mut answer {
        map.insert("seeded_by_change".into(), json!(change));
    }
    Ok(answer)
}

/// The summary, or with `full` every row from `offset` on and where the page starts; an `offset` without `full`
/// is refused by name (reflow2's `radius_value`).
fn radius_value(radius: &BlastRadius, full: bool, offset: Option<usize>) -> Result<Value, String> {
    if offset.is_some() && !full {
        return Err(format!(
            "{TOOL}: `offset` pages `impacted`, which only `full: true` lists — the summary has no rows to \
             page. Pass `full: true` with it, or leave `offset` out."
        ));
    }
    if !full {
        return Ok(json!(radius.summarize()));
    }
    let mut out = json!(radius);
    let total = radius.impacted.len();
    let start = offset.unwrap_or(0).min(total);
    if let Some(rows) = out.get_mut("impacted").and_then(Value::as_array_mut) {
        rows.drain(..start);
    }
    if let Some(o) = out.as_object_mut() {
        o.insert(
            "impacted_page".into(),
            json!({"offset": start, "total": total}),
        );
    }
    Ok(out)
}

/// A walk's reply held to its size: rows first, never a row's words. Every count stays; each row withheld is named
/// by id, and a whole reply's page says how many rows it shows and where to read on (reflow2's `bound_radius`).
fn bound_radius(out: Value, budget: Option<usize>) -> Value {
    let budget = budget.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS);
    let paging = out.get("impacted_page").is_some();
    let mut out = bound_reply_rows_first(
        out,
        if paging {
            budget.saturating_sub(PAGE_FIELDS)
        } else {
            budget
        },
        "Read on with `offset` (the `impacted_page.next_offset` given) and `full: true`, read one withheld \
         row with get_node on its id, narrow with `max_depth` or fewer seeds, or raise `budget_chars`.",
        &RADIUS_ROWS,
        &["impacted"],
    );
    let shown = out.get("impacted").and_then(Value::as_array).map(Vec::len);
    if let (Some(shown), Some(page)) = (
        shown,
        out.get_mut("impacted_page").and_then(Value::as_object_mut),
    ) {
        let start = page
            .get("offset")
            .and_then(Value::as_u64)
            .map_or(0, to_usize);
        let total = page
            .get("total")
            .and_then(Value::as_u64)
            .map_or(0, to_usize);
        page.insert("shown".into(), json!(shown));
        page.insert(
            "next_offset".into(),
            if start + shown < total {
                json!(start + shown)
            } else {
                Value::Null
            },
        );
    }
    out
}
