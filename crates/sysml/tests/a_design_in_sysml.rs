//! `sysml` alone, on the stand-in design of `graph` and the stand-in results of `views`: nothing real below it.
//!
//! What the text says is held here. That it is SysML is shown by the standard's own reference software, which is a large
//! download and is run by hand: `SAID=<folder> cargo test -p sysml -- --ignored written_out` writes the texts to read
//! (detailed design 17).

use std::collections::{BTreeMap, BTreeSet};

use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, Value};
use schema::names::{link, record};
use schema::{PropertyDef, ValueKind, the_schema};
use sysml::{NotTranslated, Report, Tally, Translated, translate};
use views::stand_in::StandInKept;

fn properties(json: serde_json::Value) -> Properties {
    serde_json::from_value(json).unwrap()
}

fn read(design: &StandInReader) -> Translated {
    translate(design, &StandInKept::over(design), "the drone").unwrap()
}

/// What the text must hold, as lines with no indent.
fn holds(made: &Translated, lines: &[&str]) {
    for line in lines {
        assert!(
            made.text.lines().any(|l| l.trim() == *line),
            "not in the text: {line}\n{}",
            made.text
        );
    }
}

/// How many of a type were left out for a reason that holds `why`.
fn left_out(tally: &Tally, what: &str, why: &str) -> u64 {
    let rows = tally.left_out.iter();
    rows.filter(|r| r.what == what && r.why.contains(why))
        .map(|r| r.count)
        .sum()
}

fn in_another_form(report: &Report, what: &str, how: &str) -> u64 {
    let rows = report.in_another_form.iter();
    rows.filter(|r| r.what == what && r.why.contains(how))
        .map(|r| r.count)
        .sum()
}

