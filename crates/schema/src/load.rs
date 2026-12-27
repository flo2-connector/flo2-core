// From reflow2 0.105.0 crates/reflow2-core/src/schema.rs (the files built in) and foundation/core/schema.rs (parse, merge, validate, the full-text mark).
//! Reads the 11 schema files, joins them, checks they agree, and builds the
//! lookup tables every later ask uses, so no ask walks the files.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::{
    ExtractionMode, LinkType, LoadError, PairedLink, PropertyDef, RecordType, Schema, TypeCode,
    TypeTables, ValueKind, said_otherwise,
};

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
    ("core", include_str!("../files/core.yaml")),
    ("functional", include_str!("../files/functional.yaml")),
    ("structure", include_str!("../files/structure.yaml")),
    ("build", include_str!("../files/build.yaml")),
    ("verify", include_str!("../files/verify.yaml")),
    ("operate", include_str!("../files/operate.yaml")),
    ("environment", include_str!("../files/environment.yaml")),
    ("temporal", include_str!("../files/temporal.yaml")),
    ("inference", include_str!("../files/inference.yaml")),
    ("dimensions", include_str!("../files/dimensions.yaml")),
    ("readiness", include_str!("../files/readiness.yaml")),
];

/// One version of the schema: its number, and its files as `(name, text)`.
type Version<'a> = (u32, &'a [(&'a str, &'a str)]);

/// Every version of the schema this program knows, oldest first: the one place that names them (the owner's decision
/// of 2026-12-17). There is one, reflow2 0.105.0's. A later version is added here beside the ones before it, which
/// stay: a design says which version it is written under, and one written under a version not listed is not opened.
/// What else the first new version needs decided is in detailed design 2, section 3, "The versions of the schema".
pub(crate) const VERSIONS: &[Version<'static>] = &[(1, FILES)];

/// The newest of `versions`, which are oldest first, read into a schema that also names every version listed.
pub(crate) fn newest(
    versions: &[Version<'_>],
    code_of: fn(&str) -> TypeCode,
) -> Result<Schema, LoadError> {
    let known: Vec<u32> = versions.iter().map(|(version, _)| *version).collect();
    let (listed, files) = versions.last().copied().unwrap_or_default();
    let mut schema = read(files, code_of)?;
    let fault = if schema.version != listed {
        Some(format!(
            "it gives the schema version {}, and the program lists its files as version {listed}",
            schema.version
        ))
    } else if !known.is_sorted_by(|a, b| a < b) {
        Some(format!(
            "the program lists the schema versions {known:?}, which are not each later than the one before"
        ))
    } else {
        None
    };
    if let Some(what) = fault {
        let first = files.first().map_or("", |(name, _)| name);
        return Err(LoadError::Files {
            file: file_name(first),
            what,
        });
    }
    schema.versions_known = known;
    said_otherwise::say_otherwise(&mut schema);
    Ok(schema)
}

/// One file, as it reads. A key that nothing reads is a fault, here and in every definition below it, so a misspelt
/// one is found when the program starts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSchema {
    name: String,
    version: u32,
    node_types: BTreeMap<String, RecordType>,
    edge_types: BTreeMap<String, LinkType>,
    #[serde(default)]
    extraction_modes: BTreeMap<String, ExtractionMode>,
}

/// Which file each type, and each property, came from: what a fault names.
#[derive(Debug, Default)]
struct Origins {
    types: BTreeMap<String, String>,
    properties: BTreeMap<(String, String), String>,
}

impl Origins {
    fn of_type(&self, name: &str) -> String {
        self.types.get(name).cloned().unwrap_or_default()
    }

    fn of_property(&self, owner: &str, property: &str) -> String {
        self.properties
            .get(&(owner.to_string(), property.to_string()))
            .cloned()
            .unwrap_or_else(|| self.of_type(owner))
    }
}

/// Read `files` into one schema, giving each type its code with `code_of`.
pub(crate) fn read(
    files: &[(&str, &str)],
    code_of: fn(&str) -> TypeCode,
) -> Result<Schema, LoadError> {
    let Some(((first_name, first), rest)) = files.split_first() else {
        return Err(LoadError::Files {
            file: String::new(),
            what: "no schema files were given".to_string(),
        });
    };
    let mut origins = Origins::default();
    let mut base = parse(first_name, first)?;
    note_origins(&mut origins, first_name, &base);
    for (name, text) in rest {
        let overlay = parse(name, text)?;
        note_origins(&mut origins, name, &overlay);
        merge(&mut base, overlay);
    }
    agree(&base, &origins)?;
    build(base, code_of)
}

fn file_name(name: &str) -> String {
    format!("{name}.yaml")
}

/// Parse one file, with its top-level `schema:` key unwrapped if present.
fn parse(name: &str, text: &str) -> Result<FileSchema, LoadError> {
    let fault = |e: serde_yaml_ng::Error| LoadError::Files {
        file: file_name(name),
        what: e.to_string(),
    };
    let raw: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).map_err(fault)?;
    let inner = match raw.get("schema") {
        Some(inner) => {
            let beside = raw.as_mapping().into_iter().flat_map(|m| m.keys());
            if let Some(key) = beside.filter_map(|k| k.as_str()).find(|k| *k != "schema") {
                return Err(LoadError::Files {
                    file: file_name(name),
                    what: format!("unknown field `{key}` beside `schema`"),
                });
            }
            inner.clone()
        }
        None => raw,
    };
    serde_yaml_ng::from_value(inner).map_err(fault)
}

