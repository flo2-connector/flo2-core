//! What is accepted and scheduled for nothing, as a client is told it (interface 10, section 11; detailed design
//! 11, "An argument on the tools that accept, a member of `increment`, and a third added field on a read"). It is
//! the seventh step of the increment "increments have teeth" (2026-12-17): the act of accepting names the
//! increment the work goes to, the person is asked once when none was named, and a report lists what was accepted
//! and scheduled for nothing as the net behind the ask.
//!
//! Three things are made here, each from `checks`' one reading (`checks::reports::unscheduled`), so that a record a
//! write asks about is a record the reports list:
//!
//! - the member `accepted_unscheduled` of a write's `increment`, which [`crate::increment::after_a_write`] puts in
//!   when the write left a requirement or an idea newly accepted and scheduled for nothing;
//! - the field `accepted_unscheduled` of `loop_status`'s reply;
//! - the same field of `graph_report`'s reply.
//!
//! The shape of an item and every sentence are here, each once. reflow2 0.105.0 has none of this, and on a design
//! with no open increment none of the three is there.

use crate::below::Below;
use std::collections::BTreeSet;

use checks::reports::increment::Open;
use checks::reports::unscheduled::UnscheduledItem;
use checks::{ChecksError, Until};
use graph::{Change, ChangeList, Reader};
use schema::names;
use serde_json::{Map, Value, json};
use views::Kept;

use crate::increment::named;

/// The name of the member of a write's `increment`, and of the field of `loop_status`'s and `graph_report`'s
/// replies.
pub(crate) const FIELD: &str = "accepted_unscheduled";

/// How many records, and how many open increments, a write's member names; and how many records the reports name
/// unless every one is asked for.
const SHOWN: usize = 10;

/// The one sentence a write's member asks with. It names the call that places a record whichever tool accepted it:
/// the typed accept with `scheduled_for`, which takes a record `create_node` or `create_nodes` accepted as it takes
/// one its own tool accepted, since it reads the record by its id and writes the status as it stands.
const ASK: &str = "Accepted, and scheduled for nothing. Ask the person once which open increment each goes to. To \
                   place one, send set_requirement_status (for a Requirement) or set_decision_status (for a \
                   Decision) with `status` `accepted`, the `approver` and `scheduled_for`, whichever tool accepted \
                   it; if they name none, leave it. Nothing is placed by itself, and no later reply asks again: \
                   loop_status lists it under `accepted_unscheduled` until it is placed.";

/// Where every one is listed, said when a report shows only the first of them.
const FULL_LIST: &str = "graph_report with `include_open_increments` set to true lists every one.";

/// That the call's time was used before the reading ended.
const NOT_COMPUTED: &str = "What is accepted and scheduled for nothing was not read: this call's time was used up. \
                            Ask again with a larger `time_budget_ms`.";

/// One record as the member and the field name it: its id, its type and its name, with `name_cut` beside the name
/// only when it was cut. The name is left out when the record holds none.
fn item(found: &UnscheduledItem) -> Value {
    let mut entry = Map::new();
    entry.insert("item_id".into(), found.item_id.as_str().into());
    entry.insert("item_type".into(), found.item_type.as_str().into());
    if let Some(name) = &found.name {
        entry.insert("name".into(), name.as_str().into());
        if found.name_cut {
            entry.insert("name_cut".into(), true.into());
        }
    }
    Value::Object(entry)
}

/// The records a commit's list of changes shows newly settled and not placed by the same commit, each by type and
/// id: every Requirement and Decision the commit made, or whose `status` it changed, less those the list shows
/// scheduled in the same commit for one of the open increments. Read from the list alone. The list names only
/// what changed, so a status sent again as it stands is not among them. Whether such a record reads `accepted`
/// now is `checks`' to read.
fn newly_settled(list: &ChangeList, open: &[Open]) -> Vec<(String, String)> {
    let is_open = |id: &str| open.iter().any(|o| o.epoch_id == id);
    let placed: BTreeSet<&str> = list
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Change::LinkCreated {
                link_type,
                from,
                to,
            } if link_type == names::link::SCHEDULED_FOR && is_open(to) => Some(from.as_str()),
            _ => None,
        })
        .collect();
    let mut settled = BTreeSet::new();
    for entry in &list.entries {
        let (record_type, id) = match entry {
            Change::RecordCreated { record_type, id } => (record_type, id),
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } if properties.iter().any(|p| p == "status") => (record_type, id),
            _ => continue,
        };
        if matches!(
            record_type.as_str(),
            names::record::REQUIREMENT | names::record::DECISION
        ) && !placed.contains(id.as_str())
        {
            settled.insert((id.clone(), record_type.clone()));
        }
    }
    settled
        .into_iter()
        .map(|(id, record_type)| (record_type, id))
        .collect()
}

