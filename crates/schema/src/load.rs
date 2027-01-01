// From reflow2 0.105.0 crates/reflow2-core/src/schema.rs (the files built in) and foundation/core/schema.rs (parse, merge, validate, the full-text mark).
//! Hands the 11 schema files to the shared `schema`, and reads what only they say: the keys it kept for us.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use shared_schema::{KeysKept, LoadError, Properties, Settings};

use crate::{LinkType, RecordType, Schema, said_otherwise, words};

/// The 11 schema files, as `(name, text)`, built into the program. Copied
/// unchanged from reflow2 0.105.0; a later change to reflow2's schema is
/// brought across on purpose. The words of a description that `describe_schema`
/// gives otherwise are in `said_otherwise.rs`.
///
/// The order is not load-bearing for what is accepted: the files are joined
/// first and checked once at the end, so a link in one file may name a record
/// type in another. The first file gives the schema its name and version, as
/// in reflow2.
pub(crate) const FILES: &[(&str, &str)] = &[
    ("core.yaml", include_str!("../files/core.yaml")),
    ("functional.yaml", include_str!("../files/functional.yaml")),
    ("structure.yaml", include_str!("../files/structure.yaml")),
    ("build.yaml", include_str!("../files/build.yaml")),
    ("verify.yaml", include_str!("../files/verify.yaml")),
    ("operate.yaml", include_str!("../files/operate.yaml")),
    (
        "environment.yaml",
        include_str!("../files/environment.yaml"),
    ),
    ("temporal.yaml", include_str!("../files/temporal.yaml")),
    ("inference.yaml", include_str!("../files/inference.yaml")),
    ("dimensions.yaml", include_str!("../files/dimensions.yaml")),
    ("readiness.yaml", include_str!("../files/readiness.yaml")),
];

/// One version of the schema: its number, and the files it adds to the versions before it, as `(name, text)`.
type Version<'a> = (u32, &'a [(&'a str, &'a str)]);

/// Every version of the schema this program knows, oldest first: the one place that names them (the owner's decision
/// of 2026-12-17). The first is reflow2 0.105.0's. A later one lists only the files it adds, because a version drops
/// nothing and gives nothing already written another meaning: a type is as old as the file it is first declared in, and
/// a design holds the types of its own version and of those before it (detailed design 2, section 3, "The versions of
/// the schema"). A file already listed is never changed for a later version; what it adds goes in a file of its own.
pub(crate) const VERSIONS: &[Version<'static>] = &[
    (1, FILES),
    // The risk (the owner's word, 2026-12-31).
    (2, &[("risk.yaml", include_str!("../files/risk.yaml"))]),
];

/// The keys the files use that the shared module does not know. Each is read below, into a type that refuses what it
/// does not know inside it.
const KEPT: KeysKept<'static> = KeysKept {
    file: &[],
    record_type: &[
        "extraction_hint",
        "discrimination",
        "also_called",
        "embedding_field",
        "resolution",
    ],
    link_type: &[
        "extraction_hint",
        "inference_category",
        "deliberately_open",
        "reading",
        "also_called",
        "pass_1_extractable",
    ],
    property: &[],
};

