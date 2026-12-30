//! `graph_report`'s argument `page`: one file that shows a design and the designs it pins to a person who has no program and
//! no account (interface 10, section 11, "`graph_report`: the argument `page`"; detailed design 11). flo2-core's own, on the
//! owner's word of 2026-12-28.
//!
//! What a page is drawn from is read by `hub::picture` and handed over by `callpath` when it is asked for here, after the
//! arguments are looked at. This module says what of it goes on the page, writes the file, and answers with what is on it.
//!
//! **The designs' content stands apart from the drawing** ([`DATA`]): one block of JSON, which another program's drawing can
//! take over, beside a template (`page.html`) that fetches nothing. The template draws every word of a design as text, never
//! as markup, and the block is written so that no word of a design can end it.
//!
//! **What a design says is not meant for everybody**, so the person says what goes on a page: the picture alone unless `lists`
//! names more, and nothing `leave_out` names. A name in it that is nothing on the page is refused, since a slip of the pen
//! would put on the page what was meant to be held back.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use checks::reports::drawn::{Drawn, Said};
use hub::picture::{Picture, Read, Shown};
use hub::place::Stands;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::below::Below;
use crate::exported_file;
use crate::on_exchange::{on_disk, path_not_served};
use crate::open_now::{STILL_FOR, days_before};
use crate::served::{AsksForAPicture, Files, GivenOf};

/// The argument, and the field of the reply.
pub(crate) const PAGE: &str = "page";

/// What a page flo2-core wrote starts with, by which it knows one.
const STARTS: &str = "<!doctype html>\n<!-- flo2-core page 1 -->";
/// Where the content of the designs starts and ends in it.
const DATA: &str = "<script type=\"application/json\" id=\"designs\">";
const DATA_ENDS: &str = "</script>";

const TEMPLATE: &str = include_str!("page.html");

/// The refusal of `page` beside another argument.
const ALONE: &str = "graph_report: `page` writes a page and answers with what is on it; no other argument shapes it. Pass \
                     `page` alone. Nothing was written.";

/// The way on, where no path is served.
const ROUTE: &str =
    "a page is written by flo2-core on a person's own machine, where the design or its export is.";

/// How many places a reply names that still name something left out.
const NAMED_AT_MOST: usize = 10;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    path: String,
    #[serde(default)]
    lists: Vec<Asks>,
    #[serde(default)]
    leave_out: Vec<String>,
}

/// What `lists` may ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Asks {
    Decisions,
    Requirements,
    Rules,
    /// How each design stands: counts, and no list of records.
    Standing,
}

impl Asks {
    fn list(self) -> Option<List> {
        match self {
            Asks::Decisions => Some(List::Decisions),
            Asks::Requirements => Some(List::Requirements),
            Asks::Rules => Some(List::Rules),
            Asks::Standing => None,
        }
    }
}

/// The name of `lists` that asks how each design stands, and the field that says it.
const STANDING: &str = "standing";

/// A list a page may hold of each design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum List {
    Decisions,
    Requirements,
    Rules,
}

impl List {
    const EVERY: [List; 3] = [List::Decisions, List::Requirements, List::Rules];

    fn name(self) -> &'static str {
        match self {
            List::Decisions => "decisions",
            List::Requirements => "requirements",
            List::Rules => "rules",
        }
    }

    fn of(self, drawn: &Drawn) -> &Vec<Said> {
        match self {
            List::Decisions => &drawn.decided,
            List::Requirements => &drawn.required,
            List::Rules => &drawn.ruled,
        }
    }

    fn of_mut(self, drawn: &mut Drawn) -> &mut Vec<Said> {
        match self {
            List::Decisions => &mut drawn.decided,
            List::Requirements => &mut drawn.required,
            List::Rules => &mut drawn.ruled,
        }
    }
}

