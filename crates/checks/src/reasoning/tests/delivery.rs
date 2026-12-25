//! A requirement read by whether it is delivered, and delivery with the steps that conclude a requirement read too.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Properties, Record, props};
use schema::names::{link, record};

use super::super::Reasoning;
use super::super::outside::{Outside, TheDesign};
use super::super::rules::Truth::{Holds, Unknown};
use super::Design;
use crate::check::ChecksError;
use crate::gaps::budget::Verdict;
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::{AsksSteps, Standing};

/// A function that is built and checked and satisfies the requirement, its link saying this much of the coverage.
pub(super) fn built(design: Design, function: &str, requirement: &str, coverage: &str) -> Design {
    let (file, check) = (format!("art:{function}"), format!("ver:{function}"));
    design
        .with(
            record::CAPABILITY,
            function,
            props! { "status" => "realized" },
        )
        .with(record::ARTIFACT, &file, props! { "checksum" => "sha256:1" })
        .with(
            record::VERIFICATION,
            &check,
            props! { "status" => "passing" },
        )
        .link(link::REALIZES, &file, function, Properties::new())
        .link(link::VERIFIES, &check, function, Properties::new())
        .link(
            link::SATISFIES,
            function,
            requirement,
            props! { "coverage" => coverage },
        )
}

/// The first named difference from reflow2, which reads a requirement delivered by a part of it.
#[test]
fn a_requirement_delivered_in_part_does_not_hold() {
    let design = Design::new().need("req:r", "accepted");
    let whole = built(design.clone(), "cap:a", "req:r", "full");
    assert_eq!(whole.truth("req:r"), Holds);
    assert_eq!(whole.why("req:r"), "delivered by the roll-up");
    let part = built(design.clone(), "cap:a", "req:r", "partial");
    assert_eq!(part.truth("req:r"), Unknown);
    let why = part.why("req:r");
    assert!(why.starts_with("delivered in part, by cap:a"), "{why}");
    let unsaid = built(design.clone(), "cap:a", "req:r", "");
    assert_eq!(unsaid.truth("req:r"), Unknown);
    assert!(unsaid.why("req:r").starts_with("not said to be delivered"));
    assert_eq!(
        design.why("req:r"),
        "not delivered, and its status (accepted) says neither met nor dropped"
    );
}

/// A step that holds outright delivers the requirement it concludes, one that holds under a hypothesis does not, and
/// the requirement's pieces are not asked.
#[test]
fn a_step_that_holds_outright_delivers() {
    let concluded = |premise: &str| {
        Design::new()
            .need("req:r", "accepted")
            .given("req:given", "axiom")
            .statement("req:h", "hypothesis")
            .step("inf:s", "all", &[premise], "req:r")
    };
    let design = concluded("req:given");
    let standing = |d: &Design| d.ask(|r| r.standing("req:r").unwrap());
    assert_eq!(
        standing(&design),
        Standing::Delivered(vec!["inf:s".to_string()])
    );
    assert_eq!(standing(&concluded("req:h")), Standing::Not);
    // It is the answer every report gives, and without the step there is none.
    let asked = Deliveries::of(&design.0, None);
    assert_eq!(
        asked.standing("req:r").unwrap(),
        Standing::Delivered(vec!["inf:s".to_string()])
    );
    let alone = Design::new().need("req:r", "accepted");
    let alone = Deliveries::of(&alone.0, None).standing("req:r");
    assert_eq!(alone.unwrap(), Standing::Not);
}

