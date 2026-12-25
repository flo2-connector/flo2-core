//! Recording a statistical test on a check: the record as it was sent, each assumption as a constraint the check rests
//! on, what it spends of the budget its record names for its level, and, at the first write that attaches its data, the
//! lock of its criteria.
//!
//! Drawn from reflow2 0.105.0's `hypothesis.rs` (`record_hypothesis_test`, `criterion_nodes`, `criterion_fields`,
//! `assumption_id`, `HypothesisRecorded`), with its words and its order, but that a budget which is withdrawn is said to
//! be (the owner's word of 2026-12-25). A second write keeps the first lock, writes the
//! assumptions it has over the ones of the same place, and lets go of any the first had more of: they stay, with
//! whatever stands against them, and the check no longer rests on them.

use std::collections::BTreeMap;

use graph::{Properties, Reader, Value, Writer};
use schema::names::{link, record};
use serde::Serialize;
use serde_json::Value as Json;

use super::hypothesis_test::{
    AlphaSpent, CRITERIA_AT_DATA, CriteriaLock, HYPOTHESIS_TEST, HypothesisTest, LockedField,
    canonical,
};
use crate::Refused;
use crate::common::fields::revise_or_create;
use crate::common::near_match::withdrawing;

/// One assumption written when a test is recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssumptionWritten {
    pub id: String,
    pub text: String,
}

/// What recording a test wrote, as the reply says it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TestRecorded {
    pub test: String,
    /// What the check reads once the call has written all it says, in a sentence: put here by [`super::add`], which asks it
    /// after its last write.
    pub reads: String,
    pub assumptions: Vec<AssumptionWritten>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_spent: Option<AlphaSpent>,
    /// Why the test spends nothing of a budget, when it does not: none is tied to it, or the one its record names is
    /// withdrawn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_note: Option<String>,
    /// `taken` at the first write that attached data; `kept` when an earlier one's stands.
    pub criteria_lock: &'static str,
    /// The records the lock holds.
    pub criteria_locked: Vec<String>,
}

/// The id of a test's assumption in this place, counted from 1.
fn assumption_id(check: &str, place: usize) -> String {
    let local = check.split_once(':').map_or(check, |(_, rest)| rest);
    format!("con:{local}-assumption-{place}")
}

/// The fields that decide in a record that is a criterion.
fn criterion_fields(record_type: &str) -> &'static [&'static str] {
    match record_type {
        record::CONSTRAINT => &["limit", "statement"],
        record::DECISION => &["decision", "chose"],
        record::REQUIREMENT => &["statement"],
        _ => &["statement", "description"],
    }
}

fn text(value: impl Into<String>) -> Value {
    Value::String(value.into())
}

fn properties<const N: usize>(pairs: [(&str, Value); N]) -> Properties {
    pairs.into_iter().map(|(k, v)| (k.into(), v)).collect()
}

/// Record the test `block` holds, read already as `test`, on the check `id`, which is there with all else the call wrote
/// of it. `attached_at` is the date the call gave the run. What the check then reads is left empty.
pub(super) fn record_test(
    batch: &mut dyn Writer,
    id: &str,
    (block, test): (&Json, HypothesisTest),
    attached_at: Option<&str>,
) -> Result<TestRecorded, Refused> {
    let kept = batch.record(record::VERIFICATION, id)?;
    let had_lock = kept
        .and_then(|check| check.properties.get(CRITERIA_AT_DATA).cloned())
        .is_some_and(|lock| lock.as_str().is_some());
    let set = properties([
        (HYPOTHESIS_TEST, text(canonical(block))),
        ("computed", Value::Bool(true)),
    ]);
    batch.change_record(record::VERIFICATION, id, set, &[])?;
    let assumptions = write_assumptions(batch, id, &test)?;
    let (alpha_spent, alpha_note) = spend(batch, id, &test)?;
    if !had_lock {
        let fields = criteria_now(&*batch, id, &test)?;
        let lock = CriteriaLock::taken(attached_at, &test, &fields);
        let set = properties([(CRITERIA_AT_DATA, text(lock.as_kept()))]);
        batch.change_record(record::VERIFICATION, id, set, &[])?;
    }
    let locked = batch
        .record(record::VERIFICATION, id)?
        .and_then(|check| CriteriaLock::of(&check.properties));
    Ok(TestRecorded {
        reads: String::new(),
        test: test.test,
        assumptions,
        alpha_spent,
        alpha_note,
        criteria_lock: if had_lock { "kept" } else { "taken" },
        criteria_locked: locked.into_iter().flat_map(|lock| lock.records()).collect(),
    })
}