/// `graph_report` with `page`, whose value is `asked`.
pub(crate) fn page<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    asked: &Value,
    picture: AsksForAPicture<'_>,
) -> Answer {
    let others = given
        .args
        .iter()
        .any(|(name, value)| name != PAGE && !matches!(value, Value::Null | Value::Bool(false)));
    if others || given.budget_chars.is_some() {
        return Answer::BadArguments(ALONE.into());
    }
    let asked: Asked = match serde_json::from_value(asked.clone()) {
        Ok(asked) => asked,
        Err(e) => return Answer::BadArguments(format!("graph_report: `page`: {e}")),
    };
    let path = asked.path.trim();
    if path.is_empty() {
        return Answer::BadArguments(
            "graph_report: `page.path` is empty: say where the page goes, for example `hub.html`. Nothing was written."
                .into(),
        );
    }
    match given.files {
        Files::Served => {}
        Files::NotServed => {
            return Answer::BadArguments(path_not_served("page.path", path, ROUTE));
        }
        Files::ReadOnly => {
            return Answer::NotAllowed(format!(
                "READ-ONLY: `graph_report` with `page` would write {path}, and nothing may be written on this call, in \
                 the design or on disk. Either flo2-core was started with --read-only, or `member` named a design that \
                 is read from its export here. Ask for the page of the design flo2-core was started on, which shows \
                 each design it pins too, without --read-only. No file was written."
            ));
        }
    }
    let target = on_disk(given, path);
    let before = match what_is_there(&target, path) {
        Ok(before) => before,
        Err(refusal) => return Answer::BadArguments(refusal),
    };
    let standing = asked.lists.contains(&Asks::Standing);
    let mut picture = match picture(standing) {
        Ok(picture) => picture,
        Err(why) => return Answer::Failure(why),
    };
    let lists: BTreeSet<List> = asked.lists.iter().filter_map(|asks| asks.list()).collect();
    let left_out = match leave_out(&mut picture, &asked.leave_out) {
        Ok(left_out) => left_out,
        Err(refusal) => return Answer::BadArguments(refusal),
    };
    for shown in &mut picture.designs {
        if let Read::Yes(drawn, _) = &mut shown.read {
            for list in List::EVERY.iter().filter(|list| !lists.contains(list)) {
                list.of_mut(drawn).clear();
            }
        }
    }
    let named_still = named_still(&picture, &left_out);
    let mut names: Vec<&str> = lists.iter().map(|list| list.name()).collect();
    let mut designs: Vec<Value> = picture
        .designs
        .iter()
        .map(|shown| shown_as(shown, &lists))
        .collect();
    if standing {
        names.push(STANDING);
        let still_since = days_before(&given.today, STILL_FOR);
        for (design, shown) in designs.iter_mut().zip(&picture.designs) {
            if matches!(shown.read, Read::Yes(..)) {
                let stands = shown.stands.as_deref();
                design[STANDING] = json!(stands.map(|stands| stands_as(stands, &still_since)));
            }
        }
        // The file of the design the call runs on alone: an export does not say which store it came from. Where the file is
        // names a place on this machine, and is not said.
        match exported_file::on_the_loop(given, view) {
            Ok(Some(file)) => {
                if let Some(own) = designs.first_mut() {
                    own[exported_file::FIELD] = exported_file::standing_of(&file).clone();
                }
            }
            Ok(None) => {}
            Err(why) => return Answer::Failure(why.to_string()),
        }
    }
    let data = json!({
        "version": 1,
        "made_on": given.today,
        "made_by": format!("flo2-core {}", given.session.program_version),
        "of": given.design.id,
        "lists": names,
        "left_out": left_out.len(),
        "designs": designs,
    });
    let title = picture.designs.first().map_or("", |shown| &shown.name);
    let text = written(title, &data);
    if let Err(e) = std::fs::write(&target, &text) {
        return Answer::Failure(format!("cannot write the page to {path}: {e}"));
    }
    let mut reply = Map::new();
    reply.insert("path".into(), json!(path));
    reply.insert("bytes".into(), json!(text.len()));
    reply.insert("replaced_a_page".into(), json!(before.is_some()));
    reply.insert("made_on".into(), json!(given.today));
    reply.insert("lists".into(), json!(names));
    reply.insert("designs".into(), on_it(&picture, &lists, standing));
    let not_read = picture
        .designs
        .iter()
        .filter_map(|shown| match &shown.read {
            Read::No(why) => Some(json!({"design": shown.design, "name": shown.name, "why": why})),
            Read::Yes(..) => None,
        });
    reply.insert("not_read".into(), json!(not_read.collect::<Vec<_>>()));
    let no_place = picture
        .designs
        .iter()
        .filter(|shown| shown.row.is_none() && !shown.belongs_to_nothing)
        .map(|shown| json!({"design": shown.design, "name": shown.name}));
    reply.insert("no_place".into(), json!(no_place.collect::<Vec<_>>()));
    reply.insert("left_out".into(), json!(left_out.len()));
    if !named_still.is_empty() {
        reply.insert("named_still".into(), named_still.into());
    }
    if let Some(more) = before.and_then(|before| shows_more(&before, &names, left_out.len())) {
        reply.insert("shows_more_than_before".into(), json!(more));
    }
    reply.insert("next".into(), json!(NEXT));
    Answer::data(json!({ PAGE: reply }))
}

