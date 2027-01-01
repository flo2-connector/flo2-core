//! `loop_status`' field `designs_tied`: which designs of a hub the records tie together, and by what (interface 10,
//! section 11; detailed design 11). The shape and every sentence are here, each once.
//!
//! What ties them is added up before the handler runs (`hub::tied`), from the hub's own records and the exports of the
//! designs it pins. It is told and owes nothing: that two records name each other's projects is no statement of how the two
//! projects stand to one another, which a person makes.

use hub::place::Places;
use hub::tied::{Pair, Tied};
use serde_json::{Map, Value, json};

use crate::answer::budget::chars_of;
use crate::named_in_text::MARK;

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "designs_tied";

/// The least room the field is given, in characters, however small the reply is asked to be.
const LEAST: usize = 600;

/// The part of the reply's size the field may take.
const SHARE: usize = 6;

/// How many pull requests a row names.
const REQUESTS: usize = 3;

/// What the rows say, and what to do.
const HOW: &str = "Each row is two designs of this hub that records tie together: a record of one names the other, or a \
                   record here names both, by a pull request of its repository, by a record's id, or by a link. \
                   `linked` counts the records where the link is drawn; the rest name it in their text, and nobody has \
                   confirmed it. `said` is what either design's pins say of the other. A row without it is two projects \
                   that are worked on together and no design says so: where the person says that one needs the other, \
                   call `external_dependency` in the design that does, with `relation` `uses`. Read the rows before work \
                   in one of the two that may touch the other. A record that names more than five designs is a list and \
                   ties none (`lists_left_out`).";

/// The field, or `None` where the call runs on no hub of a person's own machine, or on another design than the hub, or no
/// record ties two and every design was read. `budget` is what the whole reply is held to.
pub(crate) fn on_the_loop(places: Option<&Places>, here: &str, budget: usize) -> Option<Value> {
    let places = places.filter(|places| places.hub.as_deref() == Some(here))?;
    field(places.tied.as_ref()?, here, (budget / SHARE).max(LEAST))
}

/// The field in `room` characters: as many rows as fit, the counts always whole.
fn field(tied: &Tied, here: &str, room: usize) -> Option<Value> {
    if tied.pairs.is_empty() && tied.not_read.is_empty() {
        return None;
    }
    let not_said = tied.pairs.iter().filter(|pair| pair.said.is_empty());
    let mut field = Map::from_iter([
        ("count".to_string(), json!(tied.pairs.len())),
        ("no_design_says_so".to_string(), json!(not_said.count())),
        ("link".to_string(), json!(MARK)),
        ("how".to_string(), json!(HOW)),
        ("first".to_string(), json!([])),
    ]);
    if tied.lists > 0 {
        field.insert("lists_left_out".into(), json!(tied.lists));
    }
    if !tied.not_read.is_empty() {
        let rows = tied.not_read.iter();
        let rows = rows.map(|(design, why)| json!({"design": design, "why": why}));
        field.insert("not_read".into(), rows.collect());
    }
    let mut whole = Value::Object(field);
    let mut left = room.saturating_sub(chars_of(&whole));
    let mut rows: Vec<Value> = Vec::new();
    for pair in &tied.pairs {
        let made = row(pair, here);
        let takes = chars_of(&made) + 1;
        // One is always shown: it says more than the counts do.
        if takes > left && !rows.is_empty() {
            break;
        }
        left = left.saturating_sub(takes);
        rows.push(made);
    }
    whole["first"] = json!(rows);
    Some(whole)
}

fn row(pair: &Pair, here: &str) -> Value {
    let designs = pair.designs.iter();
    let first = pair.first.iter().map(|tie| {
        let id = match tie.design == here {
            true => tie.id.clone(),
            false => format!("{}:{}", tie.design, tie.id),
        };
        json!({"id": id, "name": tie.name})
    });
    let mut row = json!({
        "designs": designs.map(|(id, name)| json!({"design": id, "name": name})).collect::<Value>(),
        "records": pair.records,
        "linked": pair.linked,
        "first": first.collect::<Value>(),
    });
    if !pair.pull_requests.is_empty() {
        row["pull_requests"] = json!({
            "count": pair.pull_requests.len(),
            "first": &pair.pull_requests[..pair.pull_requests.len().min(REQUESTS)],
        });
    }
    if !pair.said.is_empty() {
        let said = pair.said.iter().map(|said| match said.relation.is_empty() {
            true => json!({"by": said.by}),
            false => json!({"by": said.by, "relation": said.relation}),
        });
        row["said"] = said.collect();
    }
    row
}

#[cfg(test)]
mod tests {
    use hub::tied::{Said, Tie};

