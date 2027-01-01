//! `propagate_from`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `propagate_from` and
//! `propagate_change_kept`; `service.rs`, `radius_value`, `bound_radius` and `RADIUS_ROWS`).
//!
//! Three ways in, as reflow2 has them: seeds; one recorded change's id alone, which walks from what it CHANGED and
//! reads the notes on their links beside it; and `arriving_from`, a change carried on from another design, which
//! this design's own pins of it say where it enters. The reply is the summary unless `full` is asked, and is held
//! to its size by rows, each whole.
//!
//! A walk into another design is `hub`'s (interface 8), and `callpath` carries it: on a call that came through a hub's
//! address the walk of this design is made first ([`set_out`]), carried on once the design is let go, and handed to
//! the handler with what it was carried into ([`Carried`]). The handler puts that on the reply, under `across_designs`
//! and among `boundary_crossings`, before the reply is held to its size, as reflow2 does. On any other call it is
//! handed nothing, walks its design itself, and the reply says nothing of another.
//!
//! One field of the reply is flo2-core's own, `increments_reached`: the open increments the walk's radius reaches
//! (interface 10, section 11; detailed design 11, "An added field on the reply of a tool that reads"). Each way in
//! that ends in a walk puts it on last, once the reply has been held to its size, so it is made from the whole walk
//! and counted in no size. On a design with no open increment it is absent and the reply is reflow2's. The walk of each
//! other design under `across_designs` holds the same field, on the same terms.
//!
//! Another is `works_within`: the part each function the change starts from is given to, what that part may use and its
//! interfaces, so that who makes the change keeps to them (interface 10, section 11). It is put on after the reply was held
//! to its size too, with a size of its own, and a change that enters from another design holds none.

use crate::below::Below;
use graph::CommitView;
use graph::Reader;
use schema::names;
use serde_json::{Map, Value, json};
use views::Results;

use checks::plans::IncrementsReached;
use checks::reports::propagate::{BlastRadius, DEFAULT_DEPTH, NO_PRIOR_STATE};

use hub::walk::{Across, Carried, Reached, Walkable};

use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_rows_first, chars_of};
use crate::answer::{Answer, Reply};
use crate::assemble::Assembled;
use crate::looked::{DID_NOT_LOOK, did_not_look};
use crate::served::GivenOf;
use crate::works_within;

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

/// The field flo2-core adds to the reply: the open increments the walk's radius reaches.
const INCREMENTS_REACHED: &str = "increments_reached";

/// The field a hub's other designs the change goes on into stand under.
const ACROSS_DESIGNS: &str = "across_designs";

/// The field as a client is shown it: how many open increments the radius reaches, each named as a recorded
/// change's list names one, and how many records the radius holds. It holds these three members and no other.
fn increments_field(reached: &IncrementsReached) -> Value {
    let mut field = Map::new();
    field.insert("count".into(), reached.reached.len().into());
    field.insert(
        "items".into(),
        reached
            .reached
            .iter()
            .map(crate::increment::named)
            .collect(),
    );
    field.insert("records_in_radius".into(), reached.records_in_radius.into());
    Value::Object(field)
}

/// A walk's reply, held to its size, with the open increments the walk's radius reaches put on it: asked of
/// `checks` with the walk's whole answer, whatever the reply shows of it, and with the kept results of the view,
/// where the ids that touch each open increment are held from one call to the next. On a design with no open
/// increment the reply is left as it is.
fn with_increments(out: Value, walked: &Reached, across: Option<&Across>) -> Answer {
    let mut answer = Answer::data(out);
    let Answer::Reply(Reply::Data(map)) = &mut answer else {
        return answer;
    };
    if let Some(reached) = &walked.increments {
        map.insert(INCREMENTS_REACHED.into(), increments_field(reached));
    }
    // The rows left are the first of them: a reply held to its size gives rows up from the end.
    let rows = map.get_mut(ACROSS_DESIGNS).and_then(Value::as_array_mut);
    let entries = across.into_iter().flat_map(|a| &a.entries);
    for (row, entry) in rows.into_iter().flatten().zip(entries) {
        if let Some(reached) = &entry.increments
            && let Some(radius) = row.get_mut("radius").and_then(Value::as_object_mut)
        {
            radius.insert(INCREMENTS_REACHED.into(), increments_field(reached));
        }
    }
    answer
}

