//! The check of interface 2 (docs/interfaces/02-schema.md, section 8): each
//! point it lists, as a test.
//!
//! Where a point says "equals reflow2 0.105.0's", the answer is compared with
//! what reflow2 0.105.0 itself gave for the same files, saved under
//! `tests/golden/`:
//!
//! - `describe.json`: the SHA-256 of each `describe_schema` answer (the whole
//!   vocabulary, each record type, each record type's required properties,
//!   each link type, every pair of record types, the field terms, each field
//!   word), taken over canonical JSON (keys sorted, compact); and the words of
//!   an ask about a type that is not known.
//! - `tables.json`: the name, version, type names, indexed and full-text
//!   properties, full-text mark, paired links, and the record types each link
//!   type accepts at each end.
//! - `checks.json`: records and links checked, with reflow2's refusals in
//!   order and the properties with defaults filled in; and single values.
//!
//! They were made by a small program linked against reflow2-core 0.105.0
//! (kept outside this repository, like the scripts behind
//! docs/where-reflow2s-code-goes.md).

use std::collections::BTreeMap;

use schema::{End, Properties, RefusalKind, Value, props, the_schema};
use serde_json::Value as J;

fn golden(name: &str) -> J {
    let path = format!("{}/tests/golden/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Compact JSON with every object's keys sorted, at any depth.
fn canonical(v: &J) -> String {
    match v {
        J::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(k).expect("a key serialises"),
                        canonical(&m[*k])
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        J::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(",")
        ),
        other => serde_json::to_string(other).expect("a value serialises"),
    }
}

/// The words of a description that flo2-core says otherwise, as reflow2 0.105.0 says them and as
/// flo2-core does: each names a skill flo2-core does not serve (interface 10, rule 7 and section 8; since
/// 2026-12-22). Read back into reflow2's words before an answer is compared, so every other word is still held.
const SAID_OTHERWISE: [(&str, &str); 4] = [
    (
        "a small case where its bound fails (work-a-proof-hole). The search map",
        "a small case where its bound fails. The search map",
    ),
    (
        "The retire-from-design skill (/retire-from-design) walks it, and asks the question that decides it: was \
         this ever true?",
        "The question that decides it: was this ever true?",
    ),
    (
        "the `why` skill's interview of a system's designer",
        "an interview of a system's designer",
    ),
    (
        "session-scoped by its own description, the parallel-work skill says release at checkout, and on a",
        "session-scoped by its own description, and on a",
    ),
];

/// `v` with flo2-core's words of [`SAID_OTHERWISE`] read back into reflow2's.
fn as_reflow2_says(v: J) -> J {
    match v {
        J::String(mut text) => {
            for (theirs, ours) in SAID_OTHERWISE {
                text = text.replace(ours, theirs);
            }
            J::String(text)
        }
        J::Array(items) => items.into_iter().map(as_reflow2_says).collect(),
        J::Object(map) => map
            .into_iter()
            .map(|(k, v)| (k, as_reflow2_says(v)))
            .collect(),
        other => other,
    }
}

/// The SHA-256 of a value's canonical JSON, in reflow2's words, as hex.
fn hash<T: serde::Serialize>(v: &T) -> String {
    use sha2::{Digest, Sha256};
    let json = as_reflow2_says(serde_json::to_value(v).expect("serialises"));
    Sha256::digest(canonical(&json).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn s(v: &J) -> &str {
    v.as_str().expect("a string")
}

// ---------------------------------------------------------------------------
// Point 1: 28 record types and 71 link types; the described schema equals
// reflow2 0.105.0's for the same files.
// ---------------------------------------------------------------------------

#[test]
fn the_schema_built_from_the_files_has_28_record_types_and_71_link_types() {
    let schema = the_schema();
    assert_eq!(schema.record_types().len(), 28);
    assert_eq!(schema.link_types().len(), 71);
}

#[test]
fn the_described_schema_equals_reflow2s() {
    let schema = the_schema();
    let want = golden("describe.json");

    assert_eq!(
        hash(&schema.describe()),
        s(&want["vocabulary"]),
        "the whole vocabulary"
    );
    assert_eq!(
        hash(&schema.field_terms()),
        s(&want["field_terms"]),
        "the field terms"
    );

    let mut differ = Vec::new();
    for (name, h) in want["node_type"].as_object().expect("a map") {
        let got = schema.describe_record_type(name).expect("known");
        if hash(&got) != s(h) {
            differ.push(format!("record type {name}"));
        }
    }
    for (name, h) in want["node_type_required"].as_object().expect("a map") {
        let got = schema.describe_record_type_required(name).expect("known");
        if hash(&got) != s(h) {
            differ.push(format!("required of {name}"));
        }
    }
    for (name, h) in want["edge_type"].as_object().expect("a map") {
        let got = schema.describe_link_type(name).expect("known");
        if hash(&got) != s(h) {
            differ.push(format!("link type {name}"));
        }
    }
    let pairs = want["between"].as_object().expect("a map");
    assert_eq!(pairs.len(), 28 * 28, "every pair of record types");
    for (pair, h) in pairs {
        let (from, to) = pair.split_once("->").expect("from->to");
        let got = schema.link_types_between(from, to).expect("known");
        if hash(&got) != s(h) {
            differ.push(format!("pair {pair}"));
        }
    }
    for (word, h) in want["types_called"].as_object().expect("a map") {
        if hash(&schema.types_called(word)) != s(h) {
            differ.push(format!("field word {word:?}"));
        }
    }
    assert!(differ.is_empty(), "differ from reflow2 0.105.0: {differ:?}");
    // Each of flo2-core's own wordings is said once, in one type's description.
    for (theirs, ours) in SAID_OTHERWISE {
        let of_records = schema.record_types().map(|name| {
            let described = schema.describe_record_type(name).expect("known");
            serde_json::to_value(described).expect("serialises")["properties"].take()
        });
        let of_links = schema.link_types().map(|name| {
            serde_json::to_value(schema.describe_link_type(name).expect("known"))
                .expect("serialises")
        });
        let said: usize = of_records
            .chain(of_links)
            .map(|described| described.to_string().matches(ours).count())
            .sum();
        assert_eq!(said, 1, "{theirs:?}");
    }

    // An ask about a type that is not known, in reflow2's words.
    let errors = &want["errors"];
    let nope = schema.describe_record_type("Nope").unwrap_err();
    assert_eq!(nope.to_string(), s(&errors["node_type"]));
    let nope = schema.describe_link_type("NOPE").unwrap_err();
    assert_eq!(nope.to_string(), s(&errors["edge_type"]));
    let nope = schema.link_types_between("Nope", "Project").unwrap_err();
    assert_eq!(nope.to_string(), s(&errors["between_from"]));
    let nope = schema.link_types_between("Project", "Nope").unwrap_err();
    assert_eq!(nope.to_string(), s(&errors["between_to"]));
}

#[test]
fn the_asks_about_the_types_equal_reflow2s() {
    let schema = the_schema();
    let want = golden("tables.json");
    assert_eq!(schema.name(), s(&want["name"]));
    assert_eq!(
        u64::from(schema.version()),
        want["version"].as_u64().expect("a number")
    );
    let names = |v: &J| -> Vec<String> {
        v.as_array()
            .expect("a list")
            .iter()
            .map(|x| s(x).to_string())
            .collect()
    };
    assert_eq!(
        schema.record_types().collect::<Vec<_>>(),
        names(&want["node_types"])
    );
    assert_eq!(
        schema.link_types().collect::<Vec<_>>(),
        names(&want["edge_types"])
    );
    for name in schema.record_types() {
        assert_eq!(
            schema.indexed_properties(name).expect("known").to_vec(),
            names(&want["indexed"][name]),
            "indexed properties of {name}"
        );
        assert_eq!(
            schema.fulltext_properties(name).expect("known").to_vec(),
            names(&want["fulltext"][name]),
            "full-text properties of {name}"
        );
    }
    assert_eq!(schema.fulltext_mark(), s(&want["fulltext_stamp"]));
    assert_eq!(
        serde_json::to_value(schema.paired_links()).expect("serialises"),
        want["paired"]
    );
    // Which record types each link type accepts at each end.
    for (link, ends) in want["ends"].as_object().expect("a map") {
        let def = schema.link_type(link).expect("known");
        let from: Vec<&str> = schema
            .record_types()
            .filter(|t| def.from.accepts(t))
            .collect();
        let to: Vec<&str> = schema
            .record_types()
            .filter(|t| def.to.accepts(t))
            .collect();
        assert_eq!(from, names(&ends["from"]), "{link} from");
        assert_eq!(to, names(&ends["to"]), "{link} to");
    }
    // Not known is an answer, not a failure (rule 5).
    assert!(schema.record_type("Nope").is_none());
    assert!(schema.link_type("NOPE").is_none());
    assert!(schema.indexed_properties("Nope").is_none());
    assert!(schema.fulltext_properties("Nope").is_none());
    assert!(schema.type_code("Nope").is_none());
}

// ---------------------------------------------------------------------------
// Point 2: each kind of refusal is raised, and several at once come back
// together, in the same order every time.
// ---------------------------------------------------------------------------

fn end<'a>(record_type: &'a str, id: &'a str) -> End<'a> {
    End { record_type, id }
}

#[test]
fn each_kind_of_refusal_is_raised() {
    let schema = the_schema();
    let kinds = |r: &schema::CheckReport| r.refusals.iter().map(|x| x.kind).collect::<Vec<_>>();

    // A required property missing.
    let r = schema.check_record("Requirement", props! {"name" => "A"});
    assert_eq!(kinds(&r), [RefusalKind::MissingRequired]);
    assert_eq!(
        r.refusals[0].to_string(),
        "Validation error on Requirement.statement: required property is missing"
    );

    // A value of the wrong kind.
    let r = schema.check_record(
        "Requirement",
        props! {"name" => "A", "statement" => "S", "taken_as_given" => "yes"},
    );
    assert_eq!(kinds(&r), [RefusalKind::WrongKind]);
    assert_eq!(
        r.refusals[0].to_string(),
        "Validation error on Requirement.taken_as_given: expected type Bool, got string"
    );

    // A value outside the allowed list.
    let r = schema.check_record(
        "Requirement",
        props! {"name" => "A", "statement" => "S", "priority" => "urgent"},
    );
    assert_eq!(kinds(&r), [RefusalKind::NotAllowed]);
    assert_eq!(
        r.refusals[0].to_string(),
        "Validation error on Requirement.priority: invalid enum value 'urgent', expected one of \
         [\"low\", \"medium\", \"high\", \"critical\"]"
    );

    // An end type the link does not allow.
    let r = schema.check_link(
        "DECOMPOSES",
        end("Component", "cmp:a"),
        end("Requirement", "req:b"),
        Properties::new(),
    );
    assert_eq!(kinds(&r), [RefusalKind::EndNotAllowed]);
    assert_eq!(
        r.refusals[0].to_string(),
        "Invalid edge: DECOMPOSES cannot connect Component to Requirement"
    );

    // A link from a record to itself where that is not allowed.
    let r = schema.check_link(
        "CAUSES",
        end("Requirement", "req:a"),
        end("Requirement", "req:a"),
        Properties::new(),
    );
    assert_eq!(kinds(&r), [RefusalKind::LinksToItself]);
    assert!(
        r.refusals[0].to_string().starts_with(
            "Validation error on edge CAUSES.endpoints: 'req:a' cannot be joined to itself by \
             CAUSES: CAUSES is a relation between two different nodes"
        ),
        "{}",
        r.refusals[0]
    );
    // ... and allowed where the link type allows it.
    assert!(schema.link_type("CONTAINS").is_some_and(|l| !l.irreflexive));

    // A type that is not known, and one value out of range.
    let r = schema.check_record("Nope", Properties::new());
    assert_eq!(kinds(&r), [RefusalKind::UnknownType]);
    assert_eq!(r.refusals[0].to_string(), "Unknown node type: Nope");
    let r = schema.check_link(
        "NOPE",
        end("Project", "a"),
        end("Project", "b"),
        Properties::new(),
    );
    assert_eq!(r.refusals[0].to_string(), "Unknown edge type: NOPE");
    let refusal = schema
        .check_value("DimensionAssessment", "confidence", &Value::Float(1.5))
        .expect("refused");
    assert_eq!(refusal.kind, RefusalKind::OutOfRange);
    assert_eq!(
        refusal.to_string(),
        "Validation error on DimensionAssessment.confidence: value 1.5 out of range [0, 1]"
    );
}

#[test]
fn several_refusals_come_back_together_in_the_same_order_every_time() {
    let schema = the_schema();
    // Missing required properties first, then each value, by property name;
    // for a link, its ends before its properties.
    let given = || {
        props! {
            "taken_as_given" => "yes",
            "priority" => "urgent",
            "aliases" => "not a list",
        }
    };
    let first = schema.check_record("Requirement", given());
    let words: Vec<String> = first.refusals.iter().map(ToString::to_string).collect();
    assert_eq!(
        words,
        [
            "Validation error on Requirement.name: required property is missing",
            "Validation error on Requirement.statement: required property is missing",
            "Validation error on Requirement.aliases: expected type ListString, got string",
            "Validation error on Requirement.priority: invalid enum value 'urgent', expected one \
             of [\"low\", \"medium\", \"high\", \"critical\"]",
            "Validation error on Requirement.taken_as_given: expected type Bool, got string",
        ]
    );
    for _ in 0..20 {
        assert_eq!(schema.check_record("Requirement", given()), first);
    }

    // DECOMPOSES joins a Requirement or Resource to one, never a record to
    // itself, and its one property is text.
    let link = || {
        schema.check_link(
            "DECOMPOSES",
            end("Component", "x:1"),
            end("Requirement", "x:1"),
            props! {"note" => 5_i64, "extra" => "kept"},
        )
    };
    let first = link();
    let kinds: Vec<RefusalKind> = first.refusals.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [
            RefusalKind::LinksToItself,
            RefusalKind::EndNotAllowed,
            RefusalKind::WrongKind,
        ]
    );
    assert_eq!(first.undeclared, ["extra"]);
    assert_eq!(first.first_refusal(), first.refusals.first());
    for _ in 0..20 {
        assert_eq!(link(), first);
    }
}

// ---------------------------------------------------------------------------
// Point 3: a missing property with a default is filled in and is not a
// refusal. Point 4: an undeclared property is accepted and named.
// ---------------------------------------------------------------------------

#[test]
fn a_missing_property_with_a_default_is_filled_in_and_is_not_a_refusal() {
    let schema = the_schema();
    let r = schema.check_record("Requirement", props! {"name" => "A", "statement" => "S"});
    assert!(r.is_accepted(), "{:?}", r.refusals);
    assert_eq!(r.properties.get("priority"), Some(&Value::from("medium")));
    assert_eq!(r.properties.get("name"), Some(&Value::from("A")));
    // A value given is kept, not replaced by the default.
    let r = schema.check_record(
        "Requirement",
        props! {"name" => "A", "statement" => "S", "priority" => "high"},
    );
    assert_eq!(r.properties.get("priority"), Some(&Value::from("high")));
    // Links fill their defaults the same way.
    let r = schema.check_link(
        "CAUSES",
        end("Requirement", "req:a"),
        end("Requirement", "req:b"),
        Properties::new(),
    );
    assert!(r.is_accepted(), "{:?}", r.refusals);
    assert_eq!(
        r.properties.get("basis"),
        Some(&Value::from("correlational"))
    );
}

#[test]
fn an_undeclared_property_is_accepted_and_named() {
    let schema = the_schema();
    let r = schema.check_record(
        "Requirement",
        props! {"name" => "A", "statement" => "S", "zz_extra" => 1_i64, "aa_extra" => true},
    );
    assert!(r.is_accepted(), "{:?}", r.refusals);
    assert_eq!(r.undeclared, ["aa_extra", "zz_extra"]);
    assert_eq!(r.properties.get("zz_extra"), Some(&Value::Int(1)));
    assert_eq!(
        schema.check_value("Requirement", "zz_extra", &Value::Int(1)),
        None
    );
    let r = schema.check_link(
        "CAUSES",
        end("Requirement", "req:a"),
        end("Requirement", "req:b"),
        props! {"extra" => "kept"},
    );
    assert!(r.is_accepted(), "{:?}", r.refusals);
    assert_eq!(r.undeclared, ["extra"]);
}

// ---------------------------------------------------------------------------
// Point 5: for every record and link, the check's answer equals reflow2
// 0.105.0's. Covered here over records and links made to raise every refusal
// of every type; a real exported design is not in this repository.
// ---------------------------------------------------------------------------

fn properties_of(v: &J) -> Properties {
    serde_json::from_value(v.clone()).expect("properties")
}

fn words(v: &J) -> Vec<String> {
    v.as_array()
        .expect("a list")
        .iter()
        .map(|x| s(x).to_string())
        .collect()
}

#[test]
fn every_check_answer_equals_reflow2s() {
    let schema = the_schema();
    let want = golden("checks.json");
    let cases = want["cases"].as_array().expect("a list");
    assert!(cases.len() > 300, "the golden holds every type's cases");
    let mut differ = Vec::new();
    for case in cases {
        let ty = s(&case["type"]);
        let given = properties_of(&case["properties"]);
        let report = match s(&case["kind"]) {
            "record" => schema.check_record(ty, given),
            _ => schema.check_link(
                ty,
                end(s(&case["from"]), "from:1"),
                end(s(&case["to"]), "to:1"),
                given,
            ),
        };
        let got: Vec<String> = report.refusals.iter().map(ToString::to_string).collect();
        if got != words(&case["refusals"]) {
            differ.push(format!(
                "{ty}: refusals {got:?} != {:?}",
                words(&case["refusals"])
            ));
        }
        if report.properties != properties_of(&case["filled"]) {
            differ.push(format!("{ty}: the properties with defaults filled in"));
        }
    }
    for v in want["values"].as_array().expect("a list") {
        let value: Value = serde_json::from_value(v["value"].clone()).expect("a value");
        let got = schema
            .check_value(s(&v["type"]), s(&v["property"]), &value)
            .map(|r| r.to_string());
        let expected = v["refusal"].as_str().map(str::to_string);
        if got != expected {
            differ.push(format!(
                "{}.{}: {got:?} != {expected:?}",
                s(&v["type"]),
                s(&v["property"])
            ));
        }
    }
    assert!(
        differ.is_empty(),
        "{} differ: {:#?}",
        differ.len(),
        &differ[..differ.len().min(10)]
    );
}

#[test]
fn a_check_of_a_value_on_a_link_type_uses_the_link_words() {
    let refusal = the_schema()
        .check_value("CAUSES", "basis", &Value::from("guess"))
        .expect("refused");
    assert!(
        refusal
            .to_string()
            .starts_with("Validation error on edge CAUSES.basis: invalid enum value 'guess'"),
        "{refusal}"
    );
    let unknown = the_schema()
        .check_value("Nope", "x", &Value::Null)
        .expect("refused");
    assert_eq!(unknown.to_string(), "Unknown node type: Nope");
}

#[test]
fn the_properties_given_for_an_unknown_type_come_back_as_they_were() {
    let given: Properties = BTreeMap::from([("a".to_string(), Value::Int(1))]);
    let r = the_schema().check_record("Nope", given.clone());
    assert_eq!(r.properties, given);
    assert!(r.undeclared.is_empty());
}
