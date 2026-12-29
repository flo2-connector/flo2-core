//! A need, a decision or a function that another design of the same hub already holds (detailed design 6, section 2,
//! `common`; interface 10, section 11, "Every write: the reply field `held_elsewhere`").
//!
//! It is the near-match check asked across designs, and it never refuses. [`written`] says what a write made that could be
//! held twice, read in the design it was written in; [`held_alike`] asks another design's text index which of its records
//! say the same. Neither reads two designs at once: the first is let go before the second is asked.
//!
//! **How close is close enough.** Two texts of one field share many words, so one direction says little: a short text
//! scores high for any long one that holds its words. A pair counts when each scores at least [`CLOSE`] of what the other
//! scores for its own words. It was measured on 2026-12-28 over the designs of one hub, 21 designs and 5,731 live records,
//! asked as a write asks: at 0.50 each way 84 of 89 pairs a reading by hand had found alike were named, and 1 in 20 of 1,600
//! records drawn at random was told of another, most of them of the same matter; at 0.45 it was 1 in 12, many of which only
//! shared a subject; at 0.55 five more of the 89 were lost. A name of five words or more that is the same in both
//! counts by itself: one of the five pairs lost at 0.50 had it.
//!
//! reflow2 0.105.0 has none of this.

use std::collections::BTreeSet;

use graph::{GraphError, Properties, Reader, Record, Value};
use schema::names;
use search::{BatchRecord, ReadsAlike};

use crate::common::near_match::{NEAR_MATCH_MIN_WORDS, NEAR_MATCH_WINDOW, withdrawn};
use crate::typed_links::{may_stand_for_another, stands_for};

/// How close two records must be, each way: the score one has for the other's words, over the other's own score for them.
pub const CLOSE: f32 = 0.5;

/// How many words a name must have for two records of one name to count as the same whatever else they say.
const NAME_SAYS_IT: usize = 5;

/// The types whose records say a thing once for a hub, each with the property that holds its main text.
const SAID_ONCE: [(&str, &str); 3] = [
    (names::record::REQUIREMENT, "statement"),
    (names::record::DECISION, "decision"),
    (names::record::CAPABILITY, "description"),
];

/// How many records are asked for when a record of another design is looked for by its own words: it has to be among them
/// with the one written, however many of its own design read like it.
const BOTH_WAYS_WINDOW: usize = 50;

/// What an acknowledgement's id begins with: a judgement on one finding of one design, which no other design holds.
const ACKNOWLEDGES: &str = "decision:ack:";

/// A record a write made that another design may hold already.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    /// Its type.
    pub record_type: String,
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its name and main text: what is searched for.
    pub text: String,
    /// Its full-text values, as a text index would hold them.
    pub values: Vec<String>,
    /// The records of other designs it is linked to, each by its design and its id there: whoever wrote it knows of them.
    pub linked_to: BTreeSet<(String, String)>,
}

/// A record of another design that says the same as one written here.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldAlike {
    /// The id of the record written here.
    pub written: String,
    /// Its id there.
    pub node_id: String,
    /// Its type.
    pub node_type: String,
    /// Its name.
    pub name: String,
    /// Its status, when it has one.
    pub status: Option<String>,
    /// How close the two are: the lower of the two directions.
    pub close: f32,
}

fn text_of(properties: &Properties, key: &str) -> Option<String> {
    let text = properties.get(key).and_then(Value::as_str)?;
    (!text.trim().is_empty()).then(|| text.to_string())
}

/// Its name and main text, when it is a record that says a thing once for a hub and still says it. A statement in a line
/// of reasoning is part of that reasoning, and an acknowledgement is of one finding.
fn says(record: &Record) -> Option<String> {
    let (_, main) = SAID_ONCE
        .iter()
        .find(|(record_type, _)| *record_type == record.record_type)?;
    let given_up = matches!(
        text_of(&record.properties, "status").as_deref(),
        Some("dropped" | "superseded")
    );
    if given_up
        || record.properties.contains_key("statement_kind")
        || record.id.starts_with(ACKNOWLEDGES)
    {
        return None;
    }
    let text = |key| text_of(&record.properties, key).unwrap_or_default();
    Some(format!("{} {}", text("name"), text(main)))
}