/// How many characters of a reply its size is held to: all but [`INCREMENTS_REACHED`], here and in each other design's
/// radius, and [`works_within::FIELD`], which are outside the size a reply is held to. For `callpath`, which holds a reply through a hub to its size
/// again with what the hub adds.
pub fn size_held(reply: &Value) -> usize {
    let mut reply = reply.clone();
    if let Some(top) = reply.as_object_mut() {
        top.remove(INCREMENTS_REACHED);
        top.remove(works_within::FIELD);
        let rows = top.get_mut(ACROSS_DESIGNS).and_then(Value::as_array_mut);
        for row in rows.into_iter().flatten() {
            if let Some(radius) = row.get_mut("radius").and_then(Value::as_object_mut) {
                radius.remove(INCREMENTS_REACHED);
            }
        }
    }
    chars_of(&reply)
}

/// The walk of one design, with the open increments it reaches. A reading of either that fails fails the walk.
fn walked<B: Below>(
    view: &dyn CommitView,
    views: &dyn Results,
    here: &str,
    seeds: &[String],
    max_depth: usize,
) -> Result<Reached, checks::ChecksError> {
    let kept = views.kept_of(view);
    let radius = B::propagate_from(view, &*kept, here, seeds, max_depth)?;
    let increments = crate::on_planning::reached::<B>(view, &*kept, &radius)?;
    Ok(Reached { radius, increments })
}

/// What the walk of a hub's other designs asks of an open one.
impl<B: Below> Walkable for Assembled<B> {
    fn kept_references(
        &self,
        view: &B::View,
    ) -> Result<Vec<checks::far::Reference>, graph::GraphError> {
        super::far::every_reference::<B>(view)
    }

    fn walk(
        &self,
        view: &B::View,
        seeds: &[String],
        max_depth: usize,
    ) -> Result<Reached, checks::ChecksError> {
        walked::<B>(view, self.views(), &self.id(), seeds, max_depth)
    }
}

/// The walk a call of `propagate_from` makes of `design`, before it is carried on into the hub's others; `arg` gives an
/// argument by its name. `None` when nothing is carried on: a change arriving from another design, whose walk stays in
/// this one as reflow2's does, and a call the handler refuses. Fails with the words of a reading that failed.
pub fn set_out<'a, B: Below>(
    design: &Assembled<B>,
    view: &B::View,
    arg: impl Fn(&str) -> Option<&'a Value>,
) -> Result<Option<Carried>, String> {
    let asked = Asked::of(arg);
    if asked.arriving_from.is_some() || asked.seeds.is_empty() || asked.offset_alone() {
        return Ok(None);
    }
    let walked = changes_among(view, &asked.seeds).and_then(|changes| {
        let change = asked.one_change(&changes);
        walk_out::<B>(view, design.views(), &design.id(), &asked, change)
    });
    match walked {
        Ok(from) => Ok(Some(Carried::starting(from))),
        Err(e) => Err(e.to_string()),
    }
}

/// The walk from the seeds given, or, of one recorded change alone, from what it CHANGED.
fn walk_out<B: Below>(
    view: &dyn CommitView,
    views: &dyn Results,
    here: &str,
    asked: &Asked,
    change: Option<&str>,
) -> Result<Reached, checks::ChecksError> {
    let changed = match change {
        Some(change) => B::change_seeds(view, change)?,
        None => None,
    };
    let seeds = changed.as_ref().unwrap_or(&asked.seeds);
    walked::<B>(view, views, here, seeds, asked.max_depth)
}

/// The seeds that are recorded changes.
fn changes_among<'a>(
    view: &dyn Reader,
    seeds: &'a [String],
) -> Result<Vec<&'a str>, checks::ChecksError> {
    let mut changes = Vec::new();
    for id in seeds {
        if view.record(names::record::CHANGE_EVENT, id)?.is_some() {
            changes.push(id.as_str());
        }
    }
    Ok(changes)
}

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
}

impl Asked {
    fn of<'a>(arg: impl Fn(&str) -> Option<&'a Value>) -> Self {
        Asked {
            seeds: strings(arg("seed_ids")),
            arriving_from: arg("arriving_from")
                .and_then(Value::as_str)
                .filter(|f| !f.trim().is_empty())
                .map(str::to_string),
            interfaces: strings(arg("interfaces")),
            max_depth: arg("max_depth")
                .and_then(Value::as_u64)
                .map_or(DEFAULT_DEPTH, to_usize),
            full: arg("full").and_then(Value::as_bool).unwrap_or(false),
            offset: arg("offset").and_then(Value::as_u64).map(to_usize),
        }
    }

    /// An offset, and not the whole it pages: refused by name (reflow2's `radius_value`).
    fn offset_alone(&self) -> bool {
        self.offset.is_some() && !self.full
    }

    /// The recorded change the call asks about, of the `changes` among its seeds: the one seed it gave.
    fn one_change<'a>(&self, changes: &[&'a str]) -> Option<&'a str> {
        match changes {
            [change] if self.seeds.len() == 1 => Some(change),
            _ => None,
        }
    }
}