/// Each assumption as a constraint taken as given, which an objection can attack, and the check resting on it.
fn write_assumptions(
    batch: &mut dyn Writer,
    check: &str,
    test: &HypothesisTest,
) -> Result<Vec<AssumptionWritten>, Refused> {
    let mut written = Vec::new();
    for (place, said) in test.assumptions.iter().enumerate() {
        let id = assumption_id(check, place + 1);
        let statement = format!("An assumption of the test {}: {said}", test.named());
        let set = properties([
            ("name", text(said)),
            ("statement", text(statement)),
            ("statement_kind", text("proposition")),
            ("taken_as_given", Value::Bool(true)),
        ]);
        revise_or_create(batch, record::CONSTRAINT, &id, set)?;
        batch.put_link(
            link::DEPENDS_ON,
            record::VERIFICATION,
            check,
            record::CONSTRAINT,
            &id,
            Properties::new(),
        )?;
        written.push(AssumptionWritten {
            id,
            text: said.clone(),
        });
    }
    for place in test.assumptions.len() + 1.. {
        let id = assumption_id(check, place);
        if batch.record(record::CONSTRAINT, &id)?.is_none() {
            break;
        }
        batch.delete_link(link::DEPENDS_ON, check, &id)?;
    }
    Ok(written)
}

/// Tie the test to the budget its record names for its level: a link that is there is kept as it is, and one that is not
/// is drawn, with the level it was run at as its share when the budget has a limit. Else why none is tied.
///
/// One an accepted decision has withdrawn is tied as the record names it, and nothing is spent of it, as every read says
/// (the owner's rule of 2026-12-23, that what is withdrawn counts nowhere): the link counts once the withdrawal is taken
/// back.
fn spend(
    batch: &mut dyn Writer,
    check: &str,
    test: &HypothesisTest,
) -> Result<(Option<AlphaSpent>, Option<String>), Refused> {
    let Some(budget) = test.alpha_node.as_deref() else {
        let note = "the record names no design node for α (`alpha.source.design_node`), so nothing ties the test to the \
                    design's significance level: give α that source in flo2-calc";
        return Ok((None, Some(note.into())));
    };
    let Some(held) = batch.record(record::CONSTRAINT, budget)? else {
        let note = format!(
            "the record names {budget} for α, and no Constraint of this design holds that id, so nothing was drawn"
        );
        return Ok((None, Some(note)));
    };
    let withdrawn_by = withdrawing(&*batch, budget)?;
    let spent = |contribution, edge| {
        if withdrawn_by.is_empty() {
            let spent = AlphaSpent {
                constraint_id: budget.to_string(),
                contribution,
                edge,
            };
            return (Some(spent), None);
        }
        let link = match edge {
            "kept" => "was there already and is kept",
            _ => "was drawn",
        };
        let note = format!(
            "the record names {budget} for α, which is withdrawn (by {}), so it counts for nothing and this test \
             spends nothing of it. Its CONSTRAINS link to the test {link}, as the record names it, and counts again if \
             the withdrawal is taken back",
            withdrawn_by.join(", ")
        );
        (None, Some(note))
    };
    if let Some(link) = batch.link(link::CONSTRAINS, budget, check)? {
        let share = link.properties.get("contribution").and_then(Value::as_f64);
        return Ok(spent(share, "kept"));
    }
    let limit = held.properties.get("limit").and_then(Value::as_f64);
    let share = limit.and(test.level());
    let note = format!(
        "the α this test was run at, from its kept record ({})",
        test.named()
    );
    let mut set = properties([
        ("basis", text("evidence")),
        ("source", text(check)),
        ("note", text(note)),
    ]);
    if let Some(share) = share {
        set.insert("contribution".into(), Value::Float(share));
        if let Some(unit) = held.properties.get("unit").and_then(Value::as_str) {
            set.insert("unit".into(), text(unit));
        }
    }
    batch.put_link(
        link::CONSTRAINS,
        record::CONSTRAINT,
        budget,
        record::VERIFICATION,
        check,
        set,
    )?;
    Ok(spent(share, "drawn"))
}