/// A small design, written as a person would.
fn drone() -> StandInReader {
    let mut d = StandInReader::new();
    for (record_type, id, held) in [
        (
            record::PROJECT,
            "proj:drone",
            serde_json::json!({"name": "Orchard drone", "description": "Counts the fruit on each tree."}),
        ),
        (
            record::REQUIREMENT,
            "req:count",
            serde_json::json!({"name": "Counts fruit", "statement": "The drone counts the fruit on every tree.",
                "status": "accepted"}),
        ),
        (
            record::REQUIREMENT,
            "req:dusk",
            serde_json::json!({"name": "Counts at dusk", "statement": "It counts as well at dusk as at noon.",
                "status": "proposed"}),
        ),
        (
            record::CONSTRAINT,
            "qty:mass",
            serde_json::json!({"name": "Mass at take-off", "statement": "The drone weighs at most 2.5 kg.",
                "quantity": "mass", "unit": "kg", "limit": 2.5, "direction": "maximum", "composition": "sum",
                "limit_source": "art:mass-sum"}),
        ),
        (
            record::ARTIFACT,
            "art:mass-sum",
            serde_json::json!({"name": "The mass worked out", "description": "lift / margin",
                "signature": "{\"record_format\":\"calculation\"}"}),
        ),
        (
            record::CAPABILITY,
            "cap:see",
            serde_json::json!({"name": "See the fruit", "description": "Takes a picture of each tree.",
                "status": "verified"}),
        ),
        (
            record::CAPABILITY,
            "cap:count",
            serde_json::json!({"name": "Count the fruit", "status": "planned"}),
        ),
        (
            record::FLOW,
            "flow:round",
            serde_json::json!({"name": "One round of the orchard"}),
        ),
        (
            record::COMPONENT,
            "cmp:drone",
            serde_json::json!({"name": "Drone", "purpose": "Flies the round.", "status": "in_progress"}),
        ),
        (
            record::COMPONENT,
            "cmp:camera",
            serde_json::json!({"name": "Camera", "purpose": "Takes the pictures.", "status": "realized"}),
        ),
        (
            record::COMPONENT,
            "cmp:counter",
            serde_json::json!({"name": "Counter", "purpose": "Counts on each picture.", "status": "planned"}),
        ),
        (
            record::INTERFACE,
            "ifc:picture",
            serde_json::json!({"name": "Picture", "description": "One picture of one tree."}),
        ),
        (
            record::VERIFICATION,
            "ver:count",
            serde_json::json!({"name": "Counted by hand as well", "method": "test", "status": "passing",
                "last_run_at": "2026-11-03"}),
        ),
        (
            record::DECISION,
            "dec:one-camera",
            serde_json::json!({"name": "One camera", "decision": "One camera, looking sideways.",
                "rationale": "A second weighs more than it sees.", "status": "accepted"}),
        ),
        (
            record::DECISION,
            "dec:night",
            serde_json::json!({"name": "Fly at night?", "decision": "Perhaps.", "status": "proposed"}),
        ),
        (
            record::CONTRIBUTOR,
            "who:ann",
            serde_json::json!({"name": "Ann Orchard", "kind": "person"}),
        ),
        (
            record::TEMPORAL_FACT,
            "fact:camera-mass",
            serde_json::json!({"name": "Camera as weighed", "subject_id": "cmp:camera", "fact_type": "measurement",
                "value": "{\"value\": 310, \"unit\": \"g\"}"}),
        ),
    ] {
        d = d.with_record(record_type, id, properties(held));
    }
    for (link_type, from, to, held) in [
        (
            link::CONTAINS,
            "proj:drone",
            "req:count",
            serde_json::json!({}),
        ),
        (
            link::CONTAINS,
            "cmp:drone",
            "cmp:camera",
            serde_json::json!({}),
        ),
        (
            link::CONTAINS,
            "cmp:drone",
            "cmp:counter",
            serde_json::json!({}),
        ),
        (
            link::DECOMPOSES,
            "req:dusk",
            "req:count",
            serde_json::json!({}),
        ),
        (
            link::SATISFIES,
            "cap:see",
            "req:count",
            serde_json::json!({"coverage": "partial"}),
        ),
        (
            link::SATISFIES,
            "cap:count",
            "req:count",
            serde_json::json!({"coverage": "full"}),
        ),
        (
            link::SATISFIES,
            "cap:see",
            "req:dusk",
            serde_json::json!({"coverage": "full"}),
        ),
        (
            link::ALLOCATED_TO,
            "cap:see",
            "cmp:camera",
            serde_json::json!({}),
        ),
        (
            link::CONSTRAINS,
            "qty:mass",
            "cmp:camera",
            serde_json::json!({"contribution": 300.0, "unit": "g"}),
        ),
        (
            link::PROVIDES,
            "cmp:camera",
            "ifc:picture",
            serde_json::json!({}),
        ),
        (
            link::CONSUMES,
            "cmp:counter",
            "ifc:picture",
            serde_json::json!({}),
        ),
        (
            link::PART_OF_FLOW,
            "cap:see",
            "flow:round",
            serde_json::json!({"step_order": 1}),
        ),
        (
            link::PART_OF_FLOW,
            "cap:count",
            "flow:round",
            serde_json::json!({"step_order": 2}),
        ),
        (
            link::VERIFIES,
            "ver:count",
            "req:count",
            serde_json::json!({}),
        ),
        (
            link::VERIFIES,
            "ver:count",
            "cap:count",
            serde_json::json!({}),
        ),
        (
            link::GOVERNED_BY,
            "cmp:camera",
            "dec:one-camera",
            serde_json::json!({}),
        ),
        (
            link::AUTHORED_BY,
            "dec:one-camera",
            "who:ann",
            serde_json::json!({}),
        ),
        (
            link::DOCUMENTS,
            "art:mass-sum",
            "qty:mass",
            serde_json::json!({}),
        ),
        (
            link::ABOUT_ENTITY,
            "fact:camera-mass",
            "cmp:camera",
            serde_json::json!({}),
        ),
    ] {
        d = d.with_link(link_type, from, to, properties(held));
    }
    d
}

