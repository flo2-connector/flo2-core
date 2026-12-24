//! What a comparison of the registered files records (detailed design 6, the artifact and checksums unit;
//! interface 13, section 2: "record a drift event", "mark a file confirmed"): a drift event written once with the
//! link to the file it depends on, and the time a file was last seen to match its recorded checksum. A drift event
//! of a test run is written here too, with its link to the check (reflow2 0.105.0 `verify.rs`, the write inside
//! `reconcile_verification`).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/drift.rs` (`write_drift_event`, `stamp_confirmed`). The
//! comparison itself is `reconcile`'s, which writes nothing and returns what is to be recorded; the handler of
//! `reconcile_artifacts` has these two functions write each item through the batch (interface 17, rule 2). One
//! difference, decided (interface 17, section 9): reflow2 marks a file by writing its whole record again with its
//! other properties copied; here the one property is changed, and the record ends the same.

use graph::{Expect, Properties, Value, Writer};
use schema::names;

use crate::Refused;

/// What a drift event depends on: the record its divergence is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependsOn<'a> {
    /// A registered file, by its id.
    File(&'a str),
    /// A check, by its id.
    Check(&'a str),
}

/// A drift event to write once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriftEvent<'a> {
    /// Its id, fixed by what it is about.
    pub id: &'a str,
    /// Its name.
    pub name: &'a str,
    /// Its summary.
    pub summary: &'a str,
    /// Its drift type, one of the schema's.
    pub drift_type: &'a str,
    /// Its severity.
    pub severity: &'a str,
    /// The caller's time, when one was given.
    pub detected_at: Option<&'a str>,
    /// The registered file or the check it depends on, when there is one.
    pub depends_on: Option<DependsOn<'a>>,
}

/// Write a drift event once, and draw its `DEPENDS_ON` link to the file or the check it is about, where that
/// record is there (reflow2's `write_drift_event`). An event already there under the id is left as it is, resolved or not, and nothing is
/// written: the same divergence seen twice is one record (interface 17, rule 7). Answers whether it was written.
pub fn record_drift_event(batch: &mut dyn Writer, event: &DriftEvent<'_>) -> Result<bool, Refused> {
    if batch
        .record(names::record::DRIFT_EVENT, event.id)?
        .is_some()
    {
        return Ok(false);
    }
    let mut properties = Properties::new();
    properties.insert("name".into(), Value::String(event.name.into()));
    properties.insert("summary".into(), Value::String(event.summary.into()));
    properties.insert("drift_type".into(), Value::String(event.drift_type.into()));
    properties.insert("severity".into(), Value::String(event.severity.into()));
    if let Some(at) = event.detected_at {
        properties.insert("detected_at".into(), Value::String(at.into()));
    }
    batch.put_record(
        names::record::DRIFT_EVENT,
        event.id,
        properties,
        Expect::New,
    )?;
    let about = event.depends_on.map(|about| match about {
        DependsOn::File(id) => (names::record::ARTIFACT, id),
        DependsOn::Check(id) => (names::record::VERIFICATION, id),
    });
    if let Some((record_type, id)) = about
        && batch.record(record_type, id)?.is_some()
    {
        batch.put_link(
            names::link::DEPENDS_ON,
            names::record::DRIFT_EVENT,
            event.id,
            record_type,
            id,
            Properties::new(),
        )?;
    }
    Ok(true)
}

