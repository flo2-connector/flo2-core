//! Tests of detailed design 2's own choices (section 8): S1, S3, S4 and S5.

use std::collections::{BTreeMap, BTreeSet};

use schema::{Properties, Value, names, the_schema, try_the_schema};

// S1: the files are read once at start, and read in every build.

#[test]
fn the_built_in_files_read_as_one_schema() {
    let schema = try_the_schema().unwrap_or_else(|fault| panic!("the files do not read: {fault}"));
    // Every later call gets the same copy.
    assert!(std::ptr::eq(schema, the_schema()));
    assert!(std::ptr::eq(the_schema(), the_schema()));
}

#[test]
fn every_thread_reads_the_one_schema_at_once() {
    let addresses: BTreeSet<usize> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| std::ptr::from_ref(the_schema()).addr()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a reader thread"))
            .collect()
    });
    assert_eq!(addresses.len(), 1);
}

// S3: each type has an 8-byte code made from its name; no two share one, and
// a type's code is the same in every build.

#[test]
fn no_two_types_have_the_same_code() {
    let schema = the_schema();
    let mut seen = BTreeMap::new();
    for name in schema.record_types().chain(schema.link_types()) {
        let code = schema
            .type_code(name)
            .expect("every declared type has a code");
        if let Some(other) = seen.insert(code, name) {
            panic!("{other} and {name} share the code {code}");
        }
    }
    assert_eq!(seen.len(), 28 + 71);
}

#[test]
fn a_types_code_is_the_first_8_bytes_of_the_sha256_of_its_name() {
    use sha2::{Digest, Sha256};
    let schema = the_schema();
    for name in schema.record_types().chain(schema.link_types()) {
        let digest = Sha256::digest(name.as_bytes());
        let code = schema.type_code(name).expect("declared");
        assert_eq!(code.bytes()[..], digest[..8], "{name}");
        assert_eq!(code.bytes().len(), schema::TypeCode::LEN);
    }
}

#[test]
fn a_types_code_is_the_same_in_every_build() {
    // Written down once, computed apart from this crate (SHA-256 of the name).
    // A later build that gives another code for these names has changed what
    // every stored key means.
    let schema = the_schema();
    let pinned = [
        (names::record::PROJECT, "9859597853197476"),
        (names::record::REQUIREMENT, "f5f5690b0ecc41d3"),
        (names::link::CONTAINS, "19f69d88da1e20ef"),
        (names::link::SATISFIES, "7fc3898fb140ec9f"),
    ];
    for (name, hex) in pinned {
        let code = schema.type_code(name).expect("declared");
        assert_eq!(code.to_string(), hex, "{name}");
    }
}

// S4: a record's properties, and a map value, keep their names sorted, so the
// same record stores as the same bytes whatever order it was built in.

fn built_in_order(order: &[&str]) -> Properties {
    let value = |name: &str| -> Value {
        match name {
            "map" => {
                let mut inner = BTreeMap::new();
                for k in order {
                    inner.insert((*k).to_string(), Value::from(*k));
                }
                Value::Map(inner)
            }
            "list" => Value::List(vec![Value::Int(1), Value::Float(0.5), Value::Null]),
            other => Value::from(other),
        }
    };
    let mut props = Properties::new();
    for name in order {
        props.insert((*name).to_string(), value(name));
    }
    props
}

#[test]
fn a_record_stores_as_the_same_bytes_whatever_order_its_map_was_built_in() {
    let forward = ["name", "map", "list", "status", "aardvark", "zebra"];
    let mut backward = forward;
    backward.reverse();
    let a = built_in_order(&forward);
    let b = built_in_order(&backward);
    // As `graph` stores them: one MessagePack map.
    let bytes_a = rmp_serde::to_vec(&a).expect("serialises");
    let bytes_b = rmp_serde::to_vec(&b).expect("serialises");
    assert_eq!(bytes_a, bytes_b);
    // As an export writes them.
    assert_eq!(
        serde_json::to_string(&a).expect("serialises"),
        serde_json::to_string(&b).expect("serialises")
    );
    // And the names come out sorted, at every depth.
    let json = serde_json::to_string(&a).expect("serialises");
    assert!(json.starts_with(r#"{"aardvark":"#), "{json}");
    assert!(
        json.contains(r#""map":{"aardvark":"aardvark","list":"#),
        "{json}"
    );
    // What is stored reads back as what was written.
    let back: Properties = rmp_serde::from_slice(&bytes_a).expect("reads back");
    assert_eq!(back, a);
}

#[test]
fn a_check_hands_back_its_properties_in_sorted_order() {
    let given = built_in_order(&["zebra", "name", "statement"]);
    let report = the_schema().check_record(names::record::REQUIREMENT, given);
    let order: Vec<&String> = report.properties.keys().collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted);
}

// S5: every constant in names.rs names a type the files declare, and every
// declared type has one.

#[test]
fn every_name_constant_names_a_declared_type() {
    let schema = the_schema();
    for name in names::record::ALL {
        assert!(
            schema.record_type(name).is_some(),
            "record type {name} is not declared"
        );
    }
    for name in names::link::ALL {
        assert!(
            schema.link_type(name).is_some(),
            "link type {name} is not declared"
        );
    }
    let records: BTreeSet<&str> = names::record::ALL.iter().copied().collect();
    let links: BTreeSet<&str> = names::link::ALL.iter().copied().collect();
    assert_eq!(
        records.len(),
        names::record::ALL.len(),
        "a record name listed twice"
    );
    assert_eq!(
        links.len(),
        names::link::ALL.len(),
        "a link name listed twice"
    );
    assert_eq!(
        records,
        schema.record_types().collect::<BTreeSet<_>>(),
        "a declared record type has no constant"
    );
    assert_eq!(
        links,
        schema.link_types().collect::<BTreeSet<_>>(),
        "a declared link type has no constant"
    );
}
