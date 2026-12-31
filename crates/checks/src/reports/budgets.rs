//! How each budget of the design stands, in numbers: what its parts add up to, how much of the limit is left, and each
//! part that says no number, says one nobody owns, or says it in another unit. A mass, a cost, a power draw, a floor area
//! or the hours of a journey: a budget is a quantity with a limit (a Constraint) that says of the records it binds what
//! each contributes.
//!
//! flo2-core's own; the arithmetic is [`crate::gaps::budget`]'s, which the checks and `closure_report` read too, so a
//! budget cannot read two ways. Read in two places: of the whole design, beside `closure_report`, which says which
//! budgets close and not by how much; and of the budgets one write moved ([`moved`]), so that whoever changes a weight
//! sees the total, the margin and what rests on them in the same reply.

use std::collections::BTreeSet;

use graph::{Change, Reader, Record, Value};
use schema::names::{link, record};
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::budget::{self, Verdict};
use crate::gaps::common::{into, name_of, out_of, text};
use crate::gaps::stands::Stands;
use crate::shared::live_records;

/// One budget as it stands.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BudgetStands {
    /// The quantity whose limit is shared out.
    pub budget: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// `maximum` or `minimum`.
    pub direction: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    /// What is held against the limit: the `sum`, the heaviest `path`, or the worst of `each`.
    pub judged_on: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<f64>,
    /// How much of the limit is left; below zero when it is crossed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<f64>,
    /// The margin the owner wants kept, and whether it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_is_kept: Option<bool>,
    /// `within`, `exceeded`, `incomplete` (a part says nothing that can be added), or `no_limit`.
    pub reads: &'static str,
    /// How many parts the budget binds.
    pub parts: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts_with_no_value: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts_with_no_source: Vec<String>,
    /// These are left out of the total.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts_in_another_unit: Vec<String>,
    /// Why there is no total, when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_total_because: Option<String>,
    /// The decisions that rest on it: those it is linked with, and those a kept calculation on it documents.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_it: Vec<String>,
}

/// A budget that a write moved: as it stands now, and what it said before.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BudgetMoved {
    #[serde(flatten)]
    pub now: BudgetStands,
    /// None for a budget that said nothing before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<Was>,
}

/// What a budget said before a write.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Was {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<f64>,
    pub reads: &'static str,
}

/// Every budget of the design, in order of id.
pub fn of_the_design(view: &dyn Reader, kept: &dyn Kept) -> Result<Vec<BudgetStands>, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut quantities = live_records(view, kept, record::CONSTRAINT)?;
    quantities.sort_by(|a, b| a.id.cmp(&b.id));
    let mut found = Vec::new();
    for quantity in &quantities {
        found.extend(read(stands, quantity)?);
    }
    Ok(found)
}

/// The budgets that read otherwise after a write than before it, in order of id. `before` is the view the write is made
/// over, `after` its batch, and `changes` what it changed. Nothing is read of a write that touches no budget but what
/// tells that.
pub fn moved(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<BudgetMoved>, ChecksError> {
    let mut found = Vec::new();
    for id in touched(before, after, changes)? {
        let of = |view: &dyn Reader| -> Result<Option<BudgetStands>, ChecksError> {
            match view.record(record::CONSTRAINT, &id)? {
                Some(quantity) => read(Stands::of(view, None), &quantity),
                None => Ok(None),
            }
        };
        let Some(now) = of(after)? else { continue };
        let was = of(before)?;
        if was.as_ref() != Some(&now) {
            found.push(BudgetMoved {
                now,
                was: was.map(|w| Was {
                    total: w.total,
                    left: w.left,
                    reads: w.reads,
                }),
            });
        }
    }
    Ok(found)
}

/// The quantities a write may have moved as budgets: one changed itself, one whose link to a part changed, and one that
/// binds a record whose standing or whose dependencies changed, since a withdrawn part adds nothing and a path is made of
/// what depends on what.
fn touched(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<BTreeSet<String>, ChecksError> {
    let mut budgets = BTreeSet::new();
    let mut parts: BTreeSet<&str> = BTreeSet::new();
    let mut deciding: BTreeSet<&str> = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } => {
                if record_type == record::CONSTRAINT {
                    budgets.insert(id.clone());
                }
                if properties.iter().any(|p| p == "status") {
                    parts.insert(id);
                    if record_type == record::DECISION {
                        deciding.insert(id);
                    }
                }
            }
            Change::RecordCreated { .. } | Change::RecordDeleted { .. } => {}
            Change::LinkCreated {
                link_type,
                from,
                to,
            }
            | Change::LinkChanged {
                link_type,
                from,
                to,
            }
            | Change::LinkDeleted {
                link_type,
                from,
                to,
            } => match link_type.as_str() {
                link::CONSTRAINS => {
                    budgets.insert(from.clone());
                }
                link::DEPENDS_ON | link::CONSUMES | link::PROVIDES => {
                    parts.extend([from.as_str(), to.as_str()]);
                }
                link::OBSOLETES => {
                    parts.insert(to);
                }
                _ => {}
            },
        }
    }
    let mut withdrawn = Vec::new();
    for id in deciding {
        withdrawn.extend(out_of(after, id, link::OBSOLETES)?);
    }
    parts.extend(withdrawn.iter().map(|l| l.to.as_str()));
    for part in parts {
        for view in [before, after] {
            budgets.extend(
                into(view, part, link::CONSTRAINS)?
                    .into_iter()
                    .map(|l| l.from),
            );
        }
    }
    Ok(budgets)
}