/// Whether records of this type say a thing once for a hub, so that a write that made none is asked nothing.
pub fn said_once(record_type: &str) -> bool {
    SAID_ONCE.iter().any(|(t, _)| *t == record_type)
}

/// The record `id` this design now holds, when another may hold it too; `None` for one that says too little to compare.
pub fn written(
    reader: &dyn Reader,
    record_type: &str,
    id: &str,
) -> Result<Option<Written>, GraphError> {
    let Some(record) = reader.record(record_type, id)? else {
        return Ok(None);
    };
    let Some(text) = says(&record) else {
        return Ok(None);
    };
    if text.split_whitespace().count() < NEAR_MATCH_MIN_WORDS {
        return Ok(None);
    }
    let mut ends = Vec::new();
    for link in reader.links_out(id, None)? {
        ends.push(link?.to);
    }
    for link in reader.links_in(id, None)? {
        ends.push(link?.from);
    }
    let mut linked_to = BTreeSet::new();
    for end in ends.iter().filter(|end| may_stand_for_another(end)) {
        let reference = reader.record(names::record::RESOURCE, end)?;
        linked_to.extend(reference.as_ref().and_then(stands_for));
    }
    let searched = reader.fulltext_properties(record_type)?.iter();
    let values = searched.filter_map(|name| record.properties.get(name).and_then(Value::as_str));
    Ok(Some(Written {
        record_type: record_type.to_string(),
        id: id.to_string(),
        name: text_of(&record.properties, "name").unwrap_or_default(),
        text,
        values: values.map(str::to_string).collect(),
        linked_to,
    }))
}

/// Whether two records are one by their names alone.
fn one_name(here: &str, there: &str) -> bool {
    let words =
        |name: &str| -> Vec<String> { name.split_whitespace().map(str::to_lowercase).collect() };
    let of_it = words(here);
    of_it.len() >= NAME_SAYS_IT && of_it == words(there)
}

