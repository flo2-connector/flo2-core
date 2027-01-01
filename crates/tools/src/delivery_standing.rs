//! What the design does not say of how much is delivered, as a client is told it (the owner's word of 2026-12-23: a part
//! is never read as the whole; interface 10, sections 8 and 11; detailed design 11, "What a link covers, and what a check
//! did not show").
//!
//! Three things are made here, each with its sentences, once:
//!
//! - `delivery_standing`, the field of the five reports that say what is delivered (`detect_gaps`, `loop_status`,
//!   `graph_report`, `closure_report`, `arrival_delta`): the requirements that would read delivered if what
//!   satisfies them were all of it, the ones covered in part, the checks behind delivered ones that say what they
//!   did not show, the ones that rested on something a decision withdrew or on pieces marked `dropped`, and the
//!   ones that read delivered without a piece that was withdrawn or dropped. It holds the one question, asked once
//!   for each requirement, and how each answer is recorded.
//!   ones that read delivered without a piece that was withdrawn or dropped. Since 2026-12-28 it holds a second question,
//!   asked once for each function: whether one marked `planned`, whose part is built and checked, is built.
//! - `coverage_not_said`, the field of a write that left a SATISFIES link saying nothing of how much it covers.
//! - `still_does_not_show`, the field of a write that recorded a passing run on a check that says what it did not show,
//!   and said nothing of it.
//!
//! What stands how is `checks`' to know (`checks::reports::said_of_delivery`). The counts are whole however few rows are
//! listed. reflow2 0.105.0 has none of this, and where there is nothing to say no field is there.

use crate::below::Below;
use std::collections::BTreeSet;

use checks::reports::said_of_delivery::{
    Asked, HandedToAPart, Less, Planned, SaidOfDelivery, Withdrawn,
};
use checks::{ChecksError, Until};
use graph::{Link, Reader};
use schema::names;
use serde_json::{Map, Value, json};

/// The field of the reports.
pub(crate) const FIELD: &str = "delivery_standing";

/// The field of a write that drew a link.
pub(crate) const NOT_SAID: &str = "coverage_not_said";

/// The field of a write that recorded a run.
pub(crate) const STILL: &str = "still_does_not_show";

/// How many rows of each list a report shows; `detect_gaps`, where the question is asked from, shows what fits.
const LISTED: usize = 5;

/// The share of `budget_chars` the field may take on a report that is held to a size.
const SHARE: usize = 4;

/// How many lists of rows the field holds.
const LISTS: usize = 8;

/// How many characters of what a check did not show a report quotes; `get_node` on the check gives it whole.
const QUOTED: usize = 240;

/// The one question of a requirement that is not said to be covered, and how each answer is recorded.
const ASK: &str = "What satisfies each of these is built and checked, and its link does not say how much of the need it \
                   covers, so the requirement reads as not said, and not as delivered. Ask the person once for each \
                   requirement, naming its functions: is that all of it? One of them is all of it: a `satisfies` item of \
                   draw_edges with `coverage` `full`. It is a part: `partial`, and ask what is left. No one of them is, \
                   and together they are: acknowledge_gaps with the row's `together_gap_id`, the requirement and its \
                   functions as `affected_ids`, and the person's words and name. A link drawn again keeps what it \
                   holds, and one draw_edges call takes many. Never answer it from the function's own description.";

/// What is asked of a requirement covered in part.
const ASK_REST: &str = "What is built covers a part of each of these, by its own link, and nothing is said to cover all of \
                        it. Ask what is left, and either draw the function that will do it, or split the requirement with \
                        `decomposes` items of draw_edges so that each piece is delivered on its own. If the functions named \
                        are all of it together, acknowledge_gaps with the row's `together_gap_id` says so, in the \
                        person's words and name.";

/// What is said of the checks that did not show something.
const SAY: &str = "These checks pass and say what they did not show, and the requirements named read delivered on them. Say \
                   so wherever you say that one is delivered. When a later run shows it, record the run with \
                   `does_not_show` empty.";

