//! The field `current_increment` of `what_next`'s reply (interface 10, section 11): the current increment and what is
//! next in it, from `planning`'s one reading.

use checks::ChecksError;
use graph::Reader;
use planning::increment::NextInCurrent;
use serde_json::{Map, Value};
use views::Kept;

use super::after_a_write::{no_longer, none_because};
use crate::below::Below;
use crate::increment::named;

/// The field, or nothing on a design with no open increment. `held` is the increment the session said it works on.
pub(crate) fn next<B: Below>(
    view: &dyn Reader,
    kept: &dyn Kept,
    held: Option<&str>,
    limit: usize,
) -> Result<Option<Value>, ChecksError> {
    let next = B::next_in_current(view, kept, held, limit)?;
    Ok(next.map(|next| current_increment(&next, held)))
}

/// The field, from `planning`'s answer: the current increment named as every other field names one, how it came to be
/// current, the counts, and the unfinished items shown; or, with no increment current, the one sentence that says
/// so. In either shape, when the increment the session said it is working on (`held`) is no longer an open one, the
/// field says so in `no_longer`, in the sentence a write's `increment` says it in: a read lets go of nothing, so it
/// is said on every read until the session's next write.
fn current_increment(next: &NextInCurrent, held: Option<&str>) -> Value {
    let now = &next.current;
    let mut field = Map::new();
    if let (Some(id), Some(reads)) = (held, &now.held_not_open) {
        field.insert("no_longer".into(), no_longer(id, reads).into());
    }
    let named_and_read = now.current.as_ref().and_then(|id| {
        let open = now.open.iter().find(|open| &open.epoch_id == id)?;
        Some((id, open, next.scheduled.as_ref()?))
    });
    let Some((id, open, scheduled)) = named_and_read else {
        field.insert("none_because".into(), none_because(now.open.len()).into());
        return Value::Object(field);
    };
    if let Value::Object(name) = named(open) {
        field.extend(name);
    }
    let by = if now.by_session {
        "session"
    } else {
        "worked_out"
    };
    field.insert("by".into(), by.into());
    let shown = scheduled.next.len();
    field.insert(
        "scheduled".into(),
        (scheduled.delivered + scheduled.withdrawn + scheduled.dropped + scheduled.unfinished)
            .into(),
    );
    field.insert("delivered".into(), scheduled.delivered.into());
    field.insert("withdrawn".into(), scheduled.withdrawn.into());
    if scheduled.dropped > 0 {
        field.insert("dropped".into(), scheduled.dropped.into());
    }
    field.insert("shown".into(), shown.into());
    field.insert(
        "not_shown".into(),
        scheduled.unfinished.saturating_sub(shown).into(),
    );
    let items: Vec<Value> = scheduled
        .next
        .iter()
        .map(|item| {
            let mut entry = Map::new();
            entry.insert("item_id".into(), item.item_id.as_str().into());
            entry.insert("item_type".into(), item.item_type.as_str().into());
            // A record that holds nothing it is called by is listed by its id and its type alone.
            if let Some(name) = &item.name {
                entry.insert("name".into(), name.as_str().into());
            }
            if item.name_cut {
                entry.insert("name_cut".into(), true.into());
            }
            // What it waits on is an answer, and no work: `arrival_delta` holds the question.
            if item.not_said {
                entry.insert("not_said".into(), true.into());
            }
            Value::Object(entry)
        })
        .collect();
    field.insert("items".into(), items.into());
    if !scheduled.circle.is_empty() {
        field.insert(
            "needs_in_a_circle".into(),
            needs_in_a_circle(id, &scheduled.circle).into(),
        );
    }
    Value::Object(field)
}

/// That the needs among the unfinished items of `epoch` run in a circle, with every hop of one circle, each item
/// needing the next and the last the first, and the served tool that takes a link off.
fn needs_in_a_circle(epoch: &str, circle: &[String]) -> String {
    let hops = (0..circle.len())
        .map(|i| format!("'{}' needs '{}'", circle[i], circle[(i + 1) % circle.len()]))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "The needs among the unfinished items of '{epoch}' run in a circle ({hops}), so they give no order for \
         those items or for what waits on them: they are listed in order of id, after the items the needs do \
         order. Take one of those DEPENDS_ON links off with delete_edge."
    )
}

