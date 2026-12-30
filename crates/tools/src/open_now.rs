//! `loop_status`' field `open_now`: what is open in a design now, and through a hub's own design what is open in each of its
//! designs (interface 10, section 11; detailed design 11). The shapes and every sentence are here, each once.
//!
//! One design's reading is `checks`' (`reports/open_now.rs`); a hub's are read before the handler runs (`hub::place`).

use checks::reports::open_now::{Item, Listed, OpenNow};
use checks::{ChecksError, Until};
use hub::place::Places;
use serde_json::{Map, Value, json};

use crate::answer::budget::chars_of;
use crate::below::Below;
use crate::served::GivenOf;

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "open_now";

/// How long open work may stay as it is before it is named as not having moved, in days: four weeks.
pub(crate) const STILL_FOR: i64 = 28;

/// The least room the field is given, in characters, however small the reply is asked to be.
const LEAST: usize = 600;

/// How many of each part are named: as many as `checks` keeps, and fewer when the field would be over its room.
const NAMED: [usize; 3] = [checks::reports::open_now::LISTED, 1, 0];

/// What the rows say, part by part.
const HOW: &str = "What is open now, one row for each design with something open. `increment` is the one being worked on, \
                   worked out as `what_next` does; `moved_last` is another one a change was recorded for later. \
                   `to_close`: every step is done, and closing it is the owner's. `broken`: a defect that reads open and \
                   that no recorded change may have fixed. `cause_not_looked_for`: a defect nobody has looked for the \
                   cause of. `fix_not_confirmed`: a recorded change may have fixed the defect, and nothing says that it \
                   did; ask, then draw INVALIDATES from the change to the finding. `waits_for_a_person`: a question put \
                   to someone, or a decision they were asked to settle. `not_moved`: an increment that was begun, or a \
                   broken thing, that nothing recorded has touched for 28 days. A `count` is whole, and `first` names a \
                   few. To go on in one design, pass its id as `member`.";

/// What is said in place of all of it when the call's time was used up.
const NOT_COMPUTED: &str = "The time of the call ran out before what is open was read. Call again with a larger \
                            `time_budget_ms`.";

/// The field: the row of the design the call runs on, or, on a hub's own design, a row for each of the hub's designs that
/// was read; a member's, in a call to every design, has none, since its row is there. None when nothing is open and every
/// design was read. `budget` is what the whole reply is held to.
pub(crate) fn on_the_loop<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    places: Option<&Places>,
    budget: usize,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let still_since = days_before(&given.today, STILL_FOR);
    let here = given.design.id.as_str();
    let room = (budget / 3).max(LEAST);
    if let Some((places, across)) = places.and_then(|p| Some((p, p.open.as_ref()?))) {
        // One of the hub's others: its row is among the hub's own.
        if places.hub.as_deref() != Some(here) {
            return Ok(None);
        }
        let rows = across.read.iter().map(|of| Row {
            design: &of.design,
            name: &of.name,
            // An id of a member's is given as the hub's caller passes it back: with the member's own in front.
            mark: (of.design != here).then_some(of.design.as_str()),
            open: &of.open,
        });
        let rows: Vec<Row<'_>> = rows.collect();
        return Ok(field(&rows, &across.not_read, &still_since, room));
    }
    use views::Results as _;
    let held = given.session.working_on.as_deref();
    let open = match B::open_now(view, &*given.views.kept_of(view), held, until) {
        Ok(open) => open,
        Err(ChecksError::Stopped) => return Ok(Some(json!({"not_computed": NOT_COMPUTED}))),
        Err(e) => return Err(e),
    };
    let row = Row {
        design: here,
        name: &given.design.name,
        mark: None,
        open: &open,
    };
    Ok(field(&[row], &[], &still_since, room))
}

/// The day `days` before `today`, or a day before every other when `today` is none.
pub(crate) fn days_before(today: &str, days: i64) -> String {
    schema::dates::parse_day(today)
        .map(|day| schema::dates::civil_from_days(day - days))
        .unwrap_or_default()
}