/// Requirements split into one another, one of them concluded by a step: the pieces are read with their steps, a
/// circle through both is cut, and the answer does not depend on which is asked first.
#[test]
fn delivery_and_reasoning_ask_each_other_and_come_to_an_end() {
    let design = Design::new()
        .need("req:whole", "accepted")
        .need("req:piece", "accepted")
        .given("req:given", "axiom")
        .link(
            link::DECOMPOSES,
            "req:piece",
            "req:whole",
            Properties::new(),
        );
    let done = design
        .clone()
        .step("inf:piece", "all", &["req:given"], "req:piece");
    let standing = |d: &Design, id: &str| d.ask(|r| r.standing(id).unwrap());
    let either_way = [standing(&done, "req:whole"), standing(&done, "req:piece")];
    assert!(
        either_way
            .iter()
            .all(|s| matches!(s, Standing::Delivered(_))),
        "{either_way:?}"
    );
    // The piece rests on the whole, which waits on the piece.
    let circle = design.step("inf:piece", "all", &["req:whole"], "req:piece");
    for order in [["req:whole", "req:piece"], ["req:piece", "req:whole"]] {
        circle.ask(|r| {
            for id in order {
                assert_eq!(r.standing(id).unwrap(), Standing::Not, "{id}");
                assert_eq!(r.truth(id).unwrap().truth, Unknown, "{id}");
            }
        });
    }
}

/// What is known outside the reasoning, as a table.
#[derive(Default)]
struct Table {
    withdrawn: BTreeSet<&'static str>,
    standing: BTreeMap<&'static str, Standing>,
    built: BTreeSet<&'static str>,
}

impl Outside for Table {
    fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.withdrawn.contains(id))
    }

    fn delivered_by_its_functions(&self, requirement: &str) -> Result<Vec<String>, ChecksError> {
        Ok(match self.standing.get(requirement) {
            Some(Standing::Delivered(by)) => by.clone(),
            _ => Vec::new(),
        })
    }

    fn standing(&self, requirement: &str, _: &mut dyn AsksSteps) -> Result<Standing, ChecksError> {
        let standing = self.standing.get(requirement).cloned();
        Ok(standing.unwrap_or(Standing::Not))
    }

    fn pieces(&self, _: &str) -> Result<Vec<String>, ChecksError> {
        Ok(Vec::new())
    }

    fn is_built_and_checked(&self, function: &str) -> Result<bool, ChecksError> {
        Ok(self.built.contains(function))
    }

    fn budget(&self, _: &Record) -> Result<Verdict, ChecksError> {
        Ok(Verdict::Incomplete)
    }

    fn is_acknowledged(&self, _: &str) -> Result<bool, ChecksError> {
        Ok(false)
    }
}

/// Everything known outside the reasoning is asked through the one trait.
#[test]
fn what_is_known_outside_comes_from_whoever_answers() {
    let design = Design::new()
        .need("req:r", "accepted")
        .with(record::CAPABILITY, "cap:c", Properties::new())
        .with(record::CAPABILITY, "cap:d", Properties::new())
        .with(record::CONSTRAINT, "con:c", props! { "limit" => 1.0 })
        .decision("dec:gone", "accepted");
    let table = Table {
        withdrawn: ["dec:gone"].into(),
        standing: [("req:r", Standing::Delivered(vec!["cap:c".into()]))].into(),
        built: ["cap:c"].into(),
    };
    let r = Reasoning::of(&design.0, None, &table).unwrap();
    let read = |id: &str| r.truth(id).unwrap();
    assert_eq!(read("req:r").why, "delivered by the roll-up");
    assert_eq!(read("cap:c").truth, Holds);
    assert_eq!(read("cap:d").truth, Unknown);
    assert_eq!(
        read("con:c").why,
        "its budget cannot be judged: a contribution is unstated"
    );
    assert_eq!(read("dec:gone").why, "discontinued by an accepted decision");
}

/// A stop signal ends a question, and a failed read is an error: neither is ever a value.
#[test]
fn a_stop_or_a_failed_read_is_an_error() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:c", "theorem")
        .step("inf:s", "all", &["req:a"], "req:c");
    let outside = TheDesign::of(&design.0, None);
    let r = Reasoning::of(&design.0, None, &outside).unwrap();
    design.0.stop();
    assert!(matches!(r.truth("req:c"), Err(ChecksError::Stopped)));
    let failing = Design::new().statement("req:c", "theorem").0.failing(
        graph::ReadKind::LinksIn,
        None,
        "the disk is gone",
    );
    let outside = TheDesign::of(&failing, None);
    let r = Reasoning::of(&failing, None, &outside).unwrap();
    assert!(r.truth("req:c").is_err());
}
