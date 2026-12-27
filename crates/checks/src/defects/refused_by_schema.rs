//! A stored record or link the schema refuses as it stands: what an import of this design's export would refuse,
//! found before an import is tried (decided 2026-12-13: carried now, the safety net for the day the schema narrows).
//! Every rule that refuses an item is named, not only the first, so one repair covers it.
//!
//! Drawn from reflow2 0.105.0's `narrowing.rs` (`recheck_stored_items`, `rechecked_edges`, `RefusedBy::from_error`)
//! and `heal.rs` (`refused_by_schema_issue`, `REFUSED_BY_SCHEMA_REPAIR`), with their words. Each item is judged by
//! the schema's own checks, the ones every write passes, after the preparation an import gives it. Of that
//! preparation only the widening of a whole number can change a stored item here: the import stores the older author
//! link in its newer shape and an older link under the type it became, so neither is found in a store again. A link
//! from a record to itself is not judged, as reflow2's recheck does not judge it (the import keeps one, and the
//! contradiction check names the one that matters).

use std::collections::BTreeSet;

use graph::fnv1a;
use schema::hints::{named_replacement, widen_whole_numbers};
use schema::{End, Refusal, RefusalKind, TypeKind};

use super::{Category, Defect, DefectCheck, RefusedBy, RefusedItem, Severity, StoredRefusal};
use crate::check::{ChecksError, Reading};

/// The refused-by-schema check.
#[derive(Debug)]
pub struct RefusedBySchema;

const REPAIR: &str = "No repair is applied, and the replacement \
     is a proposal: the edge the import names and the edge the owner meant can \
     differ — a file and a Decision were repaired to GOVERNED_BY in the field \
     while the import named DOCUMENTS. Read the two nodes, draw the edge that \
     says what was meant (or set a value the schema accepts), then delete the \
     refused item. Until then the store works, and its export cannot be \
     imported: the import refuses the whole document.";

impl DefectCheck for RefusedBySchema {
    fn name(&self) -> &'static str {
        "refused_by_schema"
    }

    fn category(&self) -> Category {
        Category::RefusedBySchema
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let schema = schema::the_schema();
        let mut found = Vec::new();
        for node_type in schema.record_types() {
            let def = schema.record_type(node_type);
            for record in view.records_of_type(node_type)? {
                let record = record?;
                if index.get(&record.id).map(String::as_str) != Some(node_type) {
                    continue;
                }
                let mut props = record.properties;
                if let Some(def) = def {
                    widen_whole_numbers(&def.properties, &mut props);
                }
                let refusals = schema.check_record(node_type, props).refusals;
                if refusals.is_empty() {
                    continue;
                }
                found.push(defect(StoredRefusal {
                    item: RefusedItem::Node {
                        node_type: node_type.to_string(),
                        node_id: record.id,
                    },
                    refused_by: refusals.iter().map(refused_by).collect(),
                    replacement: None,
                    modelled_fits: Vec::new(),
                }));
            }
        }
        for edge_type in schema.link_types() {
            let def = schema.link_type(edge_type);
            // The types at the ends of a link that says nothing of itself and was accepted. Such a link is judged by
            // its type and these alone, and most links of a large design are such links: the next one of the same
            // needs no judging.
            let mut accepted: BTreeSet<(&str, &str)> = BTreeSet::new();
            for link in view.links_of_type(edge_type)? {
                let link = link?;
                let (Some(ft), Some(tt)) = (index.get(&link.from), index.get(&link.to)) else {
                    continue;
                };
                let says_nothing = link.properties.is_empty();
                if says_nothing && accepted.contains(&(ft.as_str(), tt.as_str())) {
                    continue;
                }
                let mut props = link.properties;
                if let Some(def) = def {
                    widen_whole_numbers(&def.properties, &mut props);
                }
                let refusals: Vec<Refusal> = schema
                    .check_link(
                        edge_type,
                        End {
                            record_type: ft,
                            id: &link.from,
                        },
                        End {
                            record_type: tt,
                            id: &link.to,
                        },
                        props,
                    )
                    .refusals
                    .into_iter()
                    .filter(|r| !matches!(*r.kind, RefusalKind::LinksToItself { .. }))
                    .collect();
                if refusals.is_empty() {
                    if says_nothing {
                        accepted.insert((ft, tt));
                    }
                    continue;
                }
                let pair_refused = refusals
                    .iter()
                    .any(|r| matches!(*r.kind, RefusalKind::EndNotAllowed { .. }));
                found.push(defect(StoredRefusal {
                    refused_by: refusals.iter().map(refused_by).collect(),
                    replacement: named_replacement(schema, edge_type, ft, tt),
                    modelled_fits: if pair_refused {
                        schema.modelled_fits(edge_type, ft, tt)
                    } else {
                        Vec::new()
                    },
                    item: RefusedItem::Edge {
                        edge_type: edge_type.to_string(),
                        from_type: ft.clone(),
                        from_id: link.from,
                        to_type: tt.clone(),
                        to_id: link.to,
                    },
                }));
            }
        }
        Ok(found)
    }
}