/// One design's row, before it is made.
#[derive(Debug, Clone, Copy)]
struct Row<'a> {
    design: &'a str,
    name: &'a str,
    /// The design whose mark its ids carry, when it is not the one the call runs on.
    mark: Option<&'a str>,
    open: &'a OpenNow,
}

/// The field in `room` characters. Fewer names in every row first, then no `how`, and a row left out last: the counts and
/// the increment say most.
fn field(
    rows: &[Row<'_>],
    not_read: &[(String, String)],
    still_since: &str,
    room: usize,
) -> Option<Value> {
    let with_something: Vec<&Row<'_>> = rows.iter().filter(|r| !r.open.is_nothing()).collect();
    if with_something.is_empty() && not_read.is_empty() {
        return None;
    }
    let mut field = Map::new();
    if rows.len() > with_something.len() {
        let none = rows.len() - with_something.len();
        field.insert("nothing_open_in".into(), json!(none));
    }
    if !not_read.is_empty() {
        let rows = not_read
            .iter()
            .map(|(design, why)| json!({"design": design, "why": why}));
        field.insert("not_read".into(), rows.collect());
    }
    field.insert("how".into(), json!(HOW));
    let made = |named: usize| -> Value {
        let mut whole = field.clone();
        let rows = with_something.iter().map(|r| r.made(named, still_since));
        whole.insert("designs".into(), rows.collect());
        Value::Object(whole)
    };
    let mut whole = made(NAMED[0]);
    for named in &NAMED[1..] {
        if chars_of(&whole) <= room {
            break;
        }
        whole = made(*named);
    }
    if chars_of(&whole) > room
        && let Some(whole) = whole.as_object_mut()
    {
        whole.remove("how");
    }
    let mut left_out: Vec<Value> = Vec::new();
    while chars_of(&whole) > room
        && let Some(rows) = whole["designs"].as_array_mut()
        && rows.len() > 1
        && let Some(last) = rows.pop()
    {
        left_out.insert(0, last["design"].clone());
        whole["not_shown"] = json!(left_out);
    }
    Some(whole)
}

impl Row<'_> {
    fn made(&self, named: usize, still_since: &str) -> Value {
        let open = self.open;
        let mut row = Map::from_iter([
            ("design".to_string(), json!(self.design)),
            ("name".to_string(), json!(self.name)),
        ]);
        if let Some(work) = &open.at_work {
            let mut increment = self.item(&work.increment);
            increment.insert("steps_done".into(), json!(work.done));
            increment.insert("steps_left".into(), json!(work.left));
            if named > 0 {
                increment.insert("next".into(), self.items(&work.next, named));
            }
            row.insert("increment".into(), Value::Object(increment));
        }
        if let Some(last) = &open.moved_last {
            let mut moved = self.item(&last.item);
            moved.insert("on".into(), json!(last.on));
            row.insert("moved_last".into(), Value::Object(moved));
        }
        for (part, listed) in [
            ("to_close", &open.to_close),
            ("broken", &open.broken),
            ("cause_not_looked_for", &open.cause_not_looked_for),
            ("fix_not_confirmed", &open.fix_not_confirmed),
        ] {
            let Listed { count, first } = listed;
            put(&mut row, part, *count, named, || self.items(first, named));
        }
        put(&mut row, "waits_for_a_person", open.waiting, named, || {
            let waits = open.waits_for.iter().take(named).map(|waits| {
                let mut one = self.item(&waits.item);
                if let Some(on) = &waits.on {
                    one.insert("contributor_id".into(), json!(self.marked(on)));
                }
                Value::Object(one)
            });
            waits.collect()
        });
        let (count, stillest) = open.moved.before(still_since);
        put(&mut row, "not_moved", count, named, || {
            let still = stillest.iter().take(named).map(|moved| {
                let mut one = self.item(&moved.item);
                one.insert("since".into(), json!(moved.on));
                Value::Object(one)
            });
            still.collect()
        });
        Value::Object(row)
    }

    fn items(&self, items: &[Item], named: usize) -> Value {
        let items = items.iter().take(named);
        items.map(|i| Value::Object(self.item(i))).collect()
    }

    fn item(&self, item: &Item) -> Map<String, Value> {
        let mut made = Map::from_iter([("id".to_string(), json!(self.marked(&item.id)))]);
        if let Some(name) = &item.name {
            made.insert("name".into(), json!(name));
        }
        made
    }

    fn marked(&self, id: &str) -> String {
        match self.mark {
            Some(design) => format!("{design}:{id}"),
            None => id.to_string(),
        }
    }
}