/// What is said of a requirement that rested on something a decision withdrew.
const SAY_WITHDRAWN: &str = "Each of these rested on what the row names, and an accepted decision withdrew it: a built and \
                             checked function, the check, the file or the part that made a function so, or every requirement \
                             it was split into. What is withdrawn no longer counts, so the requirement does not read delivered. \
                             Say so. Where nothing is drawn in its place, ask what will deliver the need now, or whether \
                             the need goes too.";

/// What is said of a requirement that was split, and whose pieces are gone with some of them marked `dropped`.
const SAY_DROPPED: &str = "Each of these was split, none of its pieces stands, and the ones the row names were marked \
                           `dropped`. What is dropped no longer counts, so the requirement does not read delivered by \
                           them. Say so. Where nothing is drawn in their place, ask what will deliver the need now, or \
                           whether the need goes too. A piece that is wanted after all counts again when it is marked back \
                           to another status.";

/// What is said of a requirement that reads delivered without a piece a decision withdrew.
const SAY_WITHOUT: &str = "Each of these was split, and reads delivered by the pieces that stand: an accepted decision \
                           withdrew the pieces named, which are not delivered and are no longer needed for the whole. Say \
                           so wherever you say that one is delivered.";

/// The same, where a piece one of them reads delivered without was marked `dropped`.
const SAY_WITHOUT_DROPPED: &str = "Each of these was split, and reads delivered by the pieces that stand: an accepted \
                                   decision withdrew the pieces under `withdrawn_pieces`, and the ones under \
                                   `dropped_pieces` were marked `dropped`. None of them is delivered, and they are no \
                                   longer needed for the whole. Say so wherever you say that one is delivered.";

/// The one question of a function marked `planned` whose part is built and checked, and how each answer is recorded.
const ASK_WHETHER_BUILT: &str = "Each of these functions is marked `planned` and has no file and no passing check of its own. What is \
                                 built and checked is a part it is allocated to, and that does not say that the function \
                                 is, so it is not counted, and nothing reads delivered by it. Ask the person once for each: \
                                 is it built? It is: move its status on with set_capability_status, and it counts by its \
                                 part. It is not: acknowledge_gaps with the row's `still_planned_gap_id`, the function as \
                                 `affected_ids`, and the person's words and name; it is asked again when another of its \
                                 parts is built or checked. Never answer it from the function's own description.";

/// The one question of a requirement handed to a part and to no function, and how each answer is recorded.
const ASK_WHICH_FUNCTION: &str = "Each of these requirements is handed to a part and to no function, so nothing says what \
                                  in the part does the work. It is kept as handed to that part, and that does not deliver \
                                  it. Ask the person once for each, naming the part and the functions it has: which \
                                  function of that part meets it? One it has: a `satisfies` item of draw_edges from that \
                                  function, with `coverage`. One it has not: add_capability, and draw `allocate` and \
                                  `satisfies`. None, since the part itself meets it, as with a weight or a size: a \
                                  `satisfies` item from the part with `coverage` `full`, and it reads delivered once the \
                                  part is built and checked. Never pick the function from its name.";

/// Where the rows not listed are read.
const MORE: &str = "detect_gaps lists more of them with a larger `budget_chars`.";

/// That the call's time was used before the reading ended.
const NOT_COMPUTED: &str = "Whether what is built covers the whole of each requirement was not read: this call's time was \
                            used up. Ask again with a larger `time_budget_ms`.";

/// The line of a write that drew a link that does not say how much it covers.
const LINE: &str = "These links do not say how much of the requirement is covered, so it will read as not said, and not as \
                    delivered. Say it with `coverage`: `full`, `partial` or `planned`. The write was made as sent.";

/// The line of a write that recorded a passing run and left what the check did not show as it stood.
const STILL_LINE: &str = "This run said nothing of what the check did not show, so that still stands. If the run showed it, \
                          send `does_not_show` empty; if it did not, nothing is owed.";

