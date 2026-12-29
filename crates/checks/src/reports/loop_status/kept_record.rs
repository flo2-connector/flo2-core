//! A check's kept record: the Artifact that holds what a computed check found, pinned by its checksum.
//!
//! A check names its records three ways: an Artifact that DOCUMENTS it, one it PRODUCES, or one its `location`
//! names, by id (`art:…`) or, with no id there, by the Artifact's own location. A record is kept when it carries a
//! checksum and no unresolved divergence of its checksum or of its being missing stands on it. A check is computed
//! when it says so (`computed: true`), or when its location or a record's ends in `.calc.json`. A computed check with
//! a kept record is a run that came back, and has a form that can be run again.
//!
//! Drawn from reflow2 0.105.0's `kept_record.rs` (`CALC_RECORD_SUFFIX`, `artifact_ids_in`, `location_path`,
//! `records_of_check`, `record_has_drifted`, `check_is_computed`, `computed_with_a_kept_record`, here [`kept_run`]). No file is opened:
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

/// One Artifact a check names as its record, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckRecord {
    pub id: String,
    /// Where to open it, as the record says.
    pub location: Option<String>,
    /// Whether a checksum pins the version that was kept.
    pub pinned: bool,
    drifted: bool,
    /// What the check's own link to it says its result was (`pass`, `fail`, `partial`, `error`).
    pub outcome: Option<String>,
}

impl CheckRecord {
    /// Whether it is pinned, and nothing says the file moved since.
    pub(crate) fn is_kept(&self) -> bool {
        self.pinned && !self.drifted
    }
}

/// A text property that is not blank, as it is written.
pub(crate) fn str_prop<'a>(props: &'a Properties, key: &str) -> Option<&'a str> {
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

/// The Artifacts a check's `location` names by id, and the places it may name one at.
pub(crate) fn places_named(location: &str) -> (Vec<String>, Vec<String>) {
    let mut places = vec![location.to_string()];
    let path = location_path(location);
    if path != location {
        places.push(path.to_string());
    }
    (artifact_ids_in(location), places)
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

/// Every Artifact a check names as its record, in order of id. `at` answers the Artifacts that are at a location; it is
/// asked only when the check's own names none by id.
pub(crate) fn records_of_check(
    stands: Stands<'_>,
    check_id: &str,
    check: &Properties,
    mut at: impl FnMut(&str) -> Result<Vec<String>, ChecksError>,
) -> Result<Vec<CheckRecord>, ChecksError> {
    let view = stands.view();
    let mut named: BTreeMap<String, Option<String>> = BTreeMap::new();
    for l in into(view, check_id, names::link::DOCUMENTS)? {
        named.entry(l.from).or_default();
    }
    for l in out_of(view, check_id, names::link::PRODUCES)? {
        let outcome = l.properties.get("outcome").and_then(Value::as_str);
        let outcome = outcome.map(str::to_string);
        let said = named.entry(l.to).or_default();
        if outcome.is_some() {
            *said = outcome;
        }
    }
    if let Some(loc) = str_prop(check, "location") {
        let mut found = false;
        let (ids, places) = places_named(loc);
        for id in ids {
            if view.record(names::record::ARTIFACT, &id)?.is_some() {
                named.entry(id).or_default();
                found = true;
            }
        }
        if !found {
            for place in places {
                for id in at(&place)? {
                    named.entry(id).or_default();
                }
            }
        }
    }
    let mut out = Vec::with_capacity(named.len());
    for (id, outcome) in named {
        if stands.is_withdrawn(&id)? {
            continue;
        }
        let Some(a) = view.record(names::record::ARTIFACT, &id)? else {
            continue;
        };
        out.push(CheckRecord {
            location: str_prop(&a.properties, "location").map(str::to_string),
            pinned: str_prop(&a.properties, "checksum").is_some(),
            drifted: record_has_drifted(stands, &id)?,
            outcome,
            id,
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

/// Whether a check says it was made by computation, or names a calculator's record.
pub(crate) fn check_is_computed(props: &Properties, records: &[CheckRecord]) -> bool {
    if props.get("computed").and_then(Value::as_bool) == Some(true) {
        return true;
    }
    let calc = |s: &str| location_path(s).ends_with(CALC_RECORD_SUFFIX);
    str_prop(props, "location").is_some_and(calc)
        || records
            .iter()
            .any(|r| r.location.as_deref().is_some_and(calc))
}

/// The outcome a check's PRODUCES link gives its record when the run it is the record of failed.
const FAILED: &str = "fail";

/// What a computed check's kept record says of the run it is the record of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeptRun {
    /// The check is not computed, or has no kept record: no run is on record this way.
    None,
    /// A run is on record, and none of its records says it failed.
    Kept,
    /// A run is on record, and a kept record of it says it failed.
    Failed,
}

/// Whether a check is computed and has a kept record, and whether that record says its run failed. `by_location` holds
/// the Artifacts by their location once a check with no Artifact id in its location has asked for them, so they are
/// read once for a call.
pub(crate) fn kept_run(
    view: &dyn Reader,
    views: &dyn Kept,
    check_id: &str,
    props: &Properties,
    by_location: &mut Option<ByLocation>,
) -> Result<KeptRun, ChecksError> {
    let at = |location: &str| {
        if by_location.is_none() {
            *by_location = Some(artifacts_by_location(view)?);
        }
        let index = by_location.as_ref().expect("just read");
        Ok(index.get(location).cloned().unwrap_or_default())
    };
    let records = records_of_check(Stands::of(view, Some(views)), check_id, props, at)?;
    if !check_is_computed(props, &records) || !records.iter().any(CheckRecord::is_kept) {
        return Ok(KeptRun::None);
    }
    let failed = records
        .iter()
        .any(|r| r.is_kept() && r.outcome.as_deref() == Some(FAILED));
    Ok(if failed {
        KeptRun::Failed
    } else {
        KeptRun::Kept
    })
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