/// What the agent is told to do with a page.
const NEXT: &str = "Tell the person what is on the page and what is not, and have them look at it before it goes to anybody: \
                    whoever has the file reads all of it. The same call makes it again, in place of this one.";

/// What `lists` and how much was left out of the page that is at `target`; none where nothing is there. Refused where
/// something else is.
fn what_is_there(target: &Path, path: &str) -> Result<Option<Value>, String> {
    if !target.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(target).unwrap_or_default();
    if !text.starts_with(STARTS) {
        return Err(format!(
            "{path} already exists and is no page flo2-core wrote, so it is not replaced and nothing was written. Name \
             a path where nothing is, or where an earlier page is."
        ));
    }
    let data = text
        .split_once(DATA)
        .and_then(|(_, rest)| rest.split_once(DATA_ENDS))
        .and_then(|(data, _)| serde_json::from_str(data).ok());
    Ok(Some(data.unwrap_or(Value::Null)))
}

/// What this page shows that the one it replaced did not, as far as the asking tells.
fn shows_more(before: &Value, lists: &[&str], left_out: usize) -> Option<String> {
    let had = |list: &str| {
        let had = before["lists"].as_array();
        had.is_some_and(|had| had.iter().any(|one| one == list))
    };
    let mut more = Vec::new();
    let new: Vec<&str> = lists.iter().copied().filter(|list| !had(list)).collect();
    if !new.is_empty() {
        more.push(format!("it lists {} now", new.join(" and ")));
    }
    let left_out_before = before["left_out"].as_u64().unwrap_or(0) as usize;
    if left_out < left_out_before {
        more.push(format!(
            "{left_out_before} things were left out of it and {left_out} are now"
        ));
    }
    (!more.is_empty()).then(|| {
        format!(
            "The page that was here showed less: {}. Say so to the person before it goes to anybody.",
            more.join(", and ")
        )
    })
}

/// Something left out: its id and what it was called.
struct Left {
    id: String,
    name: String,
}

/// Take out of the picture what these ids name: a design with all of it, a part with the parts in it, a decision, a
/// requirement, a rule, or an entry that is no design. An id may carry its design's, `<design>:<id>`; one that carries none
/// is taken out wherever it stands. Refused when one names nothing that could be on a page.
fn leave_out(picture: &mut Picture, ids: &[String]) -> Result<Vec<Left>, String> {
    let mut left = Vec::new();
    for asked in ids.iter().map(|id| id.trim()) {
        if picture.designs.first().is_some_and(|d| d.design == asked) {
            return Err(format!(
                "graph_report: `page.leave_out` names {asked}, the design the page is of. Ask for the page of another \
                 design, or leave out what is in this one. Nothing was written."
            ));
        }
        // It went with what it is in.
        if left.iter().any(|one: &Left| one.id == asked) {
            continue;
        }
        let before = left.len();
        if let Some(at) = picture.designs.iter().position(|d| d.design == asked) {
            let gone = picture.designs.remove(at);
            left.push(Left {
                id: gone.design,
                name: gone.name,
            });
            forget_the_design(picture, asked, &mut left);
            continue;
        }
        let (of, id) = match asked.split_once(':') {
            Some((design, rest)) if picture.designs.iter().any(|d| d.design == design) => {
                (Some(design), rest)
            }
            _ => (None, asked),
        };
        for shown in &mut picture.designs {
            if of.is_none_or(|of| of == shown.design)
                && let Read::Yes(drawn, pins) = &mut shown.read
            {
                leave_out_of(drawn, id, &mut left);
                pins.retain(|pin| {
                    let goes = pin.design.is_none() && pin.id == id;
                    if goes {
                        left.push(Left {
                            id: pin.id.clone(),
                            name: pin.name.clone(),
                        });
                    }
                    !goes
                });
            }
        }
        if left.len() == before {
            return Err(format!(
                "graph_report: `page.leave_out` names {asked:?}, which is no design, part, decision, requirement or rule \
                 that could be on this page, so what was meant to be left out might be on it. Nothing was written: name \
                 it by the id the design holds it under, or take it out of `leave_out`."
            ));
        }
    }
    Ok(left)
}