fn note_origins(origins: &mut Origins, name: &str, file: &FileSchema) {
    let file_name = file_name(name);
    let types = file
        .node_types
        .iter()
        .map(|(t, d)| (t, &d.properties))
        .chain(file.edge_types.iter().map(|(t, d)| (t, &d.properties)));
    for (type_name, properties) in types {
        origins
            .types
            .entry(type_name.clone())
            .or_insert_with(|| file_name.clone());
        for property in properties.keys() {
            origins
                .properties
                .entry((type_name.clone(), property.clone()))
                .or_insert_with(|| file_name.clone());
        }
    }
}

/// Join another file into the schema, as reflow2 joins them: a type's
/// properties are added (the first declaration of a property wins), and an
/// optional part the later file sets replaces the earlier one.
fn merge(base: &mut FileSchema, other: FileSchema) {
    for (name, record) in other.node_types {
        match base.node_types.get_mut(&name) {
            None => {
                base.node_types.insert(name, record);
            }
            Some(existing) => {
                for (prop_name, prop_def) in record.properties {
                    existing.properties.entry(prop_name).or_insert(prop_def);
                }
                if record.embedding_field.is_some() {
                    existing.embedding_field = record.embedding_field;
                }
                if record.resolution.is_some() {
                    existing.resolution = record.resolution;
                }
                if record.hint.is_some() {
                    existing.hint = record.hint;
                }
                if record.discrimination.is_some() {
                    existing.discrimination = record.discrimination;
                }
                if !record.also_called.is_empty() {
                    existing.also_called = record.also_called;
                }
            }
        }
    }
    for (name, link) in other.edge_types {
        match base.edge_types.get_mut(&name) {
            None => {
                base.edge_types.insert(name, link);
            }
            Some(existing) => {
                for (prop_name, prop_def) in link.properties {
                    existing.properties.entry(prop_name).or_insert(prop_def);
                }
                if link.hint.is_some() {
                    existing.hint = link.hint;
                }
                if link.inference_category.is_some() {
                    existing.inference_category = link.inference_category;
                }
                if link.pass_1_extractable {
                    existing.pass_1_extractable = true;
                }
                if !link.also_called.is_empty() {
                    existing.also_called = link.also_called;
                }
            }
        }
    }
    base.extraction_modes.extend(other.extraction_modes);
}