/// A part of a row, when there is any of it.
fn put(
    row: &mut Map<String, Value>,
    part: &str,
    count: usize,
    named: usize,
    first: impl Fn() -> Value,
) {
    if count == 0 {
        return;
    }
    let mut made = json!({"count": count});
    if named > 0 {
        made["first"] = first();
    }
    row.insert(part.into(), made);
}

#[cfg(test)]
mod tests {
    use super::*;
    use checks::reports::open_now::{AtWork, LastMoved, Moved, Waits};

    /// The blocks of one kind the interface gives for the field, in its order.
    fn blocks(kind: &str) -> Vec<String> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let text = std::fs::read_to_string(path).expect("interface 10 is read");
        let from = text
            .split_once("### `loop_status`: the reply field `open_now`\n")
            .expect("the field has a section")
            .1;
        let section = from.split("\n### ").next().unwrap_or(from);
        section
            .split(&format!("```{kind}\n"))
            .skip(1)
            .filter_map(|block| block.split("\n```").next())
            .map(str::to_string)
            .collect()
    }

    fn item(id: &str, name: &str) -> Item {
        Item {
            id: id.into(),
            name: Some(name.into()),
        }
    }

    #[test]
    fn the_sentences_are_the_interfaces_word_for_word() {
        assert_eq!(blocks("text"), [HOW, NOT_COMPUTED]);
        assert!(HOW.contains(&format!("for {STILL_FOR} days")));
    }

    #[test]
    fn a_hubs_rows_are_the_worked_examples() {
        let mill = OpenNow {
            at_work: Some(AtWork {
                increment: item("epoch:wheel", "The wheel turns"),
                done: 2,
                left: 1,
                next: vec![item("cap:brake", "A brake")],
            }),
            waiting: 1,
            waits_for: vec![Waits {
                item: item("q:wood", "Oak or elm?"),
                on: Some("who:ann".into()),
            }],
            ..OpenNow::default()
        };
        let dam = OpenNow {
            broken: Listed {
                count: 1,
                first: vec![item("fact:leak", "It leaks at the gate")],
            },
            moved: LastMoved::of(vec![Moved {
                item: item("fact:leak", "It leaks at the gate"),
                on: "2026-11-02".into(),
            }]),
            ..OpenNow::default()
        };
        let farm = OpenNow::default();
        let (here, other) = ("0123456789abcdef", "fedcba9876543210");
        let row = |design, name, open, mark| Row {
            design,
            name,
            mark,
            open,
        };
        let rows = [
            row(here, "The mill", &mill, None),
            row(other, "The dam", &dam, Some(other)),
            row("1111111111111111", "The farm", &farm, None),
        ];
        let still_since = days_before("2026-12-28", STILL_FOR);
        assert_eq!(still_since, "2026-11-30");
        let example: Value = serde_json::from_str(&blocks("json")[0]).expect("the example reads");
        assert_eq!(field(&rows, &[], &still_since, 10_000), Some(example));

        // Held to its size, the names go first, then what the parts mean, then rows, each of them said.
        let of = |room| field(&rows, &[], &still_since, room).expect("something is open");
        let fewer = of(chars_of(&of(10_000)) - 1);
        assert!(fewer["designs"][1]["broken"].get("first").is_none() && fewer["how"].is_string());
        let short = of(600);
        assert!(short.get("how").is_none(), "{short}");
        let one = of(150);
        assert_eq!(one["not_shown"], json!([other]));
    }

    #[test]
    fn nothing_open_is_no_field_and_a_design_not_read_is_one() {
        assert_eq!(field(&[], &[], "2026-11-30", 10_000), None);
        let not_read = [("0123456789abcdef".to_string(), "it is moving".to_string())];
        let field = field(&[], &not_read, "2026-11-30", 10_000).expect("one was not read");
        assert_eq!(field["not_read"][0]["why"], "it is moving");
    }
}