#[test]
fn a_small_design_reads_in_sysml_as_it_was_meant() {
    let made = read(&drone());
    holds(
        &made,
        &[
            "package <'proj:drone'> 'Orchard drone' {",
            "requirement <'req:count'> 'Counts fruit' {",
            "doc /* The drone counts the fruit on every tree. */",
            "requirement <'req:dusk'> 'Counts at dusk' {",
            "attribute limit :> ISQ::mass = 2.5 [SI::kg];",
            "require constraint { actual <= limit }",
            "attribute <'fact:camera-mass'> 'Camera as weighed' :> ISQ::mass = 310 [SI::g];",
            "port <'ifc:picture'> 'Picture' : 'Interfaces'::'Picture';",
            "port <'ifc:picture'> 'Picture' : ~'Interfaces'::'Picture';",
            "interface 'join' connect 'Structure'::'cmp:drone'.'cmp:camera'.'ifc:picture' to \
             'Structure'::'cmp:drone'.'cmp:counter'.'ifc:picture';",
            "allocate 'Functions'::'cap:see' to 'Structure'::'cmp:drone'.'cmp:camera';",
            "allocate 'Requirements'::'qty:mass' to 'Structure'::'cmp:drone'.'cmp:camera' \
             { attribute contribution :> ISQ::mass = 300 [SI::g]; }",
            "first 'step 1' then 'step 2';",
            "subject :> 'Functions'::'cap:count';",
            "objective { verify 'Requirements'::'req:count'; }",
            "metadata <'dec:one-camera'> 'One camera' : ModelingMetadata::Rationale about \
             'Structure'::'cmp:drone'::'cmp:camera' {",
            "metadata : ModelingMetadata::Rationale about 'Requirements'::'qty:mass' \
             { text = \"Worked out: lift / margin\"; }",
        ],
    );
    assert!(!made.text.contains("Ann Orchard") && !made.text.contains("who:ann"));
    assert_eq!(made.report.words_that_name_a_person, None);
    let records = &made.report.records;
    assert_eq!((records.held, records.written), (17, 15));
    assert_eq!(left_out(records, record::CONTRIBUTOR, "kept out"), 1);
    assert_eq!(left_out(records, record::DECISION, "accepted decision"), 1);
    let links = &made.report.links;
    assert_eq!((links.held, links.written), (19, 18));
    assert_eq!(read(&drone()), made, "the same design gives the same text");
}

/// A need is written as satisfied only when it is met in full by something that is made.
#[test]
fn only_a_need_met_in_full_is_written_as_satisfied() {
    let made = read(&drone());
    let satisfied: Vec<&str> = made
        .text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("satisfy"))
        .collect();
    assert_eq!(
        satisfied,
        ["satisfy 'Requirements'::'req:count'.'req:dusk' by 'Functions'::'cap:see';"]
    );
    holds(
        &made,
        &[
            "dependency 'meets in part' from 'Functions'::'cap:see' to 'Requirements'::'req:count';",
            "dependency 'is meant to meet' from 'Functions'::'cap:count' to 'Requirements'::'req:count';",
        ],
    );
    let how = |words| in_another_form(&made.report, link::SATISFIES, words);
    assert_eq!((how("meets in part"), how("is meant to meet")), (1, 1));
}

/// Two members of one element never have one id or one name: the standard allows it with a warning, and a reader cannot tell
/// them apart.
fn told_apart(text: &str) {
    let mut open: Vec<BTreeSet<String>> = Vec::new();
    for line in text.lines() {
        let deep = line.len() - line.trim_start_matches('\t').len();
        open.truncate(deep + 1);
        open.resize_with(deep + 1, BTreeSet::new);
        let Some((_, rest)) = line.split_once(" <'") else {
            continue;
        };
        let Some((id, rest)) = rest.split_once("'> '") else {
            continue;
        };
        let name = rest.replace("\\\\", "  ").replace("\\'", "  ");
        let name = &rest[..name.find('\'').unwrap()];
        for said in BTreeSet::from([id, name]) {
            assert!(
                open[deep].insert(said.to_string()),
                "{said} twice beside each other: {line}"
            );
        }
    }
}

/// A part that both offers a join and uses it has one port for it, and the other link goes in words.
#[test]
fn a_part_on_both_sides_of_a_join_has_one_port() {
    let both = drone()
        .with_link(
            link::PROVIDES,
            "cmp:counter",
            "ifc:picture",
            Properties::new(),
        )
        .with_record(
            record::COMPONENT,
            "cmp:log",
            properties(serde_json::json!({"name": "Log", "purpose": "Keeps the counts."})),
        )
        .with_link(link::CONSUMES, "cmp:log", "ifc:picture", Properties::new());
    let made = read(&both);
    told_apart(&made.text);
    assert_eq!(made.text.matches("port <'ifc:picture'>").count(), 3);
    assert_eq!(
        made.text.matches("connect 'Structure'").count(),
        2,
        "both that offer it are joined to the one that uses it"
    );
    holds(
        &made,
        &[
            "dependency 'uses the join' from 'Structure'::'cmp:drone'::'cmp:counter' to 'Interfaces'::'ifc:picture';",
        ],
    );
}