/// `propagate_from`: what a change to some records reaches. `carried` is the walk of this design and what it was carried
/// into, on a call that came through a hub's address and set out on one.
pub(crate) fn propagate_from<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    carried: Option<&Carried>,
) -> Answer {
    match answer(given, view, carried) {
        Ok(a) => a,
        Err(e) => Answer::Failure(e.to_string()),
    }
}

fn answer<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    carried: Option<&Carried>,
) -> Result<Answer, checks::ChecksError> {
    let asked = Asked::of(|name| given.args.get(name));
    let budget = given.budget_chars.map(to_usize);
    let here = given.design.id.as_str();
    if let Some(from) = &asked.arriving_from {
        if !asked.seeds.is_empty() {
            return Ok(Answer::BadArguments(
                "propagate_from: pass `seed_ids` OR `arriving_from`, not both. With `arriving_from` this \
                 design's own pins of that design say where the ripple enters."
                    .into(),
            ));
        }
        let kept = given.views.kept_of(view);
        let Some(arriving) =
            B::propagate_arriving(view, &*kept, here, from, &asked.interfaces, asked.max_depth)?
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
        if asked.offset_alone() {
            return Ok(offset_refused());
        }
        let mut out = radius_value(&arriving.radius, &asked);
        if let Some(obj) = out.as_object_mut() {
            obj.insert("arrived".into(), json!(true));
            obj.insert("arriving_from".into(), json!(from));
            obj.insert("arrived_via".into(), json!(arriving.arrivals));
        }
        let walked = Reached {
            increments: crate::on_planning::reached::<B>(view, &*kept, &arriving.radius)?,
            radius: arriving.radius,
        };
        let mut out = bound_radius(out, budget);
        if let (Some(field), Some(obj)) = (
            not_looked_from(&walked.radius, None, &[]),
            out.as_object_mut(),
        ) {
            obj.insert(DID_NOT_LOOK.into(), field);
        }
        return Ok(with_increments(out, &walked, None));
    }
    if asked.seeds.is_empty() {
        return Ok(Answer::BadArguments(
            "propagate_from: name the `seed_ids` to walk from, or `arriving_from` (another design's id) to \
             carry a ripple on from that design."
                .into(),
        ));
    }
    if asked.offset_alone() {
        return Ok(offset_refused());
    }
    let changes = changes_among(view, &asked.seeds)?;
    let the_change = asked.one_change(&changes);
    let made;
    let (from, across) = match carried {
        Some(carried) => (&carried.from, Some(&carried.across)),
        None => {
            made = walk_out::<B>(view, given.views, here, &asked, the_change)?;
            (&made, None)
        }
    };
    let mut out = radius_value(&from.radius, &asked);
    if let Some(obj) = out.as_object_mut() {
        if the_change.is_some() {
            stale_wording::<B>(view, &from.radius.seeds, obj);
        } else if !changes.is_empty() {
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
        if let Some(across) = across {
            carried_into(across, obj);
        }
    }
    let mut out = bound_radius(out, budget);
    if let (Some(change), Some(obj)) = (the_change, out.as_object_mut()) {
        obj.insert("seeded_by_change".into(), json!(change));
    }
    if let (Some(field), Some(obj)) = (
        not_looked_from(&from.radius, the_change, &changes),
        out.as_object_mut(),
    ) {
        obj.insert(DID_NOT_LOOK.into(), field);
    }
    let within = works_within::of_a_change::<B>(
        view,
        &*given.views.kept_of(view),
        &from.radius.seeds,
        budget.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS),
    )?;
    if let (Some(field), Some(obj)) = (within, out.as_object_mut()) {
        obj.insert(works_within::FIELD.into(), field);
    }
    Ok(with_increments(out, from, across))
}

/// What is said of what the walk set out from and nothing joins to anything.
const UNLINKED: &str = "No link that a change is followed along joins these to another record, so what a change to them affects is not \
                        known: that nothing was reached from them does not say that nothing is affected. Ask what each one \
                        depends on and what it serves and draw the links, or name the parts it is made of, and ask again.";

/// What is said of a recorded change that names nothing it changed.
const NOTHING_CHANGED: &str = "This change names nothing that it changed, so there was nowhere to set out from. Send \
                               `add_change_event` again with its id and what it touched in `affected`, and ask again.";

