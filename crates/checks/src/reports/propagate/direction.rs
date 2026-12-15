//! Which way a change travels along each link type: reflow2 0.105.0's `structural_rule` table
//! (`crates/reflow2-core/src/nodes.rs`), and its risk links (`propagate.rs`, `RISK_EDGES`).
//!
//! A link of a type the table names carries a change one way when walked forward (out of the record) and one way,
//! or none, when walked backward (into it). A link type the schema marks as inference is walked both ways as
//! causal. Every other link type is not walked: CONTAINS among them, which would make the project a hub that joins
//! every record to every other in two steps. The table's link types are `kinds`' list of the links that couple
//! records in the design network, in the same order, which a test holds.

use schema::names;
use serde::Serialize;

/// Which way a change travels across one link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImpactDirection {
    /// To what the record's existence justified or shaped.
    Downstream,
    /// To the intent the record serves, which may now be unmet.
    Upstream,
    /// To what shares a contract with it or depends on it sideways.
    Lateral,
    /// Along an inference link: to what it caused, enabled or risked.
    Causal,
}

/// The links whose crossing ranks a row first among those as near (reflow2's `RISK_EDGES`).
pub(crate) const RISK_LINKS: [&str; 5] = [
    names::link::RISKS,
    names::link::BLOCKS,
    names::link::CONTRADICTS,
    names::link::VIOLATES,
    names::link::MASKS,
];

/// How a link type carries a change: walked forward (along a link out of the record), then backward (along a link
/// into it). `None` on a side: not walked that way.
pub type Rule = (Option<ImpactDirection>, Option<ImpactDirection>);

/// reflow2's table, in its order.
pub(crate) const TABLE: [(&str, Rule); 21] = {
    use ImpactDirection::{Downstream, Lateral, Upstream};
    [
        (names::link::SATISFIES, (Some(Upstream), Some(Downstream))),
        (names::link::DECOMPOSES, (Some(Upstream), Some(Downstream))),
        (names::link::CONSTRAINS, (Some(Downstream), Some(Upstream))),
        (
            names::link::ALLOCATED_TO,
            (Some(Downstream), Some(Upstream)),
        ),
        (names::link::REALIZES, (Some(Upstream), Some(Downstream))),
        (names::link::VERIFIES, (Some(Upstream), Some(Downstream))),
        (names::link::GOVERNED_BY, (Some(Upstream), Some(Downstream))),
        (names::link::PROVIDES, (Some(Lateral), Some(Lateral))),
        (names::link::CONSUMES, (Some(Lateral), Some(Lateral))),
        (names::link::DEPENDS_ON, (Some(Lateral), Some(Lateral))),
        (names::link::PART_OF_FLOW, (Some(Lateral), Some(Lateral))),
        (names::link::DEPLOYED_TO, (Some(Downstream), Some(Upstream))),
        (
            names::link::REQUIRES_RESOURCE,
            (Some(Downstream), Some(Upstream)),
        ),
        (names::link::INCLUDES, (Some(Upstream), Some(Downstream))),
        (
            names::link::SCHEDULED_FOR,
            (Some(Downstream), Some(Upstream)),
        ),
        (
            names::link::CALIBRATED_AGAINST,
            (Some(Upstream), Some(Downstream)),
        ),
        (names::link::GATED_ON, (Some(Upstream), Some(Downstream))),
        (names::link::PREMISE_OF, (Some(Downstream), Some(Upstream))),
        (names::link::CONCLUDES, (Some(Downstream), Some(Upstream))),
        (
            names::link::PUTS_TOGETHER,
            (Some(Upstream), Some(Downstream)),
        ),
        (names::link::CLOSES, (Some(Upstream), Some(Downstream))),
    ]
};

/// The link types the schema marks as inference (reflow2's `inference_edge_types`): each walked both ways as
/// causal, ahead of the table.
pub(crate) fn inference_links() -> Vec<String> {
    let schema = schema::the_schema();
    let mut out: Vec<String> = schema
        .link_types()
        .filter(|t| {
            schema
                .link_type(t)
                .is_some_and(|l| l.inference_category.is_some())
        })
        .map(str::to_string)
        .collect();
    out.sort();
    out
}

/// Which way a change crosses a link of `link_type` walked forward (`true`) or backward, or `None` when it does
/// not (reflow2's `direction_for`).
pub(crate) fn direction_for(
    link_type: &str,
    forward: bool,
    inference: &[String],
) -> Option<ImpactDirection> {
    if inference.iter().any(|t| t == link_type) {
        return Some(ImpactDirection::Causal);
    }
    let (_, (fwd, bwd)) = TABLE.iter().find(|(t, _)| *t == link_type)?;
    if forward { *fwd } else { *bwd }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_walks_the_links_that_couple_records_in_the_design_network_in_their_order() {
        let ours: Vec<&str> = TABLE.iter().map(|(t, _)| *t).collect();
        assert_eq!(ours, kinds::common::definitions::COUPLING_LINKS);
    }

    #[test]
    fn contains_is_not_walked_and_an_unknown_type_is_not_walked() {
        assert_eq!(direction_for("CONTAINS", true, &[]), None);
        assert_eq!(direction_for("CONTAINS", false, &[]), None);
        assert_eq!(direction_for("NO_SUCH_LINK", true, &[]), None);
    }

    #[test]
    fn a_link_is_read_each_way_as_reflow2_reads_it() {
        use ImpactDirection::*;
        assert_eq!(direction_for("SATISFIES", true, &[]), Some(Upstream));
        assert_eq!(direction_for("SATISFIES", false, &[]), Some(Downstream));
        assert_eq!(direction_for("CONSTRAINS", true, &[]), Some(Downstream));
        assert_eq!(direction_for("DEPENDS_ON", false, &[]), Some(Lateral));
        assert_eq!(
            direction_for("SATISFIES", true, &["SATISFIES".into()]),
            Some(Causal)
        );
    }

    #[test]
    fn every_inference_link_type_is_one_the_schema_declares() {
        let schema = schema::the_schema();
        for t in inference_links() {
            assert!(schema.link_type(&t).is_some(), "{t}");
        }
    }
}