/// The quantity as a budget; none when it is not one: a value the thing is held at, or a limit that no part says anything
/// against and that is not called a budget.
fn read(stands: Stands<'_>, quantity: &Record) -> Result<Option<BudgetStands>, ChecksError> {
    if text(&quantity.properties, "direction") == Some("setpoint") {
        return Ok(None);
    }
    let r = budget::report(stands, quantity)?;
    let called_one = text(&quantity.properties, "category") == Some("budget");
    let shared_out = r.contributors.iter().any(|p| p.contribution.is_some());
    if r.contributors.is_empty() || !(shared_out || called_one) {
        return Ok(None);
    }
    let mut parts_with_no_source = Vec::new();
    for part in r.contributors.iter().filter(|p| p.contribution.is_some()) {
        let source = part.source.as_deref().map(str::trim).unwrap_or_default();
        if source.is_empty() || stands.is_withdrawn(source)? {
            parts_with_no_source.push(part.node_id.clone());
        }
    }
    let total = if shared_out { r.judged_total } else { None };
    let left = match (r.limit, total) {
        (Some(limit), Some(total)) if r.direction == "minimum" => Some(total - limit),
        (Some(limit), Some(total)) => Some(limit - total),
        _ => None,
    };
    let margin = quantity.properties.get("margin").and_then(Value::as_f64);
    Ok(Some(BudgetStands {
        budget: quantity.id.clone(),
        name: name_of(quantity),
        unit: text(&quantity.properties, "unit").map(str::to_string),
        limit: r.limit,
        judged_on: r.judged_on,
        total,
        left,
        margin,
        margin_is_kept: margin.zip(left).map(|(wanted, left)| left >= wanted),
        reads: match r.verdict {
            Verdict::Within => "within",
            Verdict::Exceeded => "exceeded",
            Verdict::Incomplete => "incomplete",
            Verdict::Ungated => "no_limit",
        },
        parts: r.contributors.len(),
        direction: r.direction,
        parts_with_no_value: r.unstated,
        parts_with_no_source,
        parts_in_another_unit: r.unit_mismatched,
        no_total_because: r.cannot_be_judged,
        rests_on_it: decisions_on(stands, &quantity.id)?,
    }))
}

/// The decisions that rest on a quantity, in order of id: one that a link joins with it, and one that a kept output which
/// used it documents. One that an accepted decision has withdrawn is left out.
fn decisions_on(stands: Stands<'_>, id: &str) -> Result<Vec<String>, ChecksError> {
    let view = stands.view();
    let mut near = BTreeSet::new();
    for l in view.links_out(id, None)? {
        let l = l?;
        if l.link_type != link::AUTHORED_BY {
            near.insert(l.to);
        }
    }
    for l in view.links_in(id, None)? {
        let l = l?;
        if l.link_type == link::DEPENDS_ON && l.properties.contains_key("used_basis") {
            near.extend(
                out_of(view, &l.from, link::DOCUMENTS)?
                    .into_iter()
                    .map(|d| d.to),
            );
        } else if l.link_type != link::OBSOLETES {
            near.insert(l.from);
        }
    }
    let mut decisions = Vec::new();
    for other in near {
        if view.record(record::DECISION, &other)?.is_some() && !stands.is_withdrawn(&other)? {
            decisions.push(other);
        }
    }
    Ok(decisions)
}
