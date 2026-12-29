//! Which version of its source a design describes (interface 13, section 3; interface 10, section 11,
//! "`reconcile_artifacts`: the argument `source`"). The source is whatever the design was read from or is built into, and
//! that moves on without it: a repository, a set of drawings, a supplier's document. A design may describe several.
//!
//! It is a Resource of `resource_type` [`DESCRIBED_SOURCE`], with the source's `name` and, as its `version`, the version the
//! design describes. No type or property is new, so a design that holds one is read by any program of this schema version.
//! It is no pin: what this design depends on at a version is another matter than what it describes at one.
//!
//! flo2-core's own (2026-12-28, increment "a thing is written once in the design it is about", part 4).

use graph::{Expect, GraphError, Properties, Reader, Value, Writer};
use schema::names;

use crate::Refused;
use crate::common::keep_prior::preserve_prior;

/// The `resource_type` of the record that says which version of a source the design describes.
pub const DESCRIBED_SOURCE: &str = "described-source";

/// A source this design describes, and the version of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DescribedSource {
    /// The record's id.
    pub id: String,
    /// What the source is called.
    pub name: String,
    /// The version of it the design describes, as the source names it.
    pub version: String,
}

/// The sources the design says it describes, in id order. Read by the index of `resource_type`.
pub fn described_sources<R: Reader + ?Sized>(
    reader: &R,
) -> Result<Vec<DescribedSource>, GraphError> {
    let kind = Value::String(DESCRIBED_SOURCE.into());
    let mut out = Vec::new();
    for record in reader.records_by_property(names::record::RESOURCE, "resource_type", &kind)? {
        let record = record?;
        let get = |k: &str| record.properties.get(k).and_then(Value::as_str);
        out.push(DescribedSource {
            name: get("name").unwrap_or_default().into(),
            version: get("version").unwrap_or_default().into(),
            id: record.id,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// The id of the record of the source called `name`.
pub fn described_source_id(name: &str) -> String {
    let mut id = String::from("source:");
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            id.extend(c.to_lowercase());
        } else if !id.ends_with([':', '-']) {
            id.push('-');
        }
    }
    id.trim_end_matches('-').into()
}

/// Say that the design describes `source` at its version from now on. What the record held before is kept as every revise
/// keeps it. A new one is held by the design's project, where it has one, so it stands connected.
pub fn describe_source(batch: &mut dyn Writer, source: &DescribedSource) -> Result<(), Refused> {
    let ty = names::record::RESOURCE;
    let prior = batch.record(ty, &source.id)?;
    let is_another = |held: &Properties| {
        held.get("resource_type").and_then(Value::as_str) != Some(DESCRIBED_SOURCE)
    };
    if prior.as_ref().is_some_and(|p| is_another(&p.properties)) {
        return Err(Refused::Refusal(format!(
            "{} is a record of something else here; call the source by another `name`. Nothing was written.",
            source.id
        )));
    }
    let mut props = prior
        .as_ref()
        .map(|r| r.properties.clone())
        .unwrap_or_default();
    for (key, value) in [
        ("name", source.name.as_str()),
        ("resource_type", DESCRIBED_SOURCE),
        ("version", source.version.as_str()),
    ] {
        props.insert(key.into(), Value::String(value.into()));
    }
    batch.put_record(ty, &source.id, props.clone(), Expect::Either)?;
    if let Some(prior) = &prior {
        preserve_prior(batch, prior, &props)?;
        return Ok(());
    }
    let project = names::record::PROJECT;
    let first = batch.records_of_type(project)?.next().transpose()?;
    if let Some(first) = first {
        let link = names::link::CONTAINS;
        batch.put_link(
            link,
            project,
            &first.id,
            ty,
            &source.id,
            Properties::default(),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::testing::{batch, design, put, refusal};

    fn drawings(version: &str) -> DescribedSource {
        let name = "The drawings, set B";
        DescribedSource {
            id: described_source_id(name),
            name: name.into(),
            version: version.into(),
        }
    }

    #[test]
    fn a_design_says_which_version_of_a_source_it_describes_and_keeps_what_it_said_before() {
        let (d, _) = design();
        put(&d, "Project", "prj:mill", &[("name", "The mill")]);
        assert_eq!(described_sources(&batch(&d)).unwrap(), []);
        for version in ["issue 3", "issue 4"] {
            let mut b = batch(&d);
            describe_source(&mut b, &drawings(version)).unwrap();
            b.commit().unwrap();
        }
        let b = batch(&d);
        assert_eq!(described_sources(&b).unwrap(), [drawings("issue 4")]);
        let id = "source:the-drawings-set-b";
        let held: Vec<_> = b.links_in(id, Some("CONTAINS")).unwrap().collect();
        assert_eq!(held.len(), 1, "the project holds it, once");
        let kept = b.count_records(Some(names::record::SNAPSHOT)).unwrap();
        assert_eq!(kept, 1, "what it said before is kept");
    }

    #[test]
    fn a_record_of_something_else_is_left_alone_and_a_design_with_no_project_can_say_it_too() {
        let (d, _) = design();
        put(
            &d,
            "Resource",
            "source:the-drawings-set-b",
            &[("name", "A press"), ("resource_type", "power")],
        );
        let words = refusal(describe_source(&mut batch(&d), &drawings("issue 3")));
        assert!(
            words.contains("is a record of something else here"),
            "{words}"
        );
        let (d, _) = design();
        let mut b = batch(&d);
        describe_source(&mut b, &drawings("issue 3")).unwrap();
        assert_eq!(described_sources(&b).unwrap().len(), 1);
    }

    #[test]
    fn an_id_is_made_of_the_name() {
        assert_eq!(
            described_source_id("The drawings, set B"),
            "source:the-drawings-set-b"
        );
        assert_eq!(described_source_id(" flo2/core! "), "source:flo2-core");
    }
}