/// The field for the whole design, or for the part of it in `region`, on a report held to `budget_chars` when it is held
/// to a size. `as_many_as_fit` lists every row the share holds, and otherwise five of each.
pub(crate) fn on_a_report<B: Below>(
    view: &dyn Reader,
    kept: &dyn views::Kept,
    region: Option<&BTreeSet<String>>,
    budget_chars: Option<usize>,
    as_many_as_fit: bool,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let whole = match B::said_of_delivery(view, kept, until) {
        Ok(found) => found,
        Err(ChecksError::Stopped) => return Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => return Err(e),
    };
    let share = budget_chars.map_or(usize::MAX, |b| b / SHARE);
    let most = if as_many_as_fit { usize::MAX } else { LISTED };
    Ok(match region {
        Some(region) => field(&whole.within(region), most, share),
        None => field(&whole, most, share),
    })
}

/// The field for what is scheduled for one moment: the requirements among `ids`, each question and each check whole.
#[cfg(feature = "planning")]
pub(crate) fn of_a_schedule<'a, B: Below>(
    view: &dyn Reader,
    kept: &dyn views::Kept,
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<Option<Value>, ChecksError> {
    Ok(field(
        &B::said_of_delivery_of(view, kept, ids)?,
        usize::MAX,
        usize::MAX,
    ))
}

/// A requirement as each row names it.
fn named(out: &mut Map<String, Value>, id: &str, name: Option<&str>, cut: bool) {
    out.insert("requirement_id".into(), id.into());
    if let Some(name) = name {
        out.insert("name".into(), name.into());
        if cut {
            out.insert("name_cut".into(), true.into());
        }
    }
}

/// One requirement's row.
fn row(asked: &Asked) -> Value {
    let mut out = Map::new();
    named(
        &mut out,
        &asked.requirement,
        asked.name.as_deref(),
        asked.name_cut,
    );
    let functions = asked.functions.iter().map(|f| {
        json!({
            "id": f.id,
            "says": if f.says_partial { "partial" } else { "nothing" },
            "built_and_checked": f.built_and_checked,
        })
    });
    out.insert("satisfied_by".into(), functions.collect::<Vec<_>>().into());
    out.insert("together_gap_id".into(), asked.together_id.as_str().into());
    Value::Object(out)
}

/// One function's row.
fn whether_built_row(of: &Planned) -> Value {
    let mut out = Map::new();
    out.insert("capability_id".into(), of.function.as_str().into());
    if let Some(name) = &of.name {
        out.insert("name".into(), name.as_str().into());
        if of.name_cut {
            out.insert("name_cut".into(), true.into());
        }
    }
    out.insert("parts".into(), json!(of.parts));
    if !of.requirements.is_empty() {
        out.insert("requirement_ids".into(), json!(of.requirements));
    }
    let id = of.still_planned_id.as_str();
    out.insert("still_planned_gap_id".into(), id.into());
    Value::Object(out)
}

/// One requirement's row, with the parts it is handed to and the first functions each has.
fn which_function_row(of: &HandedToAPart) -> Value {
    let mut out = Map::new();
    named(&mut out, &of.requirement, of.name.as_deref(), of.name_cut);
    let parts = of.parts.iter().map(|part| {
        let first: Vec<&String> = part.functions.iter().take(LISTED).collect();
        json!({
            "component_id": part.id,
            "function_count": part.functions.len(),
            "function_ids": first,
        })
    });
    out.insert("parts".into(), parts.collect::<Vec<_>>().into());
    Value::Object(out)
}

/// One check's row.
fn less_row(less: &Less) -> Value {
    let whole = less.does_not_show.chars().count() <= QUOTED;
    let quoted: String = less.does_not_show.chars().take(QUOTED).collect();
    let mut out = Map::new();
    out.insert("verification_id".into(), less.verification.as_str().into());
    out.insert(
        "does_not_show".into(),
        if whole {
            quoted
        } else {
            format!("{quoted}…")
        }
        .into(),
    );
    out.insert("requirement_count".into(), less.requirements.len().into());
    let first: Vec<&String> = less.requirements.iter().take(LISTED).collect();
    out.insert("requirement_ids".into(), json!(first));
    Value::Object(out)
}