/// The member of a write's `increment`, or nothing: what this write left newly accepted and scheduled for nothing,
/// the open increments to choose among, and the one ask. `list` is the list of changes of the write's commit and
/// `open` the open increments the stage has read. Nothing is read unless the list shows a requirement or a
/// decision made or with its `status` changed, and not scheduled by the same commit.
pub(crate) fn after_a_write<B: Below>(
    view: &dyn Reader,
    list: &ChangeList,
    open: &[Open],
) -> Result<Option<Value>, ChecksError> {
    if open.is_empty() {
        return Ok(None);
    }
    let settled = newly_settled(list, open);
    if settled.is_empty() {
        return Ok(None);
    }
    let found = B::unscheduled_among(view, &settled, open)?;
    if found.is_empty() {
        return Ok(None);
    }
    Ok(Some(member(&found, open)))
}

/// The member's shape, from what `checks` answered and the open increments.
fn member(found: &[UnscheduledItem], open: &[Open]) -> Value {
    let mut member = Map::new();
    member.insert("count".into(), found.len().into());
    member.insert(
        "items".into(),
        found
            .iter()
            .take(SHOWN)
            .map(item)
            .collect::<Vec<_>>()
            .into(),
    );
    if found.len() > SHOWN {
        member.insert("not_shown".into(), (found.len() - SHOWN).into());
    }
    member.insert(
        "open".into(),
        open.iter()
            .take(SHOWN)
            .map(named)
            .collect::<Vec<_>>()
            .into(),
    );
    if open.len() > SHOWN {
        member.insert("open_not_shown".into(), (open.len() - SHOWN).into());
    }
    member.insert("ask".into(), ASK.into());
    Value::Object(member)
}

/// The field of `loop_status`'s and `graph_report`'s replies, or nothing on a design with no open increment: how
/// many requirements and ideas are accepted and scheduled for nothing, and the first ten of them, or every one
/// when `every_one` is true. When the call's time was used before the reading ended, the field says so and holds
/// nothing else.
pub(crate) fn on_a_report<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    every_one: bool,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let show = if every_one { usize::MAX } else { SHOWN };
    let Some(found) = B::accepted_unscheduled(view, views, show, until)? else {
        return Ok(None);
    };
    if found.not_computed {
        return Ok(Some(json!({ "not_computed": NOT_COMPUTED })));
    }
    let mut field = Map::new();
    field.insert("count".into(), found.count.into());
    field.insert(
        "items".into(),
        found.items.iter().map(item).collect::<Vec<_>>().into(),
    );
    if found.count > found.items.len() {
        field.insert("not_shown".into(), (found.count - found.items.len()).into());
        field.insert("full_list".into(), FULL_LIST.into());
    }
    Ok(Some(Value::Object(field)))
}

#[cfg(test)]
mod tests {
    use graph::CommitNumber;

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

    fn open(id: &str) -> Open {
        Open {
            epoch_id: id.into(),
            name: format!("The increment {id}"),
            name_cut: false,
        }
    }

    fn found(id: &str, item_type: &str, name: Option<&str>, cut: bool) -> UnscheduledItem {
        UnscheduledItem {
            item_id: id.into(),
            item_type: item_type.into(),
            name: name.map(str::to_string),
            name_cut: cut,
        }
    }

    fn list(entries: Vec<Change>) -> ChangeList {
        ChangeList {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
            entries,
        }
    }