/// The newest of `versions`, which are oldest first: the files of every version read into one schema, which also names
/// every version listed.
pub(crate) fn newest(versions: &[Version<'_>]) -> Result<Schema, LoadError> {
    let known: Vec<u32> = versions.iter().map(|(version, _)| *version).collect();
    let files: Vec<_> = versions.iter().flat_map(|(_, own)| *own).copied().collect();
    let mut schema = read(&files)?;
    if !known.is_sorted_by(|a, b| a < b) {
        return Err(LoadError::InFile {
            file: schema.versions()[0].file.clone(),
            fault: format!(
                "the program lists the schema versions {known:?}, which are not each later than the one before"
            ),
        });
    }
    let listed = versions
        .iter()
        .flat_map(|(version, own)| own.iter().map(move |(file, _)| (*file, *version)));
    for (file, version) in listed {
        if let Some(other) = schema
            .versions()
            .iter()
            .find(|f| f.file == file && f.version != version)
        {
            return Err(LoadError::InFile {
                file: other.file.clone(),
                fault: format!(
                    "it gives the schema version {}, and the program lists it with version {version}",
                    other.version
                ),
            });
        }
    }
    schema.versions_known = known;
    said_otherwise::say_otherwise(&mut schema);
    Ok(schema)
}

/// Read `files` into one schema, in reflow2's words throughout.
pub(crate) fn read(files: &[(&str, &str)]) -> Result<Schema, LoadError> {
    let settings = Settings {
        keys_kept: KEPT,
        words: words::reflow2s,
    };
    let whole = shared_schema::Schema::read(files, &settings)?;
    let mut record_types = BTreeMap::new();
    for name in whole.record_types() {
        let Some(mut definition) = whole.record_type(name).cloned() else {
            continue;
        };
        let mut kept = Kept::of(&whole, name, &mut definition.kept);
        kept.take::<String>("embedding_field")?;
        kept.take::<ResolutionConfig>("resolution")?;
        let record = RecordType {
            hint: kept.take("extraction_hint")?,
            discrimination: kept.take("discrimination")?,
            also_called: kept.take("also_called")?.unwrap_or_default(),
            definition,
        };
        record_types.insert(name.to_string(), record);
    }
    let mut link_types = BTreeMap::new();
    for name in whole.link_types() {
        let Some(mut definition) = whole.link_type(name).cloned() else {
            continue;
        };
        let mut kept = Kept::of(&whole, name, &mut definition.kept);
        kept.take::<bool>("pass_1_extractable")?;
        let link = LinkType {
            hint: kept.take("extraction_hint")?,
            inference_category: kept.take("inference_category")?,
            deliberately_open: kept.take("deliberately_open")?,
            reading: kept.take("reading")?,
            also_called: kept.take("also_called")?.unwrap_or_default(),
            definition,
        };
        if let Some(open) = &link.deliberately_open
            && let Some(unknown) = open
                .from
                .iter()
                .chain(&open.to)
                .find(|t| whole.record_type(t).is_none())
        {
            return Err(fault(
                &whole,
                name,
                &format!("is deliberately open for {unknown}, and there is no such record type"),
            ));
        }
        link_types.insert(name.to_string(), link);
    }
    Ok(Schema {
        versions_known: vec![whole.versions()[0].version],
        whole,
        record_types,
        link_types,
    })
}

fn fault(whole: &shared_schema::Schema, type_name: &str, what: &str) -> LoadError {
    LoadError::InFile {
        file: whole
            .declared_in(type_name, None)
            .unwrap_or_default()
            .to_string(),
        fault: format!("{type_name} {what}"),
    }
}

/// The keys kept with one type, taken one by one into types of ours.
struct Kept<'a> {
    whole: &'a shared_schema::Schema,
    type_name: &'a str,
    keys: Properties,
}

impl<'a> Kept<'a> {
    fn of(whole: &'a shared_schema::Schema, type_name: &'a str, kept: &mut Properties) -> Self {
        Kept {
            whole,
            type_name,
            keys: std::mem::take(kept),
        }
    }

    fn take<T: DeserializeOwned>(&mut self, key: &str) -> Result<Option<T>, LoadError> {
        self.keys
            .remove(key)
            .map(|value| value.read_as())
            .transpose()
            .map_err(|e| fault(self.whole, self.type_name, &format!("has `{key}`: {e}")))
    }
}