/// The fields that decide in each record that is a criterion of the test now: the one its level comes from, what the
/// check verifies, and each decision that governs it. In order of id.
fn criteria_now(
    reader: &dyn Reader,
    check: &str,
    test: &HypothesisTest,
) -> Result<Vec<LockedField>, Refused> {
    let mut criteria = BTreeMap::new();
    let mut take = |id: &str, only: Option<&str>| -> Result<(), Refused> {
        if let Some(held) = reader.record_by_id(id)?.one()
            && only.is_none_or(|record_type| held.record_type == record_type)
        {
            criteria.insert(held.id.clone(), held);
        }
        Ok(())
    };
    if let Some(level) = &test.alpha_node {
        take(level, None)?;
    }
    for verified in reader.links_out(check, Some(link::VERIFIES))? {
        take(&verified?.to, None)?;
    }
    for governing in reader.links_out(check, Some(link::GOVERNED_BY))? {
        take(&governing?.to, Some(record::DECISION))?;
    }
    let fields = criteria.into_values().flat_map(|held| {
        criterion_fields(&held.record_type)
            .iter()
            .map(move |field| LockedField {
                record_type: held.record_type.clone(),
                id: held.id.clone(),
                field: (*field).to_string(),
                said: CriteriaLock::shown(held.properties.get(*field)),
            })
    });
    Ok(fields.collect())
}

#[cfg(test)]
mod tests {
    use graph::stand_in::StandInBatch;
    use serde_json::{Map, json};

    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use crate::verification::{AddVerification, Added, VerifyTarget, add};

    /// A record as flo2-calc writes it, with these assumptions, at this level.
    fn block(alpha: &str, assumptions: &[&str]) -> Map<String, Json> {
        let block = json!({
            "test": "t_test_two_sample", "title": "two means", "h0": "equal", "h1": "different",
            "alternative": "two-sided", "alpha": {"value": alpha, "source": {"design_node": "con:level"}},
            "n": ["10", "10"], "p_value": {"value": "0.01"}, "decision": "reject H0", "reject_h0": true,
            "assumptions": assumptions,
        });
        block.as_object().unwrap().clone()
    }

    fn check(block: Map<String, Json>) -> AddVerification {
        AddVerification {
            id: "ver:a".into(),
            name: Some("The two differ".into()),
            verifies: Some(vec![VerifyTarget {
                target_type: None,
                target_id: "req:claim".into(),
            }]),
            hypothesis_block: Some(block),
            ..Default::default()
        }
    }

    fn write(b: &mut StandInBatch, args: AddVerification) -> Result<Added, Refused> {
        add(b, args, &[], &|_, id| Ok(format!("{id} as it reads")))
    }

    fn with_a_claim_and_a_budget() -> graph::stand_in::StandInDesign {
        let (d, _) = design();
        put(
            &d,
            "Requirement",
            "req:claim",
            &[("name", "They differ"), ("statement", "They differ.")],
        );
        let mut b = batch(&d);
        let level = properties([
            ("name", text("The level")),
            ("statement", text("Five in a hundred.")),
            ("limit", Value::Float(0.05)),
            ("unit", text("share")),
        ]);
        b.put_record(record::CONSTRAINT, "con:level", level, graph::Expect::New)
            .unwrap();
        b.commit().unwrap();
        d
    }

