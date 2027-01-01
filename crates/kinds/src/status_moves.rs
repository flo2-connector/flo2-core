//! The moves of a record's status, kept on the record (detailed design 6, "How a record's status moved"): each with the
//! status before and after, the day it was written, the day it took effect where that was said, the person it was written
//! for and the agent it went through.
//!
//! One rule, run after every ordinary write of a record whatever tool makes it, adds the line and holds the list: a write
//! that leaves the list out, or sends another, changes nothing of it. An import is not asked: whoever wrote the file moved
//! the status, and the list the file holds comes in with the record.
//!
//! flo2-core's own (the owner's words, 2026-12-17 and 2027-01-01). reflow2 keeps the status a record has, and nothing of when
//! or through whom it came to it.

use std::collections::BTreeMap;

use graph::{
    Fields, GraphError, Properties, Record, Rule, RunsRules, Scope, Value, Writer, WriterFacts,
    Written,
};

use crate::common::who_acted::is_an_agent;

/// The property of a record that holds its moves, oldest first. The schema, whose files are reflow2's, does not declare it;
/// both programs name an undeclared property and keep it (interface 11, section 3), as [`crate::root_cause::ROOT_CAUSE`].
pub const STATUS_MOVES: &str = "status_moves";

/// What a line says where nobody was named.
pub const UNKNOWN: &str = "unknown";

const STATUS: &str = "status";
const TOOK_EFFECT: &str = "took_effect";
const FOR: &str = "for";

/// Say of the move this call made of the record's status that `who` signed it, and that it took effect on `day`, the day they
/// acted, where the call gives one. It is written in the list's place, and the rule puts it on the line; where this call moved
/// no status the rule drops it.
pub(crate) fn signed(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    who: &str,
    day: Option<&str>,
) -> Result<(), GraphError> {
    let held = batch.record(record_type, id)?;
    let held = held.as_ref().and_then(|r| r.properties.get(STATUS_MOVES));
    let Some(Value::Map(newest)) = lines(held).last() else {
        return Ok(());
    };
    if day.is_none() && names_somebody(newest) {
        return Ok(());
    }
    let said = [(FOR, Some(who)), (TOOK_EFFECT, day)];
    let said = said
        .into_iter()
        .filter_map(|(name, said)| Some((name.to_string(), Value::String(said?.to_string()))));
    let set = Properties::from_iter([(STATUS_MOVES.to_string(), Value::Map(said.collect()))]);
    batch.change_record(record_type, id, set, &[])?;
    Ok(())
}

/// Whether a line says whom the move was for.
fn names_somebody(line: &BTreeMap<String, Value>) -> bool {
    line.get(FOR).and_then(Value::as_str) != Some(UNKNOWN)
}

/// Register the rule.
pub(crate) fn register(design: &dyn RunsRules) -> Result<(), GraphError> {
    design.register_rule(Rule::after_write(
        "a record keeps the moves of its status",
        Scope::EveryType,
        kept,
    ))
}

fn status_of(properties: &Properties) -> Option<&str> {
    properties.get(STATUS).and_then(Value::as_str)
}

/// The list as the record is to hold it after this write, and written only where the record holds something else.
fn kept(
    batch: &mut dyn Writer,
    written: &Written,
    facts: &WriterFacts,
) -> Result<Fields, GraphError> {
    let Written::RecordPut { record, before } = written else {
        return Ok(Fields::new());
    };
    let held = before.as_ref().and_then(|b| b.properties.get(STATUS_MOVES));
    let now = record.properties.get(STATUS_MOVES);
    let line = match before {
        Some(before) => line(batch, before, record, facts)?,
        None => None,
    };
    let list = match (line, now) {
        (Some(line), _) => {
            let mut moves = lines(held).to_vec();
            moves.push(Value::Map(line));
            Some(Value::List(moves))
        }
        (None, Some(Value::Map(said))) => with_what_was_signed(&*batch, record, lines(held), said)?,
        (None, _) => held.cloned(),
    };
    if list.as_ref() != now {
        let (set, unset) = match list {
            Some(list) => (
                Properties::from_iter([(STATUS_MOVES.to_string(), list)]),
                Vec::new(),
            ),
            None => (Properties::new(), vec![STATUS_MOVES.to_string()]),
        };
        batch.change_record(&record.record_type, &record.id, set, &unset)?;
    }
    Ok(Fields::new())
}

/// The lines of a list kept.
fn lines(held: Option<&Value>) -> &[Value] {
    match held {
        Some(Value::List(moves)) => moves,
        _ => &[],
    }
}

