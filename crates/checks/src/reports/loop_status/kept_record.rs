//! A check's kept record: the Artifact that holds what a computed check found, pinned by its checksum.
//!
//! A check names its records three ways: an Artifact that DOCUMENTS it, one it PRODUCES, or one its `location`
//! names, by id (`art:…`) or, with no id there, by the Artifact's own location. A record is kept when it carries a
//! checksum and no unresolved divergence of its checksum or of its being missing stands on it. A check is computed
//! when it says so (`computed: true`), or when its location or a record's ends in `.calc.json`. A computed check with
//! a kept record is a run that came back, and has a form that can be run again.
//!
//! Drawn from reflow2 0.105.0's `kept_record.rs` (`CALC_RECORD_SUFFIX`, `artifact_ids_in`, `location_path`,
//! `records_of_check`, `record_has_drifted`, `check_is_computed`, `computed_with_a_kept_record`). No file is opened:
//! only the records' properties are read. A withdrawn Artifact is no check's record (the
//! owner's word of 2026-12-23), where reflow2's scan reads it as one.

use schema::names;
use std::collections::{BTreeMap, HashMap};

use graph::{Properties, Reader, Value};
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, out_of};
use crate::gaps::stands::Stands;

/// The ending of a calculator's record.
pub(crate) const CALC_RECORD_SUFFIX: &str = ".calc.json";

/// The Artifacts by their location, read once for a call.
pub(crate) type ByLocation = HashMap<String, Vec<String>>;

struct CheckRecord {
    location: Option<String>,
    pinned: bool,
    drifted: bool,
}

fn str_prop<'a>(props: &'a Properties, key: &str) -> Option<&'a str> {
    props
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn artifact_ids_in(location: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = location;
    while let Some(at) = rest.find("art:") {
        let tail = &rest[at..];
        let end = tail
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | '(' | ',' | ';' | '"' | '\''))
            .unwrap_or(tail.len());
        let id = tail[..end].trim_end_matches(['.', ':']);
        if id.len() > "art:".len() {
            out.push(id.to_string());
        }
        rest = &tail[end.max(1)..];
    }
    out
}

fn location_path(location: &str) -> &str {
    location.split_whitespace().next().unwrap_or("")
}

/// Every Artifact by its location.
pub(crate) fn artifacts_by_location(view: &dyn Reader) -> Result<ByLocation, ChecksError> {
    let mut index: ByLocation = HashMap::new();
    for a in view.records_of_type(names::record::ARTIFACT)? {
        let a = a?;
        if let Some(theirs) = str_prop(&a.properties, "location") {
            index.entry(theirs.to_string()).or_default().push(a.id);
        }
    }
    Ok(index)
}

fn records_of_check(
    view: &dyn Reader,
    views: &dyn Kept,
    check_id: &str,
    check: &Properties,
    by_location: &mut Option<ByLocation>,
) -> Result<Vec<CheckRecord>, ChecksError> {
    let mut named: BTreeMap<String, ()> = BTreeMap::new();
    for l in into(view, check_id, names::link::DOCUMENTS)? {
        named.insert(l.from, ());
    }
    for l in out_of(view, check_id, names::link::PRODUCES)? {
        named.insert(l.to, ());
    }
    if let Some(loc) = str_prop(check, "location") {
        let mut found = false;
        for id in artifact_ids_in(loc) {
            if view.record(names::record::ARTIFACT, &id)?.is_some() {
                named.insert(id, ());
                found = true;
            }
        }
        if !found {
            if by_location.is_none() {
                *by_location = Some(artifacts_by_location(view)?);
            }
            let index = by_location.as_ref().expect("just read");
            let path = location_path(loc);
            let keys = [Some(loc), (path != loc).then_some(path)];
            for id in keys
                .into_iter()
                .flatten()
                .filter_map(|k| index.get(k))
                .flatten()
            {
                named.insert(id.clone(), ());
            }
        }
    }
    let mut out = Vec::with_capacity(named.len());
    for id in named.into_keys() {
        if views.is_withdrawn(&id)? {
            continue;
        }
        let Some(a) = view.record(names::record::ARTIFACT, &id)? else {
            continue;
        };
        out.push(CheckRecord {
            location: str_prop(&a.properties, "location").map(str::to_string),
            pinned: str_prop(&a.properties, "checksum").is_some(),
            drifted: record_has_drifted(Stands::of(view, Some(views)), &id)?,
        });
    }
    Ok(out)
}

fn record_has_drifted(stands: Stands<'_>, artifact_id: &str) -> Result<bool, ChecksError> {
    for from in stands.far_ends(artifact_id, names::link::DEPENDS_ON)?.stand {
        let Some(d) = stands.view().record(names::record::DRIFT_EVENT, &from)? else {
            continue;
        };
        let resolved = d
            .properties
            .get("resolved")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let kind = str_prop(&d.properties, "drift_type");
        if !resolved && matches!(kind, Some("checksum_change" | "missing_artifact")) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn check_is_computed(props: &Properties, records: &[CheckRecord]) -> bool {
    if props.get("computed").and_then(Value::as_bool) == Some(true) {
        return true;
    }
    let calc = |s: &str| location_path(s).ends_with(CALC_RECORD_SUFFIX);
    str_prop(props, "location").is_some_and(calc)
        || records
            .iter()
            .any(|r| r.location.as_deref().is_some_and(calc))
}

/// Whether a check is computed and has a kept record. `by_location` holds the Artifacts by their location once a
/// check with no Artifact id in its location has asked for them, so they are read once for a call.
pub(crate) fn computed_with_a_kept_record(
    view: &dyn Reader,
    views: &dyn Kept,
    check_id: &str,
    props: &Properties,
    by_location: &mut Option<ByLocation>,
) -> Result<bool, ChecksError> {
    let records = records_of_check(view, views, check_id, props, by_location)?;
    Ok(check_is_computed(props, &records) && records.iter().any(|r| r.pinned && !r.drifted))
}

#[cfg(test)]
mod tests {
    use super::artifact_ids_in;

    #[test]
    fn the_artifact_ids_a_location_names_are_read_out_of_it() {
        assert_eq!(
            artifact_ids_in("see art:a.calc, then (art:b)."),
            vec!["art:a.calc", "art:b"]
        );
        assert!(artifact_ids_in("tests/x.rs").is_empty());
        assert!(artifact_ids_in("art:").is_empty());
    }
}
