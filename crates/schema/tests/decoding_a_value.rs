//! Decoding a stored value does no more work than the value needs (build 5, step 11).
//!
//! Every record and link read from a design is decoded from MessagePack into [`schema::Value`]s, so what one value
//! costs is paid for every property of every record a check or a report reads. Measured on 2026-12-15 on a design
//! of the everyday size (about 9,500 records and 83,000 links): with serde's derived decoding of an enum whose
//! variants carry no tag, about half the time of `detect_gaps` and `loop_status` went on trying each variant in turn
//! and writing the words of an error for each one that did not fit, a text value failing as a whole number and as a
//! number before it was read as text.
//!
//! Two things are held here. A record's properties decode in at most two thirds of the time the derived decoding
//! takes on the same bytes, in the same run, so the measure does not depend on the machine (watched failing before
//! the decoding was written by hand: the two took the same time; measured after, 38 ms against 106 ms). And the decoding gives, for every input, what the
//! derived decoding gave: the same value, or a refusal where it refused. The workspace forbids unsafe code, so
//! the cost is held by this comparison of times and not by counting allocations.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use schema::{Properties, Value};
use serde::Deserialize;

/// The decoding this replaced: serde's own, for an enum whose variants carry no tag, in the same order.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
enum AsDerived {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<AsDerived>),
    Map(BTreeMap<String, AsDerived>),
}

impl AsDerived {
    fn value(self) -> Value {
        match self {
            AsDerived::Null => Value::Null,
            AsDerived::Bool(b) => Value::Bool(b),
            AsDerived::Int(n) => Value::Int(n),
            AsDerived::Float(x) => Value::Float(x),
            AsDerived::String(s) => Value::String(s),
            AsDerived::List(l) => Value::List(l.into_iter().map(AsDerived::value).collect()),
            AsDerived::Map(m) => Value::Map(m.into_iter().map(|(k, v)| (k, v.value())).collect()),
        }
    }
}

/// Two values are the same when they print the same: a number that is not a number equals itself here.
fn same(a: &Result<Value, String>, b: &Result<Value, String>) -> bool {
    match (a, b) {
        (Ok(a), Ok(b)) => format!("{a:?}") == format!("{b:?}"),
        (Err(_), Err(_)) => true,
        _ => false,
    }
}

static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The tests of this file run one at a time, so that the timed one is not slowed by the others.
fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner())
}

/// The shortest of several timings of `work`: what it costs when nothing else gets in the way.
fn shortest(rounds: usize, mut work: impl FnMut()) -> Duration {
    (0..rounds)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .min()
        .unwrap_or_default()
}

/// A record like a design's: text properties of a sentence or two, a few numbers, a list and a small map.
fn a_record(i: usize) -> Properties {
    let mut record: Properties = (0..12)
        .map(|p| {
            (
                format!("property_{p:02}"),
                Value::String(format!(
                    "the text of property {p} of record {i}, as long as a sentence of a design"
                )),
            )
        })
        .collect();
    record.insert("count".to_string(), Value::Int(i as i64));
    record.insert("share".to_string(), Value::Float(i as f64 / 7.0));
    record.insert("kept".to_string(), Value::Bool(i.is_multiple_of(2)));
    record.insert(
        "tags".to_string(),
        Value::List((0..4).map(|t| Value::String(format!("tag-{t}"))).collect()),
    );
    record.insert(
        "detail".to_string(),
        Value::Map(BTreeMap::from([
            (
                "at".to_string(),
                Value::String("2026-12-15T00:00:00Z".to_string()),
            ),
            ("note".to_string(), Value::Null),
        ])),
    );
    record
}