/// What the call named and the walk could not set out from, where there is any: an empty reach is then not read as a change
/// that affects nothing. The `others` are the recorded changes walked as records, of which the reply says what to do instead.
fn not_looked_from(radius: &BlastRadius, change: Option<&str>, others: &[&str]) -> Option<Value> {
    if let (Some(change), true) = (change, radius.seeds.is_empty()) {
        return Some(did_not_look(&[change.to_string()], NOTHING_CHANGED));
    }
    let of: Vec<String> = radius
        .unlinked_seeds
        .iter()
        .filter(|id| !others.contains(&id.as_str()))
        .cloned()
        .collect();
    (!of.is_empty()).then(|| did_not_look(&of, UNLINKED))
}

/// What a walk was carried into, put on its reply before that is held to its size (reflow2's `carry_walk_on`): each
/// design under `across_designs`, and the references it went on through among `boundary_crossings`. A design not reached
/// in time is named beside them, where no size withholds it.
fn carried_into(across: &Across, out: &mut Map<String, Value>) {
    if let Some(Value::Array(named)) = out.get_mut("boundary_crossings") {
        named.extend(across.crossings.iter().map(|id| json!(id)));
    }
    let rows = across.entries.iter().map(|entry| entry.row.clone());
    out.insert(ACROSS_DESIGNS.into(), rows.collect());
    if let Some(time) = &across.time {
        out.insert("not_reached".into(), json!(across.not_reached));
        out.insert("time_budget".into(), time.clone());
    }
}

/// Beside one recorded change's spread, which starts from the records it CHANGED: the notes on their links that still
/// use words they dropped (reflow2's `propagate_change_kept`).
fn stale_wording<B: Below>(view: &dyn Reader, seeds: &[String], out: &mut Map<String, Value>) {
    let mut edge_prose = Map::new();
    let mut silent: Vec<&str> = Vec::new();
    for seed in seeds {
        // A failed read here must not cost the caller the spread they asked for: it rides along.
        match B::stale_edge_evidence(view, seed) {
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
    if !edge_prose.is_empty() {
        out.insert("stale_edge_evidence".into(), Value::Object(edge_prose));
    }
    if !silent.is_empty() {
        out.insert(
            "stale_edge_evidence_silent_on".into(),
            json!({
                "count": silent.len(),
                "seeds": silent,
                "coverage_note": NO_PRIOR_STATE,
            }),
        );
    }
}

/// The refusal of an `offset` without `full`.
fn offset_refused() -> Answer {
    Answer::BadArguments(format!(
        "{TOOL}: `offset` pages `impacted`, which only `full: true` lists — the summary has no rows to \
         page. Pass `full: true` with it, or leave `offset` out."
    ))
}

/// The summary, or with `full` every row from `offset` on and where the page starts (reflow2's `radius_value`).
fn radius_value(radius: &BlastRadius, asked: &Asked) -> Value {
    if !asked.full {
        return json!(radius.summarize());
    }
    let mut out = json!(radius);
    let total = radius.impacted.len();
    let start = asked.offset.unwrap_or(0).min(total);
    if let Some(rows) = out.get_mut("impacted").and_then(Value::as_array_mut) {
        rows.drain(..start);
    }
    if let Some(o) = out.as_object_mut() {
        o.insert(
            "impacted_page".into(),
            json!({"offset": start, "total": total}),
        );
    }
    out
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

#[cfg(test)]
mod tests {
    use checks::plans::Open;

    use super::*;

    fn one() -> Open {
        Open {
            epoch_id: "epoch:one".into(),
            name: "The first increment".into(),
            name_cut: false,
        }
    }

    #[test]
    fn the_field_holds_three_members_and_an_empty_list_when_none_is_reached() {
        let field = increments_field(&IncrementsReached {
            reached: Vec::new(),
            records_in_radius: 1,
        });
        assert_eq!(
            field,
            json!({"count": 0, "items": [], "records_in_radius": 1})
        );
        let cut = Open {
            name_cut: true,
            ..one()
        };
        // A radius of any size holds the same three members: no fourth says that something was not read.
        let field = increments_field(&IncrementsReached {
            reached: vec![one(), cut],
            records_in_radius: 10_003,
        });
        let members: Vec<&String> = field.as_object().expect("an object").keys().collect();
        assert_eq!(members, ["count", "items", "records_in_radius"]);
        assert_eq!(field["count"], json!(2));
        assert_eq!(field["records_in_radius"], json!(10_003));
        assert_eq!(
            field["items"][0],
            json!({"epoch_id": "epoch:one", "name": "The first increment"})
        );
        assert_eq!(field["items"][1]["name_cut"], json!(true));
        assert!(field["items"][0].get("name_cut").is_none());
    }
}