/// The rule a refusal is, in reflow2's words for it (`RefusedBy::from_error`).
fn refused_by(r: &Refusal) -> RefusedBy {
    let (rule, property) = match (&*r.kind, r.on) {
        (RefusalKind::EndNotAllowed { .. }, _) => ("endpoint_pair", None),
        (RefusalKind::UnknownType, TypeKind::Link) => ("edge_type", None),
        (RefusalKind::UnknownType, TypeKind::Record) => ("node_type", None),
        _ => ("property", r.property.clone()),
    };
    RefusedBy {
        rule,
        property,
        refusal: r.to_string(),
    }
}

/// The defect for one refused item (reflow2's `refused_by_schema_issue`): its id from the item alone, so a second
/// rule refusing the same item does not make it a second defect.
fn defect(refusal: StoredRefusal) -> Defect {
    let rules = refusal
        .refused_by
        .iter()
        .map(|r| r.refusal.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    let (key, affected, what) = match &refusal.item {
        RefusedItem::Node { node_type, node_id } => (
            format!("node|{node_id}"),
            vec![node_id.clone()],
            format!("{node_type} '{node_id}'"),
        ),
        RefusedItem::Edge {
            edge_type,
            from_type,
            from_id,
            to_type,
            to_id,
        } => (
            format!("edge|{edge_type}|{from_id}|{to_id}"),
            vec![from_id.clone(), to_id.clone()],
            format!("Edge {edge_type} {from_id} -> {to_id} ({from_type} -> {to_type})"),
        ),
    };
    let replacement = match (&refusal.replacement, refusal.modelled_fits.as_slice()) {
        (Some(r), _) => format!(" The import names the replacement: {r}."),
        (None, []) => String::new(),
        (None, fits) => format!(
            " Nothing names a replacement; the edge types the schema models for this pair are: {}.",
            fits.join(", ")
        ),
    };
    let mut d = Defect::new(
        Category::RefusedBySchema,
        Severity::Critical,
        format!(
            "{what} is stored, and the current schema refuses it: {rules}. It was written under \
             an older flo2-core or reflow2. Nothing reads it as broken today, but an export carrying it \
             cannot be imported — the import refuses the whole document — so this design \
             cannot be moved, restored or forked until it is repaired.{replacement}"
        ),
        None,
        Some(REPAIR.to_string()),
        affected,
    );
    d.id = format!(
        "heal:{:016x}",
        fnv1a(&format!("{}|{key}", Category::RefusedBySchema.as_str()))
    );
    d.refusal = Some(refusal);
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use schema::Properties;

    #[test]
    fn a_refusal_names_its_rule_as_reflow2_does() {
        let schema = schema::the_schema();
        let r = schema
            .check_record("NoSuchType", Properties::new())
            .refusals;
        assert_eq!(refused_by(&r[0]).rule, "node_type");
        let mut p = Properties::new();
        p.insert("name".into(), graph::Value::String("n".into()));
        p.insert(
            "status".into(),
            graph::Value::String("no-such-status".into()),
        );
        let r = schema.check_record("Decision", p).refusals;
        let by: Vec<RefusedBy> = r.iter().map(refused_by).collect();
        assert!(
            by.iter()
                .any(|b| b.rule == "property" && b.property.as_deref() == Some("status"))
        );
    }

    #[test]
    fn a_refused_item_is_one_defect_whatever_rules_refuse_it() {
        let item = |rules: usize| StoredRefusal {
            item: RefusedItem::Node {
                node_type: "Decision".into(),
                node_id: "dec:x".into(),
            },
            refused_by: (0..rules)
                .map(|i| RefusedBy {
                    rule: "property",
                    property: Some(format!("p{i}")),
                    refusal: format!("r{i}"),
                })
                .collect(),
            replacement: None,
            modelled_fits: Vec::new(),
        };
        let one = defect(item(1));
        let two = defect(item(2));
        assert_eq!(one.id, two.id);
        assert_eq!(
            one.id,
            format!("heal:{:016x}", fnv1a("refused_by_schema|node|dec:x"))
        );
        assert!(two.message.contains("r0; r1"));
        assert_eq!(two.severity, Severity::Critical);
    }

    #[test]
    fn a_refused_link_names_the_replacement_or_the_fits() {
        let with = |replacement: Option<&str>, fits: &[&str]| {
            defect(StoredRefusal {
                item: RefusedItem::Edge {
                    edge_type: "REALIZES".into(),
                    from_type: "Artifact".into(),
                    from_id: "art:a".into(),
                    to_type: "Requirement".into(),
                    to_id: "req:a".into(),
                },
                refused_by: vec![],
                replacement: replacement.map(str::to_string),
                modelled_fits: fits.iter().map(|s| s.to_string()).collect(),
            })
            .message
        };
        assert!(with(Some("x"), &["A"]).contains("The import names the replacement: x."));
        assert!(with(None, &["A", "B"]).contains("models for this pair are: A, B."));
        assert!(with(None, &[]).ends_with("repaired."));
    }
}