#[test]
fn a_records_properties_decode_in_two_thirds_of_the_time_of_the_derived_decoding() {
    let _alone = one_at_a_time();
    let stored: Vec<Vec<u8>> = (0..2_000)
        .map(|i| rmp_serde::to_vec(&a_record(i)).unwrap())
        .collect();
    for (i, bytes) in stored.iter().enumerate().take(3) {
        assert_eq!(
            rmp_serde::from_slice::<Properties>(bytes).unwrap(),
            a_record(i)
        );
    }

    let mut now = Duration::MAX;
    let mut derived = Duration::MAX;
    // The two take turns, so that a busy moment on the machine falls on both.
    for _ in 0..5 {
        now = now.min(shortest(3, || {
            for bytes in &stored {
                std::hint::black_box(rmp_serde::from_slice::<Properties>(bytes).unwrap());
            }
        }));
        derived = derived.min(shortest(3, || {
            for bytes in &stored {
                std::hint::black_box(
                    rmp_serde::from_slice::<BTreeMap<String, AsDerived>>(bytes).unwrap(),
                );
            }
        }));
    }
    println!(
        "TIME decoding 2,000 records: {:.1} ms, the derived decoding {:.1} ms, {:.1} times as long",
        now.as_secs_f64() * 1e3,
        derived.as_secs_f64() * 1e3,
        derived.as_secs_f64() / now.as_secs_f64()
    );
    assert!(
        now * 3 <= derived * 2,
        "decoding took {now:?}; the derived decoding took {derived:?}, which is less than one and a half times as long"
    );
}

/// MessagePack inputs, some of them ones this code never writes.
fn message_pack_inputs() -> Vec<Vec<u8>> {
    let mut inputs: Vec<Vec<u8>> = vec![
        vec![0xc0],                                                 // nothing
        vec![0xc2],                                                 // false
        vec![0xc3],                                                 // true
        vec![0x00],                                                 // 0
        vec![0x7f],                                                 // 127
        vec![0xff],                                                 // -1
        vec![0xcc, 0xff],                                           // 255 as u8
        vec![0xd0, 0x80],                                           // -128 as i8
        vec![0xcf, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff], // the largest whole number
        vec![0xcf, 0x80, 0, 0, 0, 0, 0, 0, 0],                      // one more than that, unsigned
        vec![0xcf, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff], // the largest unsigned
        vec![0xd3, 0x80, 0, 0, 0, 0, 0, 0, 0],                      // the smallest whole number
        vec![0xca, 0x3f, 0xc0, 0x00, 0x00],                         // 1.5 in four bytes
        vec![0xca, 0x3d, 0xcc, 0xcc, 0xcd],                         // 0.1 in four bytes
        vec![0xcb, 0x3f, 0xb9, 0x99, 0x99, 0x99, 0x99, 0x99, 0x9a], // 0.1
        vec![0xcb, 0x7f, 0xf8, 0, 0, 0, 0, 0, 0],                   // not a number
        vec![0xcb, 0x7f, 0xf0, 0, 0, 0, 0, 0, 0],                   // infinity
        vec![0xcb, 0x80, 0, 0, 0, 0, 0, 0, 0],                      // minus zero
        vec![0xa0],                                                 // empty text
        vec![0xa3, b'a', b'b', b'c'],                               // text
        vec![0xc4, 0x02, b'o', b'k'],                               // bytes that are text
        vec![0xc4, 0x02, 0xff, 0xfe],                               // bytes that are not text
        vec![0x90],                                                 // empty list
        vec![0x93, 0x01, 0xa1, b'x', 0xc0],                         // a mixed list
        vec![0x80],                                                 // empty map
        vec![0x81, 0xa1, b'k', 0x01],                               // a map with a text name
        vec![0x81, 0x01, 0xa1, b'v'], // a map with a number for a name
        vec![0x81, 0xc4, 0x01, b'k', 0x01], // a map with bytes for a name
        vec![0x82, 0xa1, b'k', 0x01, 0xa1, b'k', 0x02], // a map with one name twice
        vec![0xd4, 0x01, 0x00],       // an extension type
        vec![0x91],                   // a list cut short
        vec![0xa5, b'a'],             // text cut short
        vec![],                       // nothing at all
    ];
    // Everything nested in a list and under a map's name.
    let simple: Vec<Vec<u8>> = inputs.clone();
    for inner in &simple {
        let mut in_list = vec![0x92, 0x01];
        in_list.extend(inner);
        inputs.push(in_list);
        let mut in_map = vec![0x81, 0xa1, b'k'];
        in_map.extend(inner);
        inputs.push(in_map);
    }
    inputs
}