/// A name that would close its quotes, end its comment or hide another is written so that it does none of these.
#[test]
fn words_that_mean_something_in_sysml_are_written_as_words() {
    let part = |name: &str, purpose: &str| {
        properties(serde_json::json!({"name": name, "purpose": purpose}))
    };
    let d = StandInReader::new()
        .with_record(
            record::COMPONENT,
            "cmp:a",
            part("Ann's \\ part", "ends */ here *"),
        )
        .with_record(record::COMPONENT, "cmp:b", part("Pump", "one"))
        .with_record(record::COMPONENT, "cmp:c", part("Pump", "two"))
        .with_record(
            record::COMPONENT,
            "cmp:d",
            part("cmp:b", "called as another's id"),
        )
        .with_record(
            record::COMPONENT,
            "cmp:e",
            part("ISQ\n", "called as the library"),
        )
        .with_record(record::COMPONENT, "actual", part("  ", "no name"));
    let made = read(&d);
    holds(
        &made,
        &[
            "package 'the drone' {",
            "part <'cmp:a'> 'Ann\\'s \\\\ part' {",
            "doc /* ends * / here *  */",
            "part <'cmp:b'> 'Pump' {",
            "part <'cmp:c'> 'Pump (cmp:c)' {",
            "part <'cmp:d'> 'cmp:b (cmp:d)' {",
            "part <'cmp:e'> 'ISQ (cmp:e)' {",
            "part <'actual (id)'> '(actual)' {",
        ],
    );
    assert_eq!(
        in_another_form(&made.report, record::COMPONENT, "id behind it"),
        3
    );
}

#[test]
fn a_record_that_is_over_or_only_argued_stays_behind_and_is_counted() {
    let need = |status: &str| {
        properties(serde_json::json!({"name": status, "statement": "s", "status": status}))
    };
    let mut argued = need("accepted");
    argued.insert("statement_kind".into(), Value::String("claim".into()));
    let d = StandInReader::new()
        .with_record(record::REQUIREMENT, "req:stays", need("accepted"))
        .with_record(record::REQUIREMENT, "req:dropped", need("dropped"))
        .with_record(record::REQUIREMENT, "req:withdrawn", need("accepted"))
        .with_record(record::REQUIREMENT, "req:argued", argued)
        .with_record(
            record::QUESTION,
            "question:of-nothing",
            properties(serde_json::json!({"question": "Which?", "status": "asked"})),
        )
        .with_link(
            link::DEPENDS_ON,
            "req:stays",
            "req:dropped",
            Properties::new(),
        );
    let kept = StandInKept::over(&d).with_withdrawn(&["req:withdrawn"]);
    let made = translate(&d, &kept, "needs").unwrap();
    let records = &made.report.records;
    assert_eq!((records.held, records.written), (5, 1));
    for why in ["dropped", "withdrawn", "argument"] {
        assert_eq!(left_out(records, record::REQUIREMENT, why), 1, "{why}");
    }
    assert_eq!(left_out(records, record::QUESTION, "about nothing"), 1);
    assert_eq!(
        left_out(&made.report.links, link::DEPENDS_ON, "stayed behind"),
        1
    );
}

#[test]
fn words_that_name_a_person_are_pointed_out() {
    let d = drone().with_record(
        record::REQUIREMENT,
        "req:asked",
        properties(
            serde_json::json!({"name": "Asked for", "statement": "Ann Orchard wants a handle."}),
        ),
    );
    let naming = read(&d).report.words_that_name_a_person.unwrap();
    assert_eq!(
        (naming.count, naming.first),
        (1, vec!["req:asked".to_string()])
    );
}