/// Take the record `id` out of what is drawn of one design.
fn leave_out_of(drawn: &mut Drawn, id: &str, left: &mut Vec<Left>) {
    for list in List::EVERY {
        list.of_mut(drawn).retain(|said| {
            if said.id == id {
                left.push(Left {
                    id: said.id.clone(),
                    name: said.name.clone(),
                });
            }
            said.id != id
        });
    }
    // The part, then whatever is in one that goes, until nothing more does.
    let mut gone: BTreeSet<String> = BTreeSet::new();
    loop {
        let before = gone.len();
        drawn.parts.retain(|part| {
            let goes = part.id == id
                || part
                    .within
                    .as_ref()
                    .is_some_and(|within| gone.contains(within));
            if goes {
                gone.insert(part.id.clone());
                left.push(Left {
                    id: part.id.clone(),
                    name: part.name.clone(),
                });
            }
            !goes
        });
        if gone.len() == before {
            return;
        }
    }
}

/// No design of the picture names this one any more, and one that nothing but it named goes with it.
fn forget_the_design(picture: &mut Picture, design: &str, left: &mut Vec<Left>) {
    for shown in &mut picture.designs {
        if let Read::Yes(drawn, pins) = &mut shown.read {
            pins.retain(|pin| pin.design.as_deref() != Some(design));
            for part in &mut drawn.parts {
                part.told_in.retain(|told| told != design);
            }
        }
    }
    let of = picture.designs.first().map(|shown| shown.design.clone());
    let pins = picture
        .designs
        .iter()
        .filter_map(|shown| match &shown.read {
            Read::Yes(_, pins) => Some(pins),
            Read::No(_) => None,
        });
    let named: BTreeSet<String> = pins
        .flatten()
        .filter_map(|pin| pin.design.clone())
        .chain(of)
        .collect();
    picture.designs.retain(|shown| {
        let stays = named.contains(&shown.design);
        if !stays {
            left.push(Left {
                id: shown.design.clone(),
                name: shown.name.clone(),
            });
        }
        stays
    });
}

/// Where the page still names something left out, in its own words: the first few.
fn named_still(picture: &Picture, left_out: &[Left]) -> Vec<Value> {
    if left_out.is_empty() {
        return Vec::new();
    }
    let mut at: BTreeMap<(String, String), String> = BTreeMap::new();
    for shown in &picture.designs {
        let mut look = |id: &str, words: &[&str]| {
            let words = words.join("\n").to_lowercase();
            for left in left_out {
                let named = [&left.id, &left.name]
                    .into_iter()
                    .any(|name| !name.is_empty() && words.contains(&name.to_lowercase()));
                if named {
                    at.insert((shown.design.clone(), id.into()), left.id.clone());
                }
            }
        };
        look("", &[&shown.name]);
        if let Read::Yes(drawn, pins) = &shown.read {
            look("", &[drawn.about.as_deref().unwrap_or_default()]);
            for part in &drawn.parts {
                look(&part.id, &[&part.name, &part.purpose]);
            }
            for said in List::EVERY.iter().flat_map(|list| list.of(drawn)) {
                look(&said.id, &[&said.name, &said.words]);
            }
            for pin in pins {
                look(&pin.id, &[&pin.name]);
            }
        }
    }
    at.into_iter()
        .take(NAMED_AT_MOST)
        .map(|((design, record), left)| match record.as_str() {
            "" => json!({"left_out": left, "named_in_design": design}),
            _ => json!({"left_out": left, "named_in_design": design, "record": record}),
        })
        .collect()
}

/// How much of each design is on the page.
fn on_it(picture: &Picture, lists: &BTreeSet<List>, standing: bool) -> Value {
    let read = picture.designs.iter().filter_map(|shown| {
        let Read::Yes(drawn, _) = &shown.read else {
            return None;
        };
        let mut row =
            json!({"design": shown.design, "name": shown.name, "parts": drawn.parts.len()});
        for list in lists {
            row[list.name()] = json!(list.of(drawn).len());
        }
        if standing {
            row[STANDING] = json!(shown.stands.is_some());
        }
        Some(row)
    });
    read.collect()
}