/// The row of one requirement with each kind of what of it no longer counts, only where there is one; none where
/// there is none at all.
fn gone_row(of: &Withdrawn, kinds: &[(&str, &Vec<String>)]) -> Option<Value> {
    let mut out = Map::new();
    named(&mut out, &of.requirement, of.name.as_deref(), of.name_cut);
    let before = out.len();
    for (kind, ids) in kinds {
        if !ids.is_empty() {
            out.insert((*kind).into(), json!(ids));
        }
    }
    (out.len() > before).then_some(Value::Object(out))
}

/// The row of one requirement and what of it was withdrawn.
fn withdrawn_row(of: &Withdrawn) -> Option<Value> {
    gone_row(
        of,
        &[
            ("withdrawn_functions", &of.functions),
            ("withdrawn_checks", &of.checks),
            ("withdrawn_files", &of.files),
            ("withdrawn_parts", &of.parts),
            ("withdrawn_pieces", &of.pieces),
        ],
    )
}

/// The row of one requirement and which of its pieces were dropped.
fn dropped_row(of: &Withdrawn) -> Option<Value> {
    gone_row(of, &[("dropped_pieces", &of.dropped_pieces)])
}

/// The row of one requirement and which pieces it reads delivered without.
fn without_row(of: &Withdrawn) -> Option<Value> {
    gone_row(
        of,
        &[
            ("withdrawn_pieces", &of.pieces),
            ("dropped_pieces", &of.dropped_pieces),
        ],
    )
}

/// The field, from what is not said; none when there is nothing to say. Rows are taken off the end of the longest list
/// until the field fits `share`, and every count stays whole.
fn field(found: &SaidOfDelivery, most: usize, share: usize) -> Option<Value> {
    if found.is_empty() {
        return None;
    }
    let rows: [Vec<Value>; LISTS] = [
        found.not_said.iter().map(row).collect(),
        found.in_part.iter().map(row).collect(),
        found.shows_less.iter().map(less_row).collect(),
        found.withdrawn.iter().filter_map(withdrawn_row).collect(),
        found.withdrawn.iter().filter_map(dropped_row).collect(),
        found
            .delivered_without
            .iter()
            .filter_map(without_row)
            .collect(),
        found.whether_built.iter().map(whether_built_row).collect(),
        found
            .which_function
            .iter()
            .map(which_function_row)
            .collect(),
    ];
    let sizes = rows
        .each_ref()
        .map(|list| list.iter().map(|r| r.to_string().len()).collect::<Vec<_>>());
    let mut shown = rows.each_ref().map(|list| list.len().min(most));
    let frame = made(found, &rows, [0; LISTS]).to_string().len();
    let mut size = frame
        + (0..LISTS)
            .map(|n| sizes[n][..shown[n]].iter().sum::<usize>())
            .sum::<usize>();
    while size > share {
        let Some(longest) = (0..LISTS)
            .filter(|n| shown[*n] > 0)
            .max_by_key(|n| shown[*n])
        else {
            break;
        };
        shown[longest] -= 1;
        size -= sizes[longest][shown[longest]];
    }
    Some(made(found, &rows, shown))
}