#[test]
fn message_pack_decodes_as_the_derived_decoding_did() {
    let _alone = one_at_a_time();
    for input in message_pack_inputs() {
        let now = rmp_serde::from_slice::<Value>(&input).map_err(|e| e.to_string());
        let before = rmp_serde::from_slice::<AsDerived>(&input)
            .map(AsDerived::value)
            .map_err(|e| e.to_string());
        assert!(
            same(&now, &before),
            "{input:02x?}: now {now:?}, as derived {before:?}"
        );
    }
}

const TEXTS: &[&str] = &[
    "null",
    "true",
    "false",
    "0",
    "-0",
    "17",
    "-17",
    "9223372036854775807",
    "9223372036854775808",
    "18446744073709551615",
    "18446744073709551616",
    "-9223372036854775808",
    "-9223372036854775809",
    "1.0",
    "0.1",
    "1e3",
    "1e400",
    "-2.5e-3",
    "\"\"",
    "\"text\"",
    "\"17\"",
    "[]",
    "[1, \"x\", null, 2.5, true, [3], {\"k\": 4}]",
    "{}",
    "{\"b\": 1, \"a\": {\"d\": [1, 2], \"c\": null}}",
    "{\"k\": 1, \"k\": 2}",
    "[1,",
    "",
];

#[test]
fn json_decodes_as_the_derived_decoding_did() {
    let _alone = one_at_a_time();
    for text in TEXTS {
        let now = serde_json::from_str::<Value>(text).map_err(|e| e.to_string());
        let before = serde_json::from_str::<AsDerived>(text)
            .map(AsDerived::value)
            .map_err(|e| e.to_string());
        assert!(
            same(&now, &before),
            "{text}: now {now:?}, as derived {before:?}"
        );

        // And from a JSON value already read, the way a tool's arguments arrive.
        if let Ok(read) = serde_json::from_str::<serde_json::Value>(text) {
            let now = serde_json::from_value::<Value>(read.clone()).map_err(|e| e.to_string());
            let before = serde_json::from_value::<AsDerived>(read)
                .map(AsDerived::value)
                .map_err(|e| e.to_string());
            assert!(
                same(&now, &before),
                "{text} as a read value: now {now:?}, as derived {before:?}"
            );
        }
    }
}

#[test]
fn yaml_decodes_as_the_derived_decoding_did() {
    let _alone = one_at_a_time();
    let texts = [
        "~",
        "null",
        "true",
        "no",
        "17",
        "-17",
        "0x1f",
        "18446744073709551615",
        "1.5",
        ".inf",
        ".nan",
        "1e3",
        "text",
        "'17'",
        "\"\"",
        "[]",
        "[1, x, ~, 2.5]",
        "{}",
        "{b: 1, a: {d: [1, 2], c: ~}}",
        "{1: x}",
        "{k: 1, k: 2}",
        "- a\n- b: 1\n  c: [2]\n",
        "? [1]\n: x\n",
        "2026-12-15",
        "[1,",
    ];
    for text in texts {
        let now = serde_yaml_ng::from_str::<Value>(text).map_err(|e| e.to_string());
        let before = serde_yaml_ng::from_str::<AsDerived>(text)
            .map(AsDerived::value)
            .map_err(|e| e.to_string());
        assert!(
            same(&now, &before),
            "{text}: now {now:?}, as derived {before:?}"
        );
    }
}