/// Check the joined files agree with each other. Each fault names the file
/// the faulty declaration came from.
fn agree(schema: &FileSchema, origins: &Origins) -> Result<(), LoadError> {
    let is_record = |name: &str| schema.node_types.contains_key(name);
    let is_record_or_any = |name: &str| name == crate::Ends::WILDCARD || is_record(name);
    let fault = |file: String, what: String| Err(LoadError::Files { file, what });

    for (link_name, link) in &schema.edge_types {
        // reflow2's check: every end names a record type that exists, or `*`.
        for (side, ends) in [("from", &link.from), ("to", &link.to)] {
            for name in ends.names() {
                if !is_record_or_any(name) {
                    return fault(
                        origins.of_type(link_name),
                        format!(
                            "edge type '{link_name}' {side} endpoint references unknown node type '{name}'"
                        ),
                    );
                }
            }
        }
        // The pairs a deliberately open link is meant for are record types.
        if let Some(open) = &link.deliberately_open {
            for name in open.from.iter().chain(&open.to) {
                if !is_record(name) {
                    return fault(
                        origins.of_type(link_name),
                        format!(
                            "edge type '{link_name}' is deliberately open for unknown node type '{name}'"
                        ),
                    );
                }
            }
        }
    }

    let owners = schema
        .node_types
        .iter()
        .map(|(t, d)| ("node type", t, &d.properties))
        .chain(
            schema
                .edge_types
                .iter()
                .map(|(t, d)| ("edge type", t, &d.properties)),
        );
    for (kind, owner, properties) in owners {
        for (prop_name, prop_def) in properties {
            // reflow2's check: full text is only for text.
            if prop_def.fulltext && prop_def.kind != ValueKind::String {
                return fault(
                    origins.of_property(owner, prop_name),
                    format!(
                        "property '{prop_name}' on {kind} '{owner}' declares fulltext: true but has \
                         type {:?}; full-text indexing is only supported on string properties",
                        prop_def.kind
                    ),
                );
            }
            // A property paired with a link names a link type that exists.
            if let Some(twin) = &prop_def.twin_of {
                for link_name in std::iter::once(&twin.edge).chain(&twin.strays_become) {
                    if !schema.edge_types.contains_key(link_name) {
                        return fault(
                            origins.of_property(owner, prop_name),
                            format!(
                                "property '{prop_name}' on {kind} '{owner}' is paired with unknown \
                                 edge type '{link_name}'"
                            ),
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// The lookups for one type's properties.
fn tables_of(properties: &BTreeMap<String, PropertyDef>) -> TypeTables {
    let names_where = |keep: fn(&PropertyDef) -> bool| -> Vec<String> {
        properties
            .iter()
            .filter(|(_, d)| keep(d))
            .map(|(n, _)| n.clone())
            .collect()
    };
    TypeTables {
        required: names_where(|d| d.required),
        defaults: properties
            .iter()
            .filter_map(|(n, d)| d.default.clone().map(|v| (n.clone(), v)))
            .collect(),
        indexed: names_where(|d| d.indexed),
        fulltext: names_where(|d| d.fulltext),
    }
}

/// Every property search reads, as sorted `Type.property` lines, hashed, as
/// reflow2 0.105.0's `fulltext_stamp`.
fn fulltext_mark(record_types: &BTreeMap<String, RecordType>) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let mut lines: Vec<String> = record_types
        .iter()
        .flat_map(|(t, d)| d.tables.fulltext.iter().map(move |p| format!("{t}.{p}")))
        .collect();
    lines.sort_unstable();
    let digest = Sha256::digest(lines.join("\n").as_bytes());
    let mut hex = String::with_capacity(7 + 64);
    hex.push_str("sha256:");
    for b in digest {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// Give every record and link type its code, and refuse two that collide.
fn codes<'a>(
    names: impl Iterator<Item = &'a str>,
    code_of: fn(&str) -> TypeCode,
) -> Result<BTreeMap<String, TypeCode>, LoadError> {
    let mut by_code: BTreeMap<TypeCode, &str> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for name in names {
        let code = code_of(name);
        if let Some(first) = by_code.insert(code, name) {
            return Err(LoadError::CodesCollide {
                first: first.to_string(),
                second: name.to_string(),
            });
        }
        out.insert(name.to_string(), code);
    }
    Ok(out)
}

fn build(file: FileSchema, code_of: fn(&str) -> TypeCode) -> Result<Schema, LoadError> {
    let FileSchema {
        name,
        version,
        node_types: mut record_types,
        edge_types: mut link_types,
        extraction_modes,
    } = file;
    for record in record_types.values_mut() {
        record.tables = tables_of(&record.properties);
    }
    for link in link_types.values_mut() {
        link.tables = tables_of(&link.properties);
    }
    let mut paired: Vec<PairedLink> = record_types
        .iter()
        .flat_map(|(t, d)| {
            d.properties.iter().filter_map(move |(p, def)| {
                def.twin_of.clone().map(|twin| PairedLink {
                    record_type: t.clone(),
                    property: p.clone(),
                    twin,
                })
            })
        })
        .collect();
    paired.sort_by(|a, b| {
        a.record_type
            .cmp(&b.record_type)
            .then(a.property.cmp(&b.property))
    });
    let codes = codes(
        record_types
            .keys()
            .chain(link_types.keys())
            .map(String::as_str),
        code_of,
    )?;
    let coded = codes
        .iter()
        .map(|(name, code)| {
            (
                code.bytes(),
                (name.clone(), record_types.contains_key(name)),
            )
        })
        .collect();
    Ok(Schema {
        name,
        version,
        versions_known: vec![version],
        fulltext_mark: fulltext_mark(&record_types),
        record_types,
        link_types,
        extraction_modes,
        paired,
        codes,
        coded,
    })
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

    fn read_one(files: &[(&str, &str)]) -> Result<Schema, LoadError> {
        read(files, TypeCode::of_name)
    }

    #[test]
    fn the_first_file_names_the_schema_and_a_later_file_may_name_its_types() {
        let two = r#"
schema:
  name: two
  version: 9
  node_types:
    Other:
      properties:
        name: { type: string }
  edge_types:
    REACHES:
      from: Other
      to: Thing
"#;
        let s = read_one(&[("one", ONE), ("two", two)]).expect("reads");
        assert_eq!((s.name(), s.version()), ("one", 3));
        assert_eq!(s.record_types().collect::<Vec<_>>(), ["Other", "Thing"]);
        assert_eq!(s.link_types().collect::<Vec<_>>(), ["LINKS", "REACHES"]);
    }

    #[test]
    fn the_newest_version_listed_is_the_schema_and_it_names_every_version_listed() {
        let four = ONE.replace("version: 3", "version: 4");
        let (three, four) = ([("one", ONE)], [("one", four.as_str())]);
        let both = newest(&[(3, &three), (4, &four)], TypeCode::of_name).expect("reads");
        assert_eq!((both.version(), both.versions_known()), (4, &[3, 4][..]));
        // A list that disagrees with its files, or is out of order, does not make a schema.
        let said =
            |versions: &[Version<'_>]| newest(versions, TypeCode::of_name).unwrap_err().to_string();
        assert_eq!(
            said(&[(3, &three), (5, &four)]),
            "one.yaml: it gives the schema version 4, and the program lists its files as version 5"
        );
        assert_eq!(
            said(&[(5, &three), (4, &four)]),
            "one.yaml: the program lists the schema versions [5, 4], which are not each later than the one before"
        );
    }

    #[test]
    fn a_file_that_does_not_read_is_named() {
        let err = read_one(&[("one", ONE), ("broken", "schema: [not, a, map")]).unwrap_err();
        match err {
            LoadError::Files { file, .. } => assert_eq!(file, "broken.yaml"),
            other => panic!("expected a file fault, got {other:?}"),
        }
    }

    #[test]
    fn a_misspelt_kind_of_value_does_not_read() {
        let bad = ONE.replace("type: string, required", "type: strng, required");
        assert!(matches!(
            read_one(&[("one", &bad)]),
            Err(LoadError::Files { .. })
        ));
    }

    #[test]
    fn a_key_that_nothing_reads_is_refused_wherever_it_stands_and_is_named() {
        // Each line that is swapped, and the same line with a key more, whose name says where it stands.
        let property = "name: { type: string, required: true, fulltext: true }";
        let cases = [
            ("schema:\n", "beside_schema: 1\nschema:\n", "beside_schema"),
            ("  version: 3\n", "  version: 3\n  in_file: 1\n", "in_file"),
            ("    Thing:\n", "    Thing:\n      in_type: 1\n", "in_type"),
            ("    LINKS:\n", "    LINKS:\n      in_link: 1\n", "in_link"),
            (
                property,
                "name: { type: string, in_property: true }",
                "in_property",
            ),
            (
                property,
                "name: { type: string, twin_of: { edge: LINKS, names: source, in_twin: 1 } }",
                "in_twin",
            ),
            (
                "    Thing:\n",
                "    Thing:\n      also_called: { law: [{ term: a, means: b, in_term: c }] }\n",
                "in_term",
            ),
            (
                "    Thing:\n",
                "    Thing:\n      discrimination: { cues: [a], in_discrimination: b }\n",
                "in_discrimination",
            ),
            (
                "    Thing:\n",
                "    Thing:\n      discrimination: { confused_with: [{ type: Thing, why: a, in_confused: b }] }\n",
                "in_confused",
            ),
            (
                "    Thing:\n",
                "    Thing:\n      resolution: { strategy: exact, in_resolution: 1 }\n",
                "in_resolution",
            ),
            (
                "    LINKS:\n",
                "    LINKS:\n      deliberately_open: { from: [Thing], in_open: 1 }\n",
                "in_open",
            ),
            (
                "    LINKS:\n",
                "    LINKS:\n      reading: { form: leftover, basis: reviewed, in_reading: 1 }\n",
                "in_reading",
            ),
            (
                "    LINKS:\n",
                "    LINKS:\n      reading: { form: leftover, basis: reviewed, splits: [{ property: a, values: {}, in_split: 1 }] }\n",
                "in_split",
            ),
            (
                "    LINKS:\n",
                "    LINKS:\n      reading: { form: leftover, basis: reviewed, splits: [{ property: a, values: { b: { form: leftover, in_value: 1 } } }] }\n",
                "in_value",
            ),
            (
                "  version: 3\n",
                "  version: 3\n  extraction_modes: { fast: { include: all, in_mode: 1 } }\n",
                "in_mode",
            ),
        ];
        assert!(read_one(&[("one", ONE)]).is_ok());
        for (line, with_more, key) in cases {
            assert_eq!(
                ONE.matches(line).count(),
                1,
                "{key}: the line is there once"
            );
            match read_one(&[("one", &ONE.replace(line, with_more))]) {
                Err(LoadError::Files { file, what }) => {
                    assert_eq!(file, "one.yaml", "{key}");
                    assert!(
                        what.contains(&format!("unknown field `{key}`")),
                        "{key}: {what}"
                    );
                }
                other => panic!("{key}: expected a file fault, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_link_naming_a_record_type_that_does_not_exist_names_its_file_and_what() {
        let two = r#"
schema:
  name: two
  version: 1
  node_types: {}
  edge_types:
    REACHES:
      from: Thing
      to: Nowhere
"#;
        let err = read_one(&[("one", ONE), ("two", two)]).unwrap_err();
        assert_eq!(
            err,
            LoadError::Files {
                file: "two.yaml".to_string(),
                what: "edge type 'REACHES' to endpoint references unknown node type 'Nowhere'"
                    .to_string(),
            }
        );
    }

    #[test]
    fn full_text_on_a_property_that_is_not_text_does_not_read() {
        let bad = ONE.replace(
            "name: { type: string, required: true, fulltext: true }",
            "name: { type: int, fulltext: true }",
        );
        let err = read_one(&[("one", &bad)]).unwrap_err();
        assert!(err.to_string().contains("full-text indexing"), "{err}");
    }

    #[test]
    fn a_property_paired_with_a_link_type_that_does_not_exist_does_not_read() {
        let bad = ONE.replace(
            "name: { type: string, required: true, fulltext: true }",
            "name: { type: string, twin_of: { edge: GONE, names: source } }",
        );
        let err = read_one(&[("one", &bad)]).unwrap_err();
        assert!(err.to_string().contains("'GONE'"), "{err}");
    }

    #[test]
    fn two_types_whose_codes_collide_stop_the_start_and_are_both_named() {
        let same = |_: &str| TypeCode([7; 8]);
        let err = read(&[("one", ONE)], same).unwrap_err();
        assert_eq!(
            err,
            LoadError::CodesCollide {
                first: "Thing".to_string(),
                second: "LINKS".to_string(),
            }
        );
        assert!(err.to_string().contains("Thing and LINKS"), "{err}");
    }

    #[test]
    fn a_later_file_adds_properties_and_the_first_declaration_wins() {
        let two = r#"
schema:
  name: two
  version: 1
  node_types:
    Thing:
      properties:
        name: { type: int }
        size: { type: float }
      extraction_hint: from two
  edge_types: {}
"#;
        let s = read_one(&[("one", ONE), ("two", two)]).expect("reads");
        let thing = s.record_type("Thing").expect("declared");
        assert_eq!(thing.properties["name"].kind, ValueKind::String);
        assert_eq!(thing.properties["size"].kind, ValueKind::Float);
        assert_eq!(thing.hint.as_deref(), Some("from two"));
    }
}