fn made(found: &SaidOfDelivery, rows: &[Vec<Value>; LISTS], shown: [usize; LISTS]) -> Value {
    let mut out = Map::new();
    let list = |n: usize, says: (&str, &str), pieces: Option<&BTreeSet<String>>| {
        let mut part = Map::new();
        part.insert("count".into(), rows[n].len().into());
        if let Some(pieces) = pieces.filter(|p| !p.is_empty()) {
            // Not asked of: the question is about their pieces, which are rows of their own.
            let first: Vec<&String> = pieces.iter().take(LISTED).collect();
            part.insert(
                "waiting_on_their_pieces".into(),
                json!({"count": pieces.len(), "requirement_ids": first}),
            );
        }
        if !rows[n].is_empty() {
            part.insert("items".into(), rows[n][..shown[n]].to_vec().into());
            if shown[n] < rows[n].len() {
                part.insert("not_shown".into(), (rows[n].len() - shown[n]).into());
                part.insert("full_list".into(), MORE.into());
            }
            part.insert(says.0.into(), says.1.into());
        }
        Value::Object(part)
    };
    if !rows[0].is_empty() || !found.not_said_through_pieces.is_empty() {
        out.insert(
            "not_said".into(),
            list(0, ("ask", ASK), Some(&found.not_said_through_pieces)),
        );
    }
    if !rows[1].is_empty() || !found.in_part_through_pieces.is_empty() {
        out.insert(
            "in_part".into(),
            list(1, ("ask", ASK_REST), Some(&found.in_part_through_pieces)),
        );
    }
    if !rows[2].is_empty() {
        out.insert("checks_that_show_less".into(), list(2, ("say", SAY), None));
    }
    if !rows[3].is_empty() {
        out.insert("withdrawn".into(), list(3, ("say", SAY_WITHDRAWN), None));
    }
    if !rows[4].is_empty() {
        out.insert("dropped".into(), list(4, ("say", SAY_DROPPED), None));
    }
    if !rows[5].is_empty() {
        let dropped = |of: &Withdrawn| !of.dropped_pieces.is_empty();
        let say = match found.delivered_without.iter().any(dropped) {
            true => SAY_WITHOUT_DROPPED,
            false => SAY_WITHOUT,
        };
        out.insert("delivered_without".into(), list(5, ("say", say), None));
    }
    if !rows[6].is_empty() {
        out.insert(
            "whether_built".into(),
            list(6, ("ask", ASK_WHETHER_BUILT), None),
        );
    }
    if !rows[7].is_empty() {
        out.insert(
            "which_function".into(),
            list(7, ("ask", ASK_WHICH_FUNCTION), None),
        );
    }
    if found.links_saying_nothing > 0 {
        out.insert(
            "links_saying_nothing".into(),
            json!({
                "count": found.links_saying_nothing,
                "from_functions_not_built_and_checked": found.links_from_functions_not_done,
            }),
        );
    }
    Value::Object(out)
}

/// Put `coverage_not_said` on a write's reply when a link it wrote satisfies a requirement and does not say how much of
/// it: how many, the first five, and the line. A link to anything but a requirement is not asked of: only a requirement
/// reads delivered.
pub(crate) fn on_a_write<'a>(
    reader: &dyn Reader,
    links: impl IntoIterator<Item = &'a Link>,
    reply: &mut Map<String, Value>,
) {
    let mut silent = BTreeSet::new();
    for link in links {
        if kinds::typed_links::says_nothing_of_coverage(link)
            // A read that fails is no reason to leave the link out: the write fails with it.
            && !matches!(reader.record(names::record::REQUIREMENT, &link.to), Ok(None))
        {
            silent.insert(kinds::common::drawn::sentence(
                &link.from,
                &link.link_type,
                &link.to,
            ));
        }
    }
    if silent.is_empty() {
        return;
    }
    let first: Vec<&String> = silent.iter().take(LISTED).collect();
    reply.insert(
        NOT_SAID.into(),
        json!({"count": silent.len(), "links": first, "line": LINE}),
    );
}

/// Put `still_does_not_show` on a write's reply when a passing run was recorded and what the check did not show stands
/// as it was.
pub(crate) fn still(reply: &mut Map<String, Value>, says: Option<&str>) {
    if let Some(says) = says {
        reply.insert(
            STILL.into(),
            json!({"does_not_show": says, "line": STILL_LINE}),
        );
    }
}

#[cfg(test)]
mod tests {
    use checks::reports::said_of_delivery::AFunction;

    use super::*;