    use super::*;

    const HERE: &str = "0123456789abcdef";
    const DAM: &str = "fedcba9876543210";
    const FARM: &str = "1111111111111111";

    /// The fenced blocks of `kind` in the section interface 10 gives the field.
    fn block(kind: &str) -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let text = std::fs::read_to_string(path).expect("interface 10 is read");
        let from = text.split_once("### `loop_status`: the reply field `designs_tied`\n");
        let section = from.expect("the field has a section").1;
        let section = section.split("\n### ").next().unwrap_or(section);
        let block = section.split_once(&format!("```{kind}\n"));
        let block = block.expect("the section has the block").1;
        block.split("\n```").next().unwrap_or(block).to_string()
    }

    fn farm_and_dam() -> Pair {
        let tie = |design: &str, id: &str, name: &str| Tie {
            design: design.into(),
            id: id.into(),
            name: name.into(),
        };
        Pair {
            designs: [
                (FARM.into(), "The farm".into()),
                (DAM.into(), "The dam".into()),
            ],
            records: 2,
            linked: 1,
            pull_requests: vec!["valley/farm#7".into()],
            first: vec![
                tie(HERE, "fact:sluice", "The sluice opens before sowing"),
                tie(DAM, "chg:gate", "The new gate"),
            ],
            said: Vec::new(),
        }
    }

    #[test]
    fn the_sentence_and_the_worked_example_are_interface_10s() {
        assert_eq!(block("text"), HOW);
        let tied = Tied {
            pairs: vec![farm_and_dam()],
            ..Tied::default()
        };
        let example: Value = serde_json::from_str(&block("json")).expect("the example reads");
        assert_eq!(field(&tied, HERE, 10_000), Some(example));
        assert!(HOW.contains("more than five") && hub::tied::A_LIST == 5);
    }

    /// As many rows as fit, and one at the least; the counts stay whole, and what was left out and not read is said.
    #[test]
    fn it_is_held_to_its_size_with_its_counts_whole() {
        let said = vec![
            Said {
                by: DAM.into(),
                relation: vec!["uses".into()],
            },
            Said {
                by: FARM.into(),
                relation: Vec::new(),
            },
        ];
        let many = (1..=9).map(|n| format!("valley/dam#{n}")).collect();
        let stated = Pair {
            said,
            pull_requests: many,
            ..farm_and_dam()
        };
        let bare = Pair {
            pull_requests: Vec::new(),
            ..farm_and_dam()
        };
        let tied = Tied {
            pairs: vec![stated, bare, farm_and_dam()],
            lists: 3,
            not_read: vec![("2222222222222222".into(), "it is moving".into())],
        };
        let whole = field(&tied, HERE, 10_000).unwrap();
        assert_eq!(whole["first"].as_array().unwrap().len(), 3);
        assert_eq!(
            (&whole["count"], &whole["no_design_says_so"]),
            (&json!(3), &json!(2))
        );
        assert_eq!(whole["lists_left_out"], 3);
        assert_eq!(whole["not_read"][0]["why"], "it is moving");
        let first = &whole["first"][0];
        assert_eq!(
            first["said"],
            json!([{"by": DAM, "relation": ["uses"]}, {"by": FARM}])
        );
        assert_eq!(first["pull_requests"]["count"], 9);
        assert_eq!(
            first["pull_requests"]["first"].as_array().unwrap().len(),
            REQUESTS
        );
        assert!(whole["first"][1].get("pull_requests").is_none());

        let fewer = field(&tied, HERE, chars_of(&whole) - 1).unwrap();
        assert_eq!(fewer["first"].as_array().unwrap().len(), 2);
        let least = field(&tied, HERE, 1).unwrap();
        assert_eq!(least["first"].as_array().unwrap().len(), 1);
        assert_eq!(least["count"], 3);
    }

    /// Only the hub's own reply holds it, and only where there is something to say.
    #[test]
    fn it_is_absent_where_there_is_nothing_to_say() {
        let places = |hub: &str, tied| Places {
            hub: Some(hub.into()),
            tied,
            ..Places::default()
        };
        let tied = Tied {
            pairs: vec![farm_and_dam()],
            ..Tied::default()
        };
        let on = |places: &Places| on_the_loop(Some(places), HERE, 60_000).is_some();
        assert!(on(&places(HERE, Some(tied.clone()))));
        assert!(!on(&places(DAM, Some(tied))));
        assert!(!on(&places(HERE, None)));
        assert!(!on(&places(HERE, Some(Tied::default()))));
        assert!(on_the_loop(None, HERE, 60_000).is_none());
    }
}
