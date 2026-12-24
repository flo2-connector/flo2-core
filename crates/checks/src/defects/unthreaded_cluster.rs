//! An island: two records or more that the design network's links join to each other and not to its main body, the
//! largest group. Only once the design has a part (a Component): before that, nothing can thread, and the islands
//! are the plan. An island a containment link joins to the main body is a grouping of parts, not an island; one made
//! of parked ideas only is a brainstorm. No mechanical repair: whether a separation is an accident is a judgement.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`detect_structural_defects`, its unthreaded-cluster rule,
//! `structure_declared`, `island_attached_by_containment`) and `nodes.rs` (`traceability_edge_types`), with its
//! words.

use schema::names;
use std::collections::BTreeSet;

use graph::Reader;

use super::common::is_parked_idea;
use super::structure::groups;
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::{into, out_of};
use crate::gaps::stands::Stands;
use crate::shared::live_records;

/// The island check.
#[derive(Debug)]
pub(crate) struct UnthreadedCluster;

const REPAIR: &str = "No mechanical repair. Connecting this cluster would assert \
                      relationships nobody stated, which is worse than the finding: \
                      whether the separation is an accident or deliberate is a \
                      judgement, and only a person holds it.";

impl DefectCheck for UnthreadedCluster {
    fn name(&self) -> &'static str {
        "unthreaded_cluster"
    }

    fn category(&self) -> Category {
        Category::UnthreadedCluster
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let net = reading.views.network()?;
        let stands = Stands::of(view, Some(reading.views));
        let total_nodes = index.len();
        let swept = net.len();
        let structure_declared =
            !live_records(view, reading.views, names::record::COMPONENT)?.is_empty();
        let mut clusters: Vec<Vec<usize>> =
            groups(&net).into_iter().filter(|g| g.len() >= 2).collect();
        let mut found = Vec::new();
        if clusters.len() <= 1 || !structure_declared {
            return Ok(found);
        }
        clusters.sort_by(|a, b| b.len().cmp(&a.len()).then(net.id(a[0]).cmp(net.id(b[0]))));
        let body: BTreeSet<&str> = clusters[0].iter().map(|&i| net.id(i)).collect();
        let threading = threading_link_types().join(", ");
        for island in &clusters[1..] {
            let members: BTreeSet<&str> = island.iter().map(|&i| net.id(i)).collect();
            if attached_by_containment(view, &members, &body)? {
                continue;
            }
            // Nothing is left to thread where each is an idea not yet settled, or is wanted by nobody any more.
            let mut nothing_to_thread = true;
            for id in &members {
                if !is_parked_idea(view, index, id)? && stands.not_wanted(id)?.is_none() {
                    nothing_to_thread = false;
                    break;
                }
            }
            if nothing_to_thread {
                continue;
            }
            let affected: Vec<String> = members.iter().map(|s| s.to_string()).collect();
            found.push(Defect::new(
                Category::UnthreadedCluster,
                Severity::Warning,
                format!(
                    "{} nodes form a cluster with no traceability edge to the main body. \
                     SCOPE OF THIS CHECK: it walked {swept} of {total_nodes} nodes — \
                     Project, epochs, snapshots, change events, facts, fragments, drift \
                     events, dimension records and review records are not in the walk, and \
                     CONTAINS is not a traceability edge — so these nodes may still be \
                     reachable through links it does not follow, and \"cut off here\" is not \
                     \"unreachable in the graph\". THE EDGES THAT THREAD, and the only ones: \
                     {}. A relation drawn with any other edge — CAUSES, CONTRADICTS, \
                     EVOLVES_INTO, AUTHORED_BY, DOCUMENTS — joins these records without \
                     threading them; a Decision that shapes why one of them exists threads it \
                     through GOVERNED_BY",
                    affected.len(),
                    threading
                ),
                None,
                Some(REPAIR.to_string()),
                affected,
            ));
        }
        Ok(found)
    }
}

/// The link types that join records in the design network, sorted, as the schema declares them.
fn threading_link_types() -> Vec<&'static str> {
    let schema = schema::the_schema();
    let mut out: Vec<&'static str> = kinds::common::definitions::COUPLING_LINKS
        .into_iter()
        .filter(|t| schema.link_type(t).is_some())
        .collect();
    out.sort_unstable();
    out
}

/// Whether a containment link crosses from the island to the main body, either way.
fn attached_by_containment(
    view: &dyn Reader,
    island: &BTreeSet<&str>,
    body: &BTreeSet<&str>,
) -> Result<bool, ChecksError> {
    for &id in island {
        if out_of(view, id, names::link::CONTAINS)?
            .iter()
            .any(|l| body.contains(l.to.as_str()))
        {
            return Ok(true);
        }
        if into(view, id, names::link::CONTAINS)?
            .iter()
            .any(|l| body.contains(l.from.as_str()))
        {
            return Ok(true);
        }
    }
    Ok(false)
}