/// How a name is matched to a record, for a program that extracts records from text. Read, so that a misspelt key is
/// found, and used by nothing here (choice S6).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ResolutionConfig {
    strategy: ResolutionStrategy,
    fuzzy_threshold: Option<u32>,
    vector_threshold: Option<f64>,
    auto_merge_threshold: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum ResolutionStrategy {
    FuzzyThenVector,
    Exact,
    FuzzyOnly,
    VectorOnly,
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &str = r#"
schema:
  name: one
  version: 3
  node_types:
    Thing:
      properties:
        name: { type: string, required: true, fulltext: true }
  edge_types:
    LINKS:
      from: Thing
      to: Thing
"#;

    fn said<T: std::fmt::Debug>(read: Result<T, LoadError>) -> String {
        read.expect_err("does not read").to_string()
    }

    #[test]
    fn the_first_file_names_the_schema_and_a_later_file_may_add_to_its_types() {
        let two = r#"
schema:
  name: two
  version: 9
  node_types:
    Thing:
      extraction_hint: from two
    Other:
      properties:
        name: { type: string }
  edge_types:
    REACHES:
      from: Other
      to: Thing
"#;
        let s = read(&[("one.yaml", ONE), ("two.yaml", two)]).expect("reads");
        assert_eq!((s.name(), s.version()), ("one", 3));
        assert_eq!(s.record_types().collect::<Vec<_>>(), ["Other", "Thing"]);
        assert_eq!(s.link_types().collect::<Vec<_>>(), ["LINKS", "REACHES"]);
        let thing = s.record_type("Thing").expect("declared");
        assert_eq!(thing.hint.as_deref(), Some("from two"));
        assert!(thing.properties["name"].required);
    }

    #[test]
    fn the_newest_version_listed_is_the_schema_and_it_names_every_version_listed() {
        let more = "schema:\n  name: more\n  version: 4\n  node_types:\n    Added:\n      properties:\n        name: { type: string }\n";
        let (three, four) = ([("one.yaml", ONE)], [("more.yaml", more)]);
        let both = newest(&[(3, &three), (4, &four)]).expect("reads");
        assert_eq!((both.version(), both.versions_known()), (4, &[3, 4][..]));
        // The later one holds everything the earlier did, and a type is as old as the file it stands in.
        assert_eq!(both.record_types().collect::<Vec<_>>(), ["Added", "Thing"]);
        let since = |name: &str| both.since(name);
        assert_eq!(
            (
                since("Thing"),
                since("LINKS"),
                since("Added"),
                since("Not one")
            ),
            (Some(3), Some(3), Some(4), None)
        );
        // A list that disagrees with its files, or is out of order, does not make a schema.
        let other = said(newest(&[(3, &three), (5, &four)]));
        assert!(
            other.contains("more.yaml")
                && other.contains(
                    "it gives the schema version 4, and the program lists it with version 5"
                ),
            "{other}"
        );
        let unordered = said(newest(&[(5, &three), (4, &four)]));
        assert!(
            unordered.contains("the schema versions [5, 4], which are not each later"),
            "{unordered}"
        );
    }

    #[test]
    fn a_file_of_another_version_than_the_rest_is_named() {
        let two = "schema:\n  name: two\n  version: 4\n";
        let files = [("one.yaml", ONE), ("two.yaml", two)];
        let other = said(newest(&[(3, &files)]));
        assert!(
            other.contains("two.yaml") && other.contains("version 4"),
            "{other}"
        );
    }

    #[test]
    fn a_key_that_nothing_reads_is_refused_wherever_it_stands_and_is_named() {
        // The line that is swapped, what it becomes, and the key that is too much, whose name says where it stands.
        // The first four are refused by the shared module; the rest stand inside a key it kept for us.
        let property = "name: { type: string, required: true, fulltext: true }";
        let (thing, links) = ("    Thing:\n", "    LINKS:\n");
        let in_thing = |more: &str| (thing, format!("{thing}      {more}\n"));
        let in_links = |more: &str| (links, format!("{links}      {more}\n"));
        let cases = [
            (
                ("  version: 3\n", "  version: 3\n  in_file: 1\n".into()),
                "in_file",
            ),
            (in_thing("in_type: 1"), "in_type"),
            (in_links("in_link: 1"), "in_link"),
            (
                (property, "name: { type: string, in_property: true }".into()),
                "in_property",
            ),
            (
                in_thing("also_called: { law: [{ term: a, means: b, in_term: c }] }"),
                "in_term",
            ),
            (
                in_thing("discrimination: { cues: [a], in_discrimination: b }"),
                "in_discrimination",
            ),
            (
                in_thing(
                    "discrimination: { confused_with: [{ type: Thing, why: a, in_confused: b }] }",
                ),
                "in_confused",
            ),
            (
                in_thing("resolution: { strategy: exact, in_resolution: 1 }"),
                "in_resolution",
            ),
            (
                in_links("deliberately_open: { from: [Thing], in_open: 1 }"),
                "in_open",
            ),
            (
                in_links("reading: { form: leftover, basis: reviewed, in_reading: 1 }"),
                "in_reading",
            ),
            (
                in_links(
                    "reading: { form: leftover, basis: reviewed, splits: [{ property: a, values: {}, in_split: 1 }] }",
                ),
                "in_split",
            ),
            (
                in_links(
                    "reading: { form: leftover, basis: reviewed, splits: [{ property: a, values: { b: { form: leftover, in_value: 1 } } }] }",
                ),
                "in_value",
            ),
        ];
        assert!(read(&[("one.yaml", ONE)]).is_ok());
        for ((line, with_more), key) in cases {
            assert_eq!(
                ONE.matches(line).count(),
                1,
                "{key}: the line is there once"
            );
            let fault = said(read(&[("one.yaml", &ONE.replace(line, &with_more))]));
            assert!(
                fault.contains("one.yaml") && fault.contains(key),
                "{key}: {fault}"
            );
        }
    }

    #[test]
    fn a_link_open_on_purpose_for_a_type_that_does_not_exist_does_not_read() {
        let bad = ONE.replace(
            "    LINKS:\n",
            "    LINKS:\n      deliberately_open: { from: [Thing], to: [Nowhere] }\n",
        );
        let fault = said(read(&[("one.yaml", &bad)]));
        assert!(
            fault.contains("one.yaml") && fault.contains("LINKS") && fault.contains("Nowhere"),
            "{fault}"
        );
    }
}