/// Parts inside parts as deep as a design may go, and a ring of them, which no design should hold and one may.
#[test]
fn nesting_has_no_depth_it_fails_at_and_a_ring_is_opened() {
    let named =
        |n: usize| properties(serde_json::json!({"name": format!("Part {n}"), "purpose": "p"}));
    let mut d = StandInReader::new();
    for n in 0..3_000 {
        d = d.with_record(record::COMPONENT, &format!("cmp:{n:04}"), named(n));
        let inside = format!("cmp:{:04}", (n + 1) % 3_000);
        d = d.with_link(
            link::CONTAINS,
            &format!("cmp:{n:04}"),
            &inside,
            Properties::new(),
        );
    }
    let made = read(&d);
    assert_eq!(made.report.records.written, 3_000);
    assert_eq!(made.report.links.written, 3_000);
    assert_eq!(in_another_form(&made.report, link::CONTAINS, "holds"), 1);
}

#[test]
fn a_read_that_fails_gives_no_text() {
    for read in [
        ReadKind::RecordsOfType,
        ReadKind::LinksOfType,
        ReadKind::CountRecords,
    ] {
        let d = drone().failing(read, None, "the disk is gone");
        let kept_over = drone();
        let Err(e) = translate(&d, &StandInKept::over(&kept_over), "d") else {
            panic!("{read:?} failed and a text was given");
        };
        assert!(e.to_string().contains("the disk is gone"), "{e}");
    }
    let stopped = drone().stopped_from_read(3);
    let kept_over = drone();
    assert!(matches!(
        translate(&stopped, &StandInKept::over(&kept_over), "d"),
        Err(NotTranslated::Read(_))
    ));
}

/// A value of the kind a property declares: the `n`th of its values, or words that are hard to write down.
fn a_value(of: &str, name: &str, declared: &PropertyDef, n: usize) -> Option<Value> {
    if let Some(values) = &declared.values {
        return Some(Value::String(values.get(n % values.len())?.clone()));
    }
    // A breach that was mended stays behind: every other two are still open.
    if (of, name) == (link::VIOLATES_RULE, "resolved_at") && n % 4 < 2 {
        return None;
    }
    Some(match declared.kind {
        ValueKind::Int => Value::Int(n as i64),
        ValueKind::Float => Value::Float(n as f64 + 0.25),
        ValueKind::Bool => Value::Bool(n.is_multiple_of(2)),
        ValueKind::ListString => Value::List(vec![Value::String(format!("{name} {n}"))]),
        _ => Value::String(match (of, name) {
            (_, "unit") => ["kg", "USD", "mW", "", "kg/m^3"][n % 5].to_string(),
            (record::TEMPORAL_FACT, "value") => format!("{{\"value\": -{n}.5, \"unit\": \"kPa\"}}"),
            (record::TEMPORAL_FACT, "subject_id") => format!("component:{n}"),
            (record::CONSTRAINT, "limit_source") => format!("artifact:{n}"),
            (record::ARTIFACT, "signature") => "{\"record_format\":\"calculation\"}".to_string(),
            (link::INTERACTS_WITH, "interaction") => ["performs", "reads"][n % 2].to_string(),
            (record::CONTRIBUTOR, "name") => format!("Somebody {n}"),
            // Two of each type have one name.
            (_, "name") => format!("{of}'s \"name\" \\ {}", n / 2),
            _ => format!("{name} of {of} */ {n}\n/* it's \"so\" \\ é ∑"),
        }),
    })
}

/// A design that holds every type of record the schema knows, with every value its fixed lists allow, and every type of link
/// between every two types it may join.
fn of_every_type() -> StandInReader {
    const EACH: usize = 12;
    let schema = the_schema();
    let mut d = StandInReader::new();
    let id = |record_type: &str, n: usize| format!("{}:{}", record_type.to_lowercase(), n % EACH);
    for record_type in schema.record_types() {
        for n in 0..EACH {
            let held: BTreeMap<String, Value> = schema
                .record_type(record_type)
                .unwrap()
                .properties
                .iter()
                // Without these a record says it is over, or a statement of an argument: every other one is without.
                .filter(|(name, _)| {
                    !(n % 2 == 0 && ["statement_kind", "valid_to"].contains(&name.as_str()))
                })
                .filter_map(|(name, declared)| {
                    Some((name.clone(), a_value(record_type, name, declared, n)?))
                })
                .collect();
            d = d.with_record(record_type, &id(record_type, n), held.into_iter().collect());
        }
    }
    let mut n = 0;
    for link_type in schema.link_types() {
        let declared = schema.link_type(link_type).unwrap();
        let joins = |ends: &schema::Ends| schema.record_types().filter(|t| ends.accepts(t)).count();
        // A link between two types alone is held often enough that every value it may have meets every other.
        let times = if joins(&declared.from) * joins(&declared.to) < 30 {
            60
        } else {
            3
        };
        for from in schema.record_types().filter(|t| declared.from.accepts(t)) {
            for to in schema.record_types().filter(|t| declared.to.accepts(t)) {
                for _ in 0..times {
                    n += 1;
                    let held = declared.properties.iter().filter_map(|(name, of)| {
                        Some((name.clone(), a_value(link_type, name, of, n)?))
                    });
                    let (from, to) = (id(from, n), id(to, n / 5 + n));
                    // Some parts only use a join: two parts are joined where one offers what another uses.
                    let only_uses = link_type == link::PROVIDES && n % 12 > 7;
                    if from != to && !only_uses {
                        d = d.with_link(link_type, &from, &to, held.collect());
                    }
                }
            }
        }
    }
    d
}