    /// The sentences the interface gives under a heading of section 11, each in a block of its own, in its order.
    fn the_interfaces_sentences(heading: &str) -> Vec<String> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let document = std::fs::read_to_string(path).expect("interface 10");
        let heading = format!("\n### {heading}\n");
        let part = &document[document.find(&heading).expect("the part") + heading.len()..];
        let part = &part[..part.find("\n### ").unwrap_or(part.len())];
        part.split("```text\n")
            .skip(1)
            .map(|rest| rest.split("\n```").next().unwrap().to_string())
            .collect()
    }

    #[test]
    fn the_sentences_are_the_interfaces_word_for_word() {
        assert_eq!(
            the_interfaces_sentences(
                "The reports of what is delivered: the reply field `delivery_standing`"
            ),
            [
                ASK,
                ASK_REST,
                SAY,
                SAY_WITHDRAWN,
                SAY_DROPPED,
                SAY_WITHOUT,
                SAY_WITHOUT_DROPPED,
                ASK_WHETHER_BUILT,
                ASK_WHICH_FUNCTION,
                MORE,
                NOT_COMPUTED
            ]
        );
        assert_eq!(
            the_interfaces_sentences(
                "A write that draws a link: the reply field `coverage_not_said`"
            ),
            [LINE]
        );
        assert_eq!(
            the_interfaces_sentences(
                "The recording of a run: the reply field `still_does_not_show`"
            ),
            [STILL_LINE]
        );
    }

    /// Every call the sentences name is one a client can make, and the arguments are those it takes.
    #[test]
    fn what_the_sentences_name_is_served() {
        for tool in [
            "draw_edges",
            "acknowledge_gaps",
            "detect_gaps",
            "set_capability_status",
            "add_capability",
        ] {
            assert!(
                crate::list::captured_entry(tool).is_some(),
                "{tool} is not served"
            );
        }
        let takes = crate::link_tools::schema_of("satisfies").expect("draw_edges runs it");
        let values = &takes["properties"]["coverage"]["enum"];
        for value in ["full", "partial", "planned"] {
            assert!(LINE.contains(&format!("`{value}`")));
            assert!(
                values.as_array().unwrap().contains(&json!(value)),
                "{value}"
            );
        }
        for item in ["decomposes", "allocate"] {
            assert!(crate::link_tools::schema_of(item).is_some(), "{item}");
        }
    }

    fn many(n: usize) -> SaidOfDelivery {
        let asked = |n: usize| Asked {
            requirement: format!("req:{n:03}"),
            name: Some(format!("The need {n}")),
            name_cut: false,
            functions: vec![AFunction {
                id: format!("cap:{n:03}"),
                says_partial: false,
                built_and_checked: true,
            }],
            together_id: format!("gap:{n:016x}"),
        };
        SaidOfDelivery {
            not_said: (0..n).map(asked).collect(),
            links_saying_nothing: n,
            ..SaidOfDelivery::default()
        }
    }

    /// Hundreds of links that say nothing are one count and a few rows, held to a share of the reply, and never fewer than
    /// are said to be left out.
    #[test]
    fn hundreds_of_questions_are_a_count_and_a_few_rows() {
        let found = many(400);
        let five = field(&found, LISTED, usize::MAX).unwrap();
        assert_eq!(five["not_said"]["count"], 400);
        assert_eq!(five["not_said"]["items"].as_array().unwrap().len(), 5);
        assert_eq!(five["not_said"]["not_shown"], 395);
        assert_eq!(five["not_said"]["items"][0]["requirement_id"], "req:000");
        assert_eq!(five["links_saying_nothing"]["count"], 400);
        for share in [0, 1_500, 6_000, 30_000] {
            let held = field(&found, usize::MAX, share).unwrap();
            let rows = held["not_said"]["items"].as_array().unwrap().len();
            assert_eq!(held["not_said"]["count"], 400);
            assert_eq!(held["not_said"]["not_shown"], 400 - rows);
            assert_eq!(held["not_said"]["ask"], ASK);
            let size = held.to_string().len();
            assert!(rows == 0 || size <= share + 200, "{share}: {size}");
            assert!(share < 6_000 || rows > 5, "{share}: {rows}");
        }
        assert_eq!(field(&SaidOfDelivery::default(), LISTED, usize::MAX), None);
    }
}