/// The records of the design `design`, read through `reader` and its index, that say the same as one of `written`, which
/// `from` holds: for each written record, the closest first. One it is linked to already is left out, and so is one a
/// decision withdrew.
pub fn held_alike(
    reader: &dyn Reader,
    search: &dyn ReadsAlike,
    design: &str,
    from: &str,
    written: &[Written],
) -> Result<Vec<HeldAlike>, String> {
    let mut held = Vec::new();
    for new in written {
        // Under an id no record here has: two designs may each hold a record of the same id.
        let visiting = BatchRecord {
            record_type: new.record_type.clone(),
            id: format!("{from}:{}", new.id),
            values: new.values.clone(),
        };
        let visitors = std::slice::from_ref(&visiting);
        let ask = |text: &str, how_many| {
            let read = search.read_alike(reader, text, how_many, visitors);
            read.map(|read| read.alike).map_err(|e| e.to_string())
        };
        let alike = ask(&new.text, NEAR_MATCH_WINDOW)?;
        let Some(own) = alike.iter().find(|a| a.from_batch).map(|a| a.score) else {
            continue;
        };
        let mut of_this = Vec::new();
        for hit in alike.iter().filter(|a| !a.from_batch) {
            let there = hit.score / own;
            if !said_once(&hit.record_type) {
                continue;
            }
            let known = (design.to_string(), hit.id.clone());
            if new.linked_to.contains(&known) {
                continue;
            }
            let read = reader.record(&hit.record_type, &hit.id);
            let Some(record) = read.map_err(|e| e.to_string())? else {
                continue;
            };
            let name = text_of(&record.properties, "name").unwrap_or_default();
            let same_name = one_name(&new.name, &name);
            if there < CLOSE && !same_name {
                continue;
            }
            let Some(text) = says(&record) else {
                continue;
            };
            // The other way round: how the record written reads for the words of the one held there.
            let back = ask(&text, BOTH_WAYS_WINDOW)?;
            let score = |of_the_visitor: bool| {
                let is = |a: &&search::Alike| {
                    a.from_batch == of_the_visitor && (of_the_visitor || a.id == hit.id)
                };
                back.iter().find(is).map(|a| a.score)
            };
            let (Some(its_own), Some(new_for_it)) = (score(false), score(true)) else {
                continue;
            };
            let close = there.min(new_for_it / its_own);
            let alike = close >= CLOSE || same_name;
            if !alike || withdrawn(reader, &hit.id).map_err(|e| e.to_string())? {
                continue;
            }
            of_this.push(HeldAlike {
                written: new.id.clone(),
                node_id: hit.id.clone(),
                node_type: hit.record_type.clone(),
                name,
                status: text_of(&record.properties, "status"),
                close,
            });
        }
        of_this.sort_by(|a: &HeldAlike, b| b.close.total_cmp(&a.close));
        held.extend(of_this);
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use graph::Writer as _;
    use graph::stand_in::StandInDesign;
    use search::stand_in::StandInSearch;

    use super::*;
    use crate::common::design_reference::reference_id;
    use crate::testing::{batch, design, put, withdraw};

    const HERE: &str = "aaaaaaaaaaaaaaaa";
    const THERE: &str = "bbbbbbbbbbbbbbbb";

    const NEED: &str = "Every door of the mill opens outward, so that nobody inside is shut in when the grain dust catches \
                        fire";
    const SAME_NEED: &str = "Each door of the mill opens outward: when the grain dust catches fire nobody inside is shut in";
    const OF_THE_SAME_FIELD: &str = "The mill grinds the grain of three farms in a day, and the dust is drawn off by a fan \
                                     above the stones before it settles";

    fn a_need(d: &StandInDesign, id: &str, name: &str, statement: &str) {
        put(
            d,
            "Requirement",
            id,
            &[("name", name), ("statement", statement)],
        );
    }

    /// The design another is asked in: a need of the same words, and enough of the same field beside it that its words are
    /// weighed as a real design's are.
    fn the_other(status: &str) -> (StandInDesign, StandInSearch) {
        let (d, search) = design();
        let doors = [
            ("name", "Doors open outward"),
            ("statement", SAME_NEED),
            ("status", status),
        ];
        put(&d, "Requirement", "req:doors", &doors);
        a_need(&d, "req:grinding", "Grinding", OF_THE_SAME_FIELD);
        for n in 0..8 {
            let name = format!("Sluice {n}");
            let says = format!("Sluice {n} of the dam lets the spring water past the wheel");
            a_need(&d, &format!("req:sluice-{n}"), &name, &says);
        }
        (d, search)
    }

    fn new_need(d: &StandInDesign, id: &str) -> Written {
        written(&batch(d), "Requirement", id).unwrap().unwrap()
    }

    fn found_in((d, search): &(StandInDesign, StandInSearch), new: &[Written]) -> Vec<String> {
        let held = held_alike(&batch(d), search, THERE, HERE, new).unwrap();
        held.into_iter().map(|h| h.node_id).collect()
    }

    fn found(new: &[Written]) -> Vec<String> {
        found_in(&the_other("proposed"), new)
    }

    #[test]
    fn a_need_another_design_holds_is_named_and_one_of_the_same_field_is_not() {
        let (here, _) = design();
        a_need(&here, "req:way-out", "Doors open outward", NEED);
        a_need(
            &here,
            "req:flour",
            "Flour is kept dry",
            "The flour stands on a raised floor in the north room, away from the wheel and its water",
        );
        let new = [new_need(&here, "req:way-out"), new_need(&here, "req:flour")];
        let (d, search) = the_other("proposed");
        let held = held_alike(&batch(&d), &search, THERE, HERE, &new).unwrap();
        let [one] = held.as_slice() else {
            panic!("{held:?}");
        };
        assert_eq!(
            (one.written.as_str(), one.node_id.as_str()),
            ("req:way-out", "req:doors")
        );
        assert_eq!(
            (one.node_type.as_str(), one.name.as_str()),
            ("Requirement", "Doors open outward")
        );
        assert_eq!(one.status.as_deref(), Some("proposed"));
        assert!(one.close >= CLOSE && one.close <= 1.0, "{held:?}");
    }

    /// Two designs may each hold a record of one id, as a copy does.
    #[test]
    fn a_copy_under_the_same_id_is_found() {
        let (here, _) = design();
        a_need(&here, "req:doors", "Doors open outward", SAME_NEED);
        let held = found(&[new_need(&here, "req:doors")]);
        assert_eq!(held, ["req:doors"]);
    }

    /// A short record scores high for a long one that holds its words, and not the other way round.
    #[test]
    fn a_long_record_that_only_mentions_the_need_is_not_named() {
        let (here, _) = design();
        let long = format!(
            "{NEED}. The plan for the year: rebuild the wheel in oak, dredge the pond, lay a new road to the farms, hire \
             two millers, buy a second pair of stones from the quarry, paint the gate, count the sacks each evening, and \
             sell the old cart at the autumn market once its axle has been mended by the smith"
        );
        a_need(&here, "req:plan", "The plan for the year", &long);
        assert_eq!(found(&[new_need(&here, "req:plan")]), [""; 0]);
    }

    /// Its name says it, however much one of the two says beside it.
    #[test]
    fn one_name_is_enough_when_it_says_a_thing_and_not_when_it_is_two_words() {
        let (here, _) = design();
        let long = "The plan for the year: rebuild the wheel in oak, dredge the pond, lay a new road to the farms, hire \
                    two millers and buy a second pair of stones from the quarry";
        a_need(&here, "req:sluices", "Sluice 3 is shut in a frost", long);
        let other = the_other("accepted");
        a_need(
            &other.0,
            "req:frost",
            "Sluice 3 is shut in a frost",
            "Ice breaks the boards of an open one",
        );
        assert_eq!(
            found_in(&other, &[new_need(&here, "req:sluices")]),
            ["req:frost"]
        );
        assert!(!one_name("Grinding", "Grinding"));
    }

    #[test]
    fn what_the_other_design_gave_up_or_withdrew_is_not_named() {
        let (here, _) = design();
        a_need(&here, "req:way-out", "Doors open outward", NEED);
        let new = [new_need(&here, "req:way-out")];
        assert_eq!(found_in(&the_other("accepted"), &new), ["req:doors"]);
        assert_eq!(found_in(&the_other("dropped"), &new), [""; 0]);
        let other = the_other("accepted");
        withdraw(&other.0, "dec:no-mill", "Requirement", "req:doors");
        assert_eq!(found_in(&other, &new), [""; 0]);
    }

    #[test]
    fn a_record_linked_to_the_one_there_is_known_already() {
        let (here, _) = design();
        a_need(&here, "req:way-out", "Doors open outward", NEED);
        let reference = reference_id(THERE, "req:doors");
        let of = [
            ("name", "the need there"),
            ("resource_type", "design-node-reference"),
            ("design_graph_id", THERE),
            ("design_node_id", "req:doors"),
        ];
        put(&here, "Resource", &reference, &of);
        let mut b = batch(&here);
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:way-out",
            "Resource",
            &reference,
            Properties::new(),
        )
        .unwrap();
        b.commit().unwrap();
        let new = new_need(&here, "req:way-out");
        let to = (THERE.to_string(), "req:doors".to_string());
        assert_eq!(new.linked_to, BTreeSet::from([to]));
        assert_eq!(found(&[new]), [""; 0]);
    }

    #[test]
    fn what_says_no_thing_once_for_a_hub_is_not_looked_for() {
        let (here, _) = design();
        let none = |record_type: &str, id: &str| {
            written(&batch(&here), record_type, id).unwrap().is_none()
        };
        assert!(none("Requirement", "req:absent"));
        a_need(&here, "req:short", "Doors", "Doors open outward.");
        assert!(none("Requirement", "req:short"), "too few words to compare");
        let step = [
            ("name", "Doors open outward"),
            ("statement", NEED),
            ("statement_kind", "lemma"),
        ];
        put(&here, "Requirement", "req:lemma", &step);
        assert!(
            none("Requirement", "req:lemma"),
            "a statement of a line of reasoning"
        );
        let ack = [("name", "Accepted as it is"), ("decision", NEED)];
        put(&here, "Decision", "decision:ack:0123", &ack);
        assert!(none("Decision", "decision:ack:0123"));
        assert!(said_once("Capability") && !said_once("Component"));
    }
}