/// Mark a registered file as last seen to match its recorded checksum at `at`, the caller's time (reflow2's
/// `stamp_confirmed`). The file's `last_confirmed_at` is the one property changed; a file already marked with that
/// time is not written again. Answers whether the file is there to mark: a file that is not is left alone, as in
/// reflow2.
pub fn mark_confirmed(
    batch: &mut dyn Writer,
    artifact_id: &str,
    at: &str,
) -> Result<bool, Refused> {
    let Some(artifact) = batch.record(names::record::ARTIFACT, artifact_id)? else {
        return Ok(false);
    };
    let already = artifact
        .properties
        .get("last_confirmed_at")
        .and_then(Value::as_str)
        == Some(at);
    if !already {
        let mut set = Properties::new();
        set.insert("last_confirmed_at".into(), Value::String(at.into()));
        batch.change_record(names::record::ARTIFACT, artifact_id, set, &[])?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put};
    use graph::Reader as _;
    use graph::stand_in::StandInBatch;

    fn event<'a>(id: &'a str, depends_on: Option<&'a str>) -> DriftEvent<'a> {
        DriftEvent {
            id,
            name: "art:a drift",
            summary: "'art:a' has changed since it was registered against the design",
            drift_type: "checksum_change",
            severity: "medium",
            detected_at: Some("2026-12-15T09:00:00Z"),
            depends_on: depends_on.map(DependsOn::File),
        }
    }

    fn links_into(b: &StandInBatch, id: &str) -> Vec<String> {
        b.links_in(id, Some(names::link::DEPENDS_ON))
            .unwrap()
            .map(|l| l.unwrap().from)
            .collect()
    }

    #[test]
    fn a_drift_event_is_written_once_with_its_link_and_one_already_there_is_left_as_it_is() {
        let (d, _s) = design();
        put(&d, names::record::ARTIFACT, "art:a", &[("name", "A")]);
        let mut b = batch(&d);
        assert!(record_drift_event(&mut b, &event("drift:1", Some("art:a"))).unwrap());
        let written = b
            .record(names::record::DRIFT_EVENT, "drift:1")
            .unwrap()
            .unwrap();
        assert_eq!(
            written.properties["name"],
            Value::String("art:a drift".into())
        );
        assert_eq!(
            written.properties["drift_type"],
            Value::String("checksum_change".into())
        );
        assert_eq!(
            written.properties["severity"],
            Value::String("medium".into())
        );
        assert_eq!(
            written.properties["detected_at"],
            Value::String("2026-12-15T09:00:00Z".into())
        );
        assert_eq!(
            written.properties["resolved"],
            Value::Bool(false),
            "the schema's default"
        );
        assert_eq!(links_into(&b, "art:a"), ["drift:1"]);
        b.commit().unwrap();

        // Seen again, with other words and another time: nothing is written, and the commit is empty.
        let mut b = batch(&d);
        let again = DriftEvent {
            summary: "other words",
            detected_at: Some("2026-12-16T09:00:00Z"),
            ..event("drift:1", Some("art:a"))
        };
        assert!(!record_drift_event(&mut b, &again).unwrap());
        assert_eq!(
            b.record(names::record::DRIFT_EVENT, "drift:1")
                .unwrap()
                .unwrap(),
            written
        );
        assert!(!b.commit().unwrap().committed);

        // Resolved, it is still the same event and is not opened again.
        let mut b = batch(&d);
        let mut set = Properties::new();
        set.insert("resolved".into(), Value::Bool(true));
        b.change_record(names::record::DRIFT_EVENT, "drift:1", set, &[])
            .unwrap();
        assert!(!record_drift_event(&mut b, &again).unwrap());
        let kept = b
            .record(names::record::DRIFT_EVENT, "drift:1")
            .unwrap()
            .unwrap();
        assert_eq!(kept.properties["resolved"], Value::Bool(true));
    }

    #[test]
    fn an_event_with_no_time_carries_none_and_one_about_no_registered_file_draws_no_link() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let undated = DriftEvent {
            detected_at: None,
            ..event("drift:2", None)
        };
        assert!(record_drift_event(&mut b, &undated).unwrap());
        let written = b
            .record(names::record::DRIFT_EVENT, "drift:2")
            .unwrap()
            .unwrap();
        assert!(!written.properties.contains_key("detected_at"));

        // A file named and not registered: the event is written, and no link, as reflow2 guards it.
        assert!(record_drift_event(&mut b, &event("drift:3", Some("art:nobody"))).unwrap());
        assert!(links_into(&b, "art:nobody").is_empty());
        assert!(
            b.links_out("drift:3", Some(names::link::DEPENDS_ON))
                .unwrap()
                .next()
                .is_none()
        );
    }

    #[test]
    fn a_file_is_marked_confirmed_by_changing_the_one_property() {
        let (d, _s) = design();
        put(
            &d,
            names::record::ARTIFACT,
            "art:a",
            &[
                ("name", "A"),
                ("checksum", "sha256:aa"),
                ("location", "src/a.rs"),
            ],
        );
        let before = d
            .view()
            .record(names::record::ARTIFACT, "art:a")
            .unwrap()
            .unwrap();

        let mut b = batch(&d);
        assert!(mark_confirmed(&mut b, "art:a", "2026-12-15T09:00:00Z").unwrap());
        assert!(b.commit().unwrap().committed);
        let after = d
            .view()
            .record(names::record::ARTIFACT, "art:a")
            .unwrap()
            .unwrap();
        let mut expected = before.properties.clone();
        expected.insert(
            "last_confirmed_at".into(),
            Value::String("2026-12-15T09:00:00Z".into()),
        );
        assert_eq!(after.properties, expected, "every other property as it was");

        // The same time again writes nothing; a later one moves the mark.
        let mut b = batch(&d);
        assert!(mark_confirmed(&mut b, "art:a", "2026-12-15T09:00:00Z").unwrap());
        assert!(!b.commit().unwrap().committed);
        let mut b = batch(&d);
        assert!(mark_confirmed(&mut b, "art:a", "2026-12-16T09:00:00Z").unwrap());
        assert_eq!(
            b.record(names::record::ARTIFACT, "art:a")
                .unwrap()
                .unwrap()
                .properties["last_confirmed_at"],
            Value::String("2026-12-16T09:00:00Z".into())
        );

        // A file that is not there is left alone.
        assert!(!mark_confirmed(&mut b, "art:nobody", "2026-12-16T09:00:00Z").unwrap());
        assert!(
            b.record(names::record::ARTIFACT, "art:nobody")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_drift_event_of_a_test_run_is_linked_to_its_check() {
        let (d, _s) = design();
        put(&d, names::record::VERIFICATION, "ver:a", &[("name", "A")]);
        let mut b = batch(&d);
        let of_a_run = DriftEvent {
            name: "ver:a status drift",
            drift_type: "status_mismatch",
            severity: "high",
            depends_on: Some(DependsOn::Check("ver:a")),
            ..event("drift:3", None)
        };
        assert!(record_drift_event(&mut b, &of_a_run).unwrap());
        assert_eq!(links_into(&b, "ver:a"), ["drift:3"]);
        // A check's id is not looked for among the files.
        let wrong_kind = DriftEvent {
            depends_on: Some(DependsOn::File("ver:a")),
            ..event("drift:4", None)
        };
        assert!(record_drift_event(&mut b, &wrong_kind).unwrap());
        assert_eq!(links_into(&b, "ver:a"), ["drift:3"]);
    }
}