/// The list with the day said put on its newest line, and who signed it where the line names nobody, if that is a move this call
/// made; otherwise as it was. `None` for a record that holds none.
fn with_what_was_signed(
    batch: &dyn Writer,
    record: &Record,
    held: &[Value],
    said: &BTreeMap<String, Value>,
) -> Result<Option<Value>, GraphError> {
    let Some((Value::Map(newest), older)) = held.split_last() else {
        return Ok(None);
    };
    let stood = batch
        .before_writes()
        .record(&record.record_type, &record.id)?;
    let stood = stood.as_ref().and_then(|r| r.properties.get(STATUS_MOVES));
    let mut newest = newest.clone();
    if held.len() > lines(stood).len() {
        if let Some(day) = said.get(TOOK_EFFECT) {
            newest.insert(TOOK_EFFECT.to_string(), day.clone());
        }
        if let Some(who) = said.get(FOR).filter(|_| !names_somebody(&newest)) {
            newest.insert(FOR.to_string(), who.clone());
        }
    }
    let mut moves = older.to_vec();
    moves.push(Value::Map(newest));
    Ok(Some(Value::List(moves)))
}

/// The line of the move this write made; `None` where the status did not move. A record the same call made has not moved: it
/// was made with the status it ends at, though a tool may have written that after the record.
fn line(
    batch: &dyn Writer,
    before: &Record,
    record: &Record,
    facts: &WriterFacts,
) -> Result<Option<BTreeMap<String, Value>>, GraphError> {
    let from = status_of(&before.properties);
    let Some(to) = status_of(&record.properties).filter(|to| Some(*to) != from) else {
        return Ok(None);
    };
    let (record_type, id) = (&record.record_type, &record.id);
    if batch.before_writes().record(record_type, id)?.is_none() {
        return Ok(None);
    }
    let written = batch
        .stamps(record_type, id)?
        .and_then(|s| s.changed)
        .and_then(|at| at.get(..10).map(str::to_string));
    let person = facts.writes_for.as_deref();
    let agent = match (facts.acting_agent.as_deref(), person) {
        (Some(agent), _) => Some(agent),
        // An agent that writes in its own name is the one it went through.
        (None, Some(who)) if is_an_agent(batch, who)? => Some(who),
        _ => None,
    };
    let said = [
        ("from", from),
        ("to", Some(to)),
        ("written", written.as_deref()),
        (FOR, Some(person.unwrap_or(UNKNOWN))),
        ("through", Some(agent.unwrap_or(UNKNOWN))),
    ];
    Ok(Some(
        said.into_iter()
            .filter_map(|(name, value)| Some((name.to_string(), Value::String(value?.to_string()))))
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use graph::stand_in::{StandInBatch, StandInDesign};
    use graph::{Established, Expect, Reader as _, props};

    use super::*;

    const NEED: &str = "Requirement";

    /// A design with every kind's rules, holding a person, an agent and a requirement that is proposed.
    fn design() -> StandInDesign {
        let d = crate::testing::empty();
        crate::register_rules(&d, None).unwrap();
        let mut b = by(&d, None, None);
        for (id, kind) in [("who:ann", "person"), ("who:bot", "automated_agent")] {
            let who = props! {"name" => id, "kind" => kind};
            b.put_record("Contributor", id, who, Expect::New).unwrap();
        }
        b.put_record(NEED, "req:a", need("proposed"), Expect::New)
            .unwrap();
        b.commit().unwrap();
        d
    }

    fn need(status: &str) -> Properties {
        props! {"name" => "It floats", "statement" => "The raft floats.", "status" => status}
    }

    fn by(d: &StandInDesign, person: Option<&str>, agent: Option<&str>) -> StandInBatch {
        let facts = WriterFacts {
            writes_for: person.map(str::to_string),
            established: Established::CallerSaid,
            acting_agent: agent.map(str::to_string),
        };
        d.batch(Duration::from_secs(1), facts).unwrap()
    }

    /// The moves of `req:a`, each as `name=value` in the order of the names, its day shown as `DAY` when it is the one the
    /// record last changed on.
    fn moves(b: &StandInBatch) -> Vec<String> {
        let record = b.record(NEED, "req:a").unwrap().unwrap();
        let changed = b.stamps(NEED, "req:a").unwrap().unwrap().changed.unwrap();
        let Some(Value::List(list)) = record.properties.get(STATUS_MOVES) else {
            return Vec::new();
        };
        list.iter()
            .map(|line| {
                let Value::Map(line) = line else {
                    panic!("no line: {line:?}")
                };
                let said: Vec<String> = line
                    .iter()
                    .map(|(k, v)| format!("{k}={}", v.as_str().unwrap()))
                    .collect();
                said.join(" ").replace(&changed[..10], "DAY")
            })
            .collect()
    }

    fn set(b: &mut StandInBatch, status: &str, acted_at: Option<&str>) {
        b.change_record(NEED, "req:a", props! {"status" => status}, &[])
            .unwrap();
        if let Some(day) = acted_at {
            signed(b, NEED, "req:a", "who:ann", Some(day)).unwrap();
        }
    }

    #[test]
    fn each_move_is_kept_with_who_it_was_for_and_through_whom() {
        let d = design();
        let mut b = by(&d, Some("who:ann"), Some("who:bot"));
        set(&mut b, "accepted", Some("2026-12-08"));
        let first = "for=who:ann from=proposed through=who:bot to=accepted took_effect=2026-12-08 written=DAY";
        assert_eq!(moves(&b), [first]);
        b.commit().unwrap();
        // Nobody named is said, and the first line stays.
        let mut b = by(&d, None, None);
        set(&mut b, "met", None);
        let second = "for=unknown from=accepted through=unknown to=met written=DAY";
        assert_eq!(moves(&b), [first, second]);
        b.commit().unwrap();
        // A day said in a later call, which moves nothing, is not put on the move made before it.
        let mut b = by(&d, Some("who:ann"), None);
        set(&mut b, "met", Some("2026-12-09"));
        assert_eq!(moves(&b), [first, second]);
        b.discard();
        // An agent in its own name is the one it went through.
        let mut b = by(&d, Some("who:bot"), None);
        set(&mut b, "dropped", None);
        let third = "for=who:bot from=met through=who:bot to=dropped written=DAY";
        assert_eq!(moves(&b), [first, second, third]);
        b.discard();
        // A call made for nobody, and signed: the approver is whom it was for.
        let mut b = by(&d, None, None);
        set(&mut b, "dropped", None);
        signed(&mut b, NEED, "req:a", "who:ann", None).unwrap();
        let third = "for=who:ann from=met through=unknown to=dropped written=DAY";
        assert_eq!(moves(&b), [first, second, third]);
    }

    #[test]
    fn a_write_that_moves_no_status_adds_nothing() {
        let d = design();
        let mut b = by(&d, Some("who:ann"), None);
        set(&mut b, "proposed", Some("2026-12-08"));
        let renamed = props! {"name" => "It floats well"};
        b.change_record(NEED, "req:a", renamed, &[]).unwrap();
        // One made in this call, and its status written after it, as `add_decision` does.
        b.put_record(NEED, "req:b", need("proposed"), Expect::New)
            .unwrap();
        b.change_record(NEED, "req:b", props! {"status" => "accepted"}, &[])
            .unwrap();
        for id in ["req:a", "req:b"] {
            let record = b.record(NEED, id).unwrap().unwrap();
            assert!(!record.properties.contains_key(STATUS_MOVES), "{id}");
        }
    }

    #[test]
    fn no_write_takes_the_list_away_or_writes_another() {
        let d = design();
        let mut b = by(&d, Some("who:ann"), None);
        set(&mut b, "accepted", None);
        b.commit().unwrap();
        let mut b = by(&d, Some("who:ann"), None);
        let held = moves(&b);
        assert_eq!(held.len(), 1);
        // The whole record put again without the list, as some tools do; another list; and the list unset.
        b.put_record(NEED, "req:a", need("accepted"), Expect::Existing)
            .unwrap();
        assert_eq!(moves(&b), held);
        let other = Properties::from_iter([(STATUS_MOVES.to_string(), Value::List(Vec::new()))]);
        b.change_record(NEED, "req:a", other.clone(), &[]).unwrap();
        assert_eq!(moves(&b), held);
        b.change_record(
            NEED,
            "req:a",
            Properties::new(),
            &[STATUS_MOVES.to_string()],
        )
        .unwrap();
        assert_eq!(moves(&b), held);
        // A new record takes none from its caller.
        let mut new = need("accepted");
        new.extend(other);
        b.put_record(NEED, "req:c", new, Expect::New).unwrap();
        let record = b.record(NEED, "req:c").unwrap().unwrap();
        assert!(!record.properties.contains_key(STATUS_MOVES));
    }
}