    fn made(record_type: &str, id: &str) -> Change {
        Change::RecordCreated {
            record_type: record_type.into(),
            id: id.into(),
        }
    }

    fn changed(record_type: &str, id: &str, properties: &[&str]) -> Change {
        Change::RecordChanged {
            record_type: record_type.into(),
            id: id.into(),
            properties: properties.iter().map(|p| p.to_string()).collect(),
        }
    }

    fn linked(link_type: &str, from: &str, to: &str) -> Change {
        Change::LinkCreated {
            link_type: link_type.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    /// The three sentences are the ones interface 10 gives, word for word.
    #[test]
    fn each_sentence_is_the_one_the_interface_gives() {
        let ask =
            the_interfaces_sentences("Every write: what `increment` says of an accepted record");
        assert_eq!(ask, vec![ASK.to_string()]);
        let report =
            the_interfaces_sentences("`loop_status`: the reply field `accepted_unscheduled`");
        assert_eq!(
            report,
            vec![FULL_LIST.to_string(), NOT_COMPUTED.to_string()]
        );
    }

    /// What a list of changes shows newly settled: a requirement or a decision made, or with its `status` changed;
    /// not one whose other properties changed, not a record of another type, and not one the same commit scheduled
    /// for an open increment. One scheduled for an increment that is not open is still among them.
    #[test]
    fn the_list_of_changes_says_which_records_were_newly_settled_and_not_placed() {
        let open = [open("epoch:a"), open("epoch:b")];
        let changes = list(vec![
            made("Requirement", "req:made"),
            changed("Requirement", "req:moved", &["name", "status"]),
            changed("Requirement", "req:renamed", &["name"]),
            changed("Decision", "dec:moved", &["status"]),
            made("Capability", "cap:made"),
            changed("DesignEpoch", "epoch:a", &["status"]),
            made("Requirement", "req:placed"),
            linked("SCHEDULED_FOR", "req:placed", "epoch:b"),
            made("Decision", "dec:elsewhere"),
            linked("SCHEDULED_FOR", "dec:elsewhere", "epoch:closed"),
            linked("AUTHORED_BY", "req:made", "who:a"),
        ]);
        assert_eq!(
            newly_settled(&changes, &open),
            vec![
                ("Decision".to_string(), "dec:elsewhere".to_string()),
                ("Decision".to_string(), "dec:moved".to_string()),
                ("Requirement".to_string(), "req:made".to_string()),
                ("Requirement".to_string(), "req:moved".to_string()),
            ]
        );
        assert!(newly_settled(&list(Vec::new()), &open).is_empty());
    }

    /// The member's shape: the count whole, ten records and ten open increments at most with what is left out
    /// counted, a name left out when there is none and marked when it was cut, and the ask.
    #[test]
    fn a_writes_member_holds_the_records_the_open_increments_and_the_ask() {
        let one = member(
            &[found("req:a", "Requirement", Some("A"), false)],
            &[open("epoch:a")],
        );
        assert_eq!(
            one,
            json!({
                "count": 1,
                "items": [{"item_id": "req:a", "item_type": "Requirement", "name": "A"}],
                "open": [{"epoch_id": "epoch:a", "name": "The increment epoch:a"}],
                "ask": ASK,
            })
        );
        let many: Vec<UnscheduledItem> = (0..11)
            .map(|n| found(&format!("req:{n:02}"), "Requirement", None, false))
            .collect();
        let increments: Vec<Open> = (0..12).map(|n| open(&format!("epoch:{n:02}"))).collect();
        let cut = member(&many, &increments);
        assert_eq!(cut["count"], 11);
        assert_eq!(cut["items"].as_array().unwrap().len(), 10);
        assert_eq!(cut["not_shown"], 1);
        assert_eq!(cut["open"].as_array().unwrap().len(), 10);
        assert_eq!(cut["open_not_shown"], 2);
        assert_eq!(
            cut["items"][0],
            json!({"item_id": "req:00", "item_type": "Requirement"})
        );
        assert_eq!(
            item(&found("dec:a", "Decision", Some("A long na…"), true)),
            json!({"item_id": "dec:a", "item_type": "Decision", "name": "A long na…", "name_cut": true})
        );
    }
}