    #[test]
    fn a_record_that_cannot_be_read_writes_nothing_of_the_call() {
        let d = with_a_claim_and_a_budget();
        let mut b = batch(&d);
        let mut sent = block("0.05", &["independent"]);
        sent.remove("decision");
        let words = refusal(write(&mut b, check(sent)));
        assert_eq!(
            words,
            "`add_verification`: `hypothesis_block.decision` is missing or not a string: it is the decision at α, in \
             the record's words, as flo2-calc's record writes it. Nothing was written."
        );
        assert!(b.commit().unwrap().changes.entries.is_empty());
    }

    #[test]
    fn a_first_record_takes_the_lock_and_a_second_keeps_it_and_lets_go_of_what_it_no_longer_assumes()
     {
        let d = with_a_claim_and_a_budget();
        let mut b = batch(&d);
        let mut first = check(block("0.05", &["independent", "normal"]));
        first.status = Some("passing".into());
        first.last_run_at = Some("2026-06-01".into());
        let first = write(&mut b, first).unwrap().test.unwrap();
        assert_eq!(first.reads, "ver:a as it reads");
        assert_eq!(first.criteria_lock, "taken");
        assert_eq!(first.criteria_locked, ["con:level", "req:claim"]);
        assert_eq!(first.assumptions[1].id, "con:a-assumption-2");
        let spent = first.alpha_spent.unwrap();
        assert_eq!((spent.contribution, spent.edge), (Some(0.05), "drawn"));
        let share = b
            .link(link::CONSTRAINS, "con:level", "ver:a")
            .unwrap()
            .unwrap();
        assert_eq!(share.properties["unit"], text("share"));
        let held = |b: &StandInBatch| {
            let check = b.record(record::VERIFICATION, "ver:a").unwrap().unwrap();
            assert_eq!(check.properties["computed"], Value::Bool(true));
            check.properties[CRITERIA_AT_DATA].clone()
        };
        let lock = held(&b);

        let mut second = check(block("0.01", &["rank order"]));
        second.status = Some("passing".into());
        second.last_run_at = Some("2026-07-01".into());
        let second = write(&mut b, second).unwrap().test.unwrap();
        assert_eq!(second.criteria_lock, "kept");
        assert_eq!(held(&b), lock);
        let spent = second.alpha_spent.unwrap();
        assert_eq!((spent.contribution, spent.edge), (Some(0.05), "kept"));
        let rests_on: Vec<String> = b
            .links_out("ver:a", Some(link::DEPENDS_ON))
            .unwrap()
            .map(|l| l.unwrap().to)
            .collect();
        assert_eq!(rests_on, ["con:a-assumption-1"]);
        let one = b
            .record(record::CONSTRAINT, "con:a-assumption-1")
            .unwrap()
            .unwrap();
        assert_eq!(one.properties["name"], text("rank order"));
        assert!(
            b.record(record::CONSTRAINT, "con:a-assumption-2")
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn a_level_with_no_budget_to_spend_says_so() {
        let d = with_a_claim_and_a_budget();
        let mut b = batch(&d);
        let mut sent = block("0.05", &[]);
        sent.insert("alpha".into(), json!({"value": "0.05"}));
        let test = write(&mut b, check(sent.clone())).unwrap().test.unwrap();
        assert!(
            test.alpha_note
                .unwrap()
                .starts_with("the record names no design node")
        );
        assert_eq!(test.criteria_locked, ["req:claim"]);
        sent.insert(
            "alpha".into(),
            json!({"value": "0.05", "source": {"design_node": "req:claim"}}),
        );
        let test = write(&mut b, check(sent)).unwrap().test.unwrap();
        assert!(
            test.alpha_note
                .unwrap()
                .contains("no Constraint of this design holds that id")
        );
        assert_eq!(test.alpha_spent, None);
    }
}