#[cfg(test)]
mod tests {
    use checks::plans::Open;
    use planning::increment::{Current, NextItem, NotOpen, Scheduled};
    use serde_json::json;

    use super::*;

    /// The two sentences the interface gives under the field's heading, in its order: that the needs run in a
    /// circle, with its marks, and that no increment is current, with its `{n}`.
    fn the_interfaces_sentences() -> Vec<String> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let document = std::fs::read_to_string(path).expect("interface 10");
        let heading = "\n### `what_next`: the reply field `current_increment`\n";
        let part = &document[document.find(heading).expect("the field's part") + heading.len()..];
        let part = &part[..part.find("\n### ").unwrap_or(part.len())];
        part.split("```text\n")
            .skip(1)
            .map(|rest| rest.split("\n```").next().unwrap().to_string())
            .collect()
    }

    fn open(id: &str, name: &str) -> Open {
        Open {
            epoch_id: id.into(),
            name: name.into(),
            name_cut: false,
        }
    }

    fn item(id: &str, name: &str, cut: bool) -> NextItem {
        NextItem {
            item_id: id.into(),
            item_type: "Capability".into(),
            name: Some(name.into()),
            name_cut: cut,
            not_said: false,
        }
    }

    #[test]
    fn the_field_says_a_circle_and_no_current_increment_in_the_words_of_the_interface() {
        let sentences = the_interfaces_sentences();
        assert_eq!(sentences.len(), 2, "{sentences:?}");
        let circle = sentences[0]
            .replace("{epoch}", "epoch:one")
            .replace("{a}", "cap:a")
            .replace("{b}", "cap:b");
        assert!(!circle.contains('{'), "{circle}");
        assert_eq!(
            needs_in_a_circle("epoch:one", &["cap:a".to_string(), "cap:b".to_string()]),
            circle
        );
        // The sentence that says no increment is current is the one a write's `increment` says.
        let none = sentences[1].replace("{n}", "2");
        assert!(!none.contains('{'), "{none}");
        assert_eq!(none_because(2), none);
        let field = current_increment(
            &NextInCurrent {
                current: Current {
                    open: vec![
                        open("epoch:one", "The first"),
                        open("epoch:two", "The second"),
                    ],
                    ..Current::default()
                },
                scheduled: None,
            },
            None,
        );
        assert_eq!(field, json!({"none_because": none}));

        // A circle of three is said hop by hop, the last item needing the first.
        assert!(
            needs_in_a_circle(
                "epoch:one",
                &[
                    "cap:a".to_string(),
                    "cap:b".to_string(),
                    "cap:c".to_string()
                ]
            )
            .contains("('cap:a' needs 'cap:b', 'cap:b' needs 'cap:c', 'cap:c' needs 'cap:a')")
        );
        let field = current_increment(
            &NextInCurrent {
                current: Current {
                    open: vec![open("epoch:one", "The first")],
                    current: Some("epoch:one".into()),
                    ..Current::default()
                },
                scheduled: Some(Scheduled {
                    delivered: 1,
                    withdrawn: 2,
                    dropped: 1,
                    unfinished: 3,
                    next: vec![item("cap:c", "The third", false)],
                    circle: vec!["cap:a".into(), "cap:b".into()],
                }),
            },
            None,
        );
        assert_eq!(
            field,
            json!({"epoch_id": "epoch:one", "name": "The first", "by": "worked_out",
                   "scheduled": 7, "delivered": 1, "withdrawn": 2, "dropped": 1, "shown": 1, "not_shown": 2,
                   "items": [{"item_id": "cap:c", "item_type": "Capability", "name": "The third"}],
                   "needs_in_a_circle": circle})
        );
    }

    #[test]
    fn the_field_names_the_increment_as_the_other_fields_do_and_marks_a_name_that_was_cut() {
        let field = current_increment(
            &NextInCurrent {
                current: Current {
                    open: vec![Open {
                        epoch_id: "epoch:one".into(),
                        name: "A long name…".into(),
                        name_cut: true,
                    }],
                    current: Some("epoch:one".into()),
                    by_session: true,
                    ..Current::default()
                },
                scheduled: Some(Scheduled {
                    unfinished: 1,
                    next: vec![item("cap:a", "Another long name…", true)],
                    ..Scheduled::default()
                }),
            },
            Some("epoch:one"),
        );
        assert_eq!(
            field,
            json!({"epoch_id": "epoch:one", "name": "A long name…", "name_cut": true, "by": "session",
                   "scheduled": 1, "delivered": 0, "withdrawn": 0, "shown": 1, "not_shown": 0,
                   "items": [{"item_id": "cap:a", "item_type": "Capability", "name": "Another long name…",
                              "name_cut": true}]})
        );
        // What the session holds is said only when it is no longer an open increment: here it is the current one.
        assert!(field.get("no_longer").is_none());
        // The field's name comes before each of reflow2's nine, so it is the first member of the reply as written.
        for theirs in [
            "marked",
            "ranked",
            "unexplored",
            "open_total",
            "not_shown",
            "unranked_pool",
            "rotation",
            "note",
            "shaping",
        ] {
            assert!(
                crate::on_checks::what_next::CURRENT_INCREMENT < theirs,
                "{theirs}"
            );
        }
    }

    #[test]
    fn a_word_of_the_session_that_no_longer_holds_is_said_in_every_shape_as_a_write_says_it() {
        for reads in [NotOpen::Reads("arrived".into()), NotOpen::Gone] {
            // The sentence is the one a write's `increment` says, made by the one function.
            let said = no_longer("epoch:said", &reads);
            assert!(
                said.starts_with("'epoch:said', which this session said it was working on, "),
                "{said}"
            );
            // Beside the increment worked out.
            let worked_out = NextInCurrent {
                current: Current {
                    open: vec![open("epoch:one", "The first")],
                    current: Some("epoch:one".into()),
                    held_not_open: Some(reads.clone()),
                    ..Current::default()
                },
                scheduled: Some(Scheduled {
                    unfinished: 1,
                    next: vec![item("cap:a", "The first step", false)],
                    ..Scheduled::default()
                }),
            };
            assert_eq!(
                current_increment(&worked_out, Some("epoch:said")),
                json!({"epoch_id": "epoch:one", "name": "The first", "by": "worked_out",
                       "scheduled": 1, "delivered": 0, "withdrawn": 0, "shown": 1, "not_shown": 0,
                       "items": [{"item_id": "cap:a", "item_type": "Capability", "name": "The first step"}],
                       "no_longer": said})
            );
            // Beside the sentence that no increment is current: with open increments, and with none.
            for open_now in [vec![open("epoch:one", "The first")], vec![]] {
                let none = NextInCurrent {
                    current: Current {
                        open: open_now.clone(),
                        held_not_open: Some(reads.clone()),
                        ..Current::default()
                    },
                    scheduled: None,
                };
                assert_eq!(
                    current_increment(&none, Some("epoch:said")),
                    json!({"none_because": none_because(open_now.len()), "no_longer": said})
                );
            }
        }
        assert!(none_because(0).contains("this design holds no open increment"));
    }

    #[test]
    fn an_item_that_holds_nothing_it_is_called_by_is_listed_without_a_name() {
        let field = current_increment(
            &NextInCurrent {
                current: Current {
                    open: vec![open("epoch:one", "The first")],
                    current: Some("epoch:one".into()),
                    ..Current::default()
                },
                scheduled: Some(Scheduled {
                    unfinished: 1,
                    next: vec![NextItem {
                        item_id: "dec:bare".into(),
                        item_type: "Decision".into(),
                        name: None,
                        name_cut: false,
                        not_said: false,
                    }],
                    ..Scheduled::default()
                }),
            },
            None,
        );
        assert_eq!(
            field["items"],
            json!([{"item_id": "dec:bare", "item_type": "Decision"}])
        );
    }
}