/// Nothing is lost unseen: each record and each link of the design is in the text or is counted in the report, once.
#[test]
fn every_record_and_link_is_in_the_text_or_in_the_report() {
    let d = of_every_type();
    let made = read(&d);
    let schema = the_schema();
    let by_type = |tally: &Tally| {
        let mut of: BTreeMap<String, u64> = BTreeMap::new();
        for row in &tally.left_out {
            *of.entry(row.what.clone()).or_default() += row.count;
            assert!(
                !row.why.is_empty() && !row.first.is_empty() && row.first.len() <= 5,
                "{row:?}"
            );
        }
        of
    };
    use graph::Reader;
    let (records, links) = (&made.report.records, &made.report.links);
    let left = by_type(records);
    let mut written = 0;
    for record_type in schema.record_types() {
        let mut in_text = 0;
        let mut all = 0;
        for r in d.records_of_type(record_type).unwrap() {
            all += 1;
            in_text += u64::from(made.text.contains(&format!("<'{}'>", r.unwrap().id)));
        }
        written += in_text;
        if record_type == record::ARTIFACT {
            // A calculation goes as the reason of its limit, and its file's id is not in the text.
            written += all - left[record_type];
            continue;
        }
        assert_eq!(
            in_text + left.get(record_type).copied().unwrap_or(0),
            all,
            "{record_type}"
        );
    }
    assert_eq!(written, records.written);
    assert_eq!(records.held, d.count_records(None).unwrap());
    assert_eq!(records.written + left.values().sum::<u64>(), records.held);

    let left = by_type(links);
    let held: u64 = schema
        .link_types()
        .map(|t| d.links_of_type(t).unwrap().count() as u64)
        .sum();
    assert_eq!(links.held, held);
    assert_eq!(links.written + left.values().sum::<u64>(), held);
    told_apart(&made.text);
    for n in 0..12 {
        assert!(!made.text.contains(&format!("Somebody {n}")));
    }
    // And each form a link can take is in it, so that the software is shown them all. A check of one thing alone, which
    // is its subject, is in the small design.
    for form in [
        "satisfy ",
        "perform ",
        "allocate ",
        "interface ",
        "first ",
        "objective ",
        "port <",
        "attribute <",
        "#CauseAndEffect",
        "metadata : ModelingMetadata::Issue",
        "dependency 'meets in part",
    ] {
        assert!(
            made.text.lines().any(|l| l.trim().starts_with(form)),
            "no {form}"
        );
    }
    // Every type that can go did go, so that the text the reference software reads holds each.
    let gone: Vec<&str> = schema
        .record_types()
        .filter(|t| {
            !records
                .left_out
                .iter()
                .any(|r| r.what == *t && r.count == 12)
        })
        .collect();
    assert_eq!(gone.len(), 18, "{gone:?}");
}

#[test]
#[ignore = "writes the texts for the standard's own software to read"]
fn written_out() {
    let folder = std::path::PathBuf::from(std::env::var("SAID").expect("SAID names a folder"));
    for (name, design) in [("drone", drone()), ("every-type", of_every_type())] {
        let made = read(&design);
        std::fs::write(folder.join(format!("{name}.sysml")), &made.text).unwrap();
        let report = serde_json::to_string_pretty(&made.report).unwrap();
        std::fs::write(folder.join(format!("{name}.json")), report).unwrap();
    }
}