/// How one design stands, in counts and with the names `loop_status` gives them. What has not moved is what nothing touched
/// since `still_since`.
fn stands_as(stands: &Stands, still_since: &str) -> Value {
    let open = &stands.open;
    json!({
        "broken": open.broken.count,
        "cause_not_looked_for": open.cause_not_looked_for.count,
        "fix_not_confirmed": open.fix_not_confirmed.count,
        "to_close": open.to_close.count,
        "waits_for_a_person": open.waiting,
        "not_moved": open.moved.before(still_since).0,
        "unproven_capabilities": stands.unproven_capabilities,
        "unsurfaced_gaps": stands.unsurfaced_gaps,
        "structural_defects": stands.structural_defects,
    })
}

/// One design in the page's data (interface 10 says the shape).
fn shown_as(shown: &Shown, lists: &BTreeSet<List>) -> Value {
    let mut design = json!({
        "id": shown.design,
        "name": shown.name,
        "row": shown.row,
        "belongs_to_nothing": shown.belongs_to_nothing,
    });
    match &shown.read {
        // Why is said in the reply alone: it names a place on this machine.
        Read::No(_) => design["not_read"] = json!(true),
        Read::Yes(drawn, pins) => {
            design["about"] = json!(drawn.about);
            let parts = drawn.parts.iter().map(|part| {
                json!({"id": part.id, "name": part.name, "purpose": part.purpose, "within": part.within,
                    "told_in": part.told_in})
            });
            design["parts"] = parts.collect();
            let pins = pins.iter().map(|pin| {
                json!({"name": pin.name, "design": pin.design, "part_of": pin.part_of, "uses": pin.uses})
            });
            design["names"] = pins.collect();
            for list in lists {
                let said = list.of(drawn).iter().map(|said| {
                    json!({"id": said.id, "name": said.name, "words": said.words, "accepted_on": said.accepted_on})
                });
                design[list.name()] = said.collect();
            }
        }
    }
    design
}

/// The file: the template with the title and the data put in.
fn written(title: &str, data: &Value) -> String {
    let title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    // No word of a design can end the block it stands in, nor start a comment there.
    let data = data.to_string().replace('<', "\\u003c");
    let (head, rest) = TEMPLATE.split_once("{{title}}").unwrap_or((TEMPLATE, ""));
    let (middle, end) = rest.split_once("{{designs}}").unwrap_or((rest, ""));
    [head, &title, middle, &data, end].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The template starts as a page is known by, holds each place once, and names nothing to fetch.
    #[test]
    fn the_template_is_known_by_its_start_and_fetches_nothing() {
        assert!(TEMPLATE.starts_with(STARTS));
        assert_eq!(TEMPLATE.matches("{{title}}").count(), 1);
        assert_eq!(
            TEMPLATE
                .matches(&format!("{DATA}{{{{designs}}}}{DATA_ENDS}"))
                .count(),
            1
        );
        // The one address in it is the name of a drawing's elements, which nothing is fetched from.
        assert_eq!(TEMPLATE.matches("http").count(), 2);
        assert!(
            TEMPLATE.contains("\"http://www.w3.org/2000/svg\"") && TEMPLATE.contains("http-equiv")
        );
        for fetches in ["src=", "@import", "url(", "fetch(", "innerHTML"] {
            assert!(!TEMPLATE.contains(fetches), "{fetches}");
        }
        assert!(TEMPLATE.contains("default-src 'none'"));
    }

    #[test]
    fn no_word_of_a_design_ends_the_block_it_stands_in() {
        let words = "</script><script>alert(1)</script><!-- {{designs}} {{title}}";
        let page = written(words, &json!({"about": words}));
        assert_eq!(
            page.matches("</script>").count(),
            TEMPLATE.matches("</script>").count()
        );
        let (_, rest) = page.split_once(DATA).unwrap();
        let (data, _) = rest.split_once(DATA_ENDS).unwrap();
        let data: Value = serde_json::from_str(data).unwrap();
        assert_eq!(data["about"], words);
    }
}
