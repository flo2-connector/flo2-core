//! The owner's ruling on a result.

use graph::{Properties, props};
use schema::names::{link, record};

use super::super::rules::Truth::{Fails, Holds, Unknown};
use super::Design;

/// A prediction derived under a hypothesis and a model held on purpose, a result against it, and a decision that
/// concedes the result.
pub(super) fn missed(status: &str, signed: bool) -> Design {
    let design = Design::new()
        .statement("req:h", "hypothesis")
        .given("con:model", "proposition")
        .statement("req:prediction", "proposition")
        .step("inf:predict", "all", &[], "req:prediction")
        .assumes("inf:predict", "req:h")
        .link(
            link::PREMISE_OF,
            "con:model",
            "inf:predict",
            props! { "role" => "assumed", "held_as" => "model" },
        )
        .statement("req:result", "evidence")
        .documented("req:result", "art:report")
        .objects("req:result", "req:prediction")
        .decision("dec:ruling", status)
        .concedes("dec:ruling", "req:result", None)
        .with(record::CONTRIBUTOR, "who:owner", Properties::new());
    if signed {
        design.link(
            link::AUTHORED_BY,
            "dec:ruling",
            "who:owner",
            props! { "role" => "approver" },
        )
    } else {
        design
    }
}

#[test]
fn a_signed_ruling_refutes_what_its_result_goes_against_and_the_hypothesis_beneath_it() {
    let design = missed("accepted", true);
    assert_eq!(design.truth("req:prediction"), Fails);
    let why = design.why("req:prediction");
    assert!(why.starts_with("refuted by the owner's ruling dec:ruling (signed by who:owner)"));
    assert!(why.contains("con:model"), "{why}");
    let read = design.against("req:prediction").remove(0);
    assert_eq!(read.standing, "conceded");
    let ruling = read.ruling.unwrap();
    assert_eq!(ruling.hypotheses, ["req:h"]);
    assert_eq!(ruling.given, ["con:model"]);
    assert_eq!(design.truth("req:h"), Fails);
    assert!(design.why("req:h").contains("through the prediction"));
}

#[test]
fn a_ruling_that_is_not_signed_or_not_accepted_leaves_the_result_contesting() {
    for (status, signed, says) in [
        ("accepted", false, "no approver signed"),
        ("proposed", true, "is proposed, not accepted"),
        ("rejected", true, "is rejected, not accepted"),
    ] {
        let design = missed(status, signed);
        assert_eq!(design.truth("req:prediction"), Unknown, "{says}");
        let read = design.against("req:prediction").remove(0);
        assert_eq!(read.standing, "stands", "{says}");
        assert!(read.why.contains(says), "{}", read.why);
        assert_eq!(design.truth("req:h"), Holds, "{says}");
    }
}

#[test]
fn a_ruling_loses_its_force_with_the_model_it_holds_under() {
    let design = missed("accepted", true);
    let lost = ["con:model".to_string()].into();
    design.ask(|r| {
        let read = r.truth_losing("req:prediction", &lost).unwrap();
        assert_ne!(read.truth, Fails, "{}", read.why);
        assert_eq!(r.truth("req:prediction").unwrap().truth, Fails);
    });
}
