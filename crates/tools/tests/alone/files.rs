//! `export_graph`, `import_graph` and an export another design is read from, over a stand-in for `exchange`: what is asked of
//! it, what a file on disk is written with or refused for, and the reply made of its report.

use std::path::PathBuf;

use exchange::{ImportReport, WouldWrite};
use graph::StopSignal;
use graph::stand_in::StandInReader;
use serde_json::{Value, json};
use tools::answer::Answer;
use tools::exported::{Export, ExportFiles, join};
use tools::served::Files;

use crate::stand_ins::{
    Way, a_document, asked, call, call_by, data, fails, holding, import_comes_to,
};

/// A folder of this test's own, gone when it is let go of.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let at = std::env::temp_dir().join(format!(
            "flo2-core-tools-alone-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&at).unwrap();
        Folder(at)
    }

    fn way(&self, files: Files) -> Way {
        Way {
            files,
            folder: Some(self.0.clone()),
            ..Way::default()
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Which export is asked for: with no times, with them, or with the two reflow2 does not know, which need the others.
#[test]
fn an_export_is_asked_for_with_the_times_the_call_names() {
    let open = holding(StandInReader::new());
    let left_out = "unanswered_in_design";
    for (args, ask) in [
        (json!({}), "export stamps=false"),
        (json!({"stamps": true}), "export stamps=true"),
        (
            json!({"words_and_answer_stamps": true}),
            "export stamps=false",
        ),
        (
            json!({"stamps": true, "words_and_answer_stamps": true}),
            "export_with_words_and_answers",
        ),
    ] {
        let reply = data(call(&open, "export_graph", args));
        assert_eq!(reply["graph_id"], "0123456789abcdef");
        assert_eq!(reply["nodes"][0]["node_id"], "req:a");
        // The one with every time leaves nothing out, so nothing is asked of what it leaves.
        let mut asks = vec![ask];
        if !ask.ends_with("answers") {
            asks.push(left_out);
        }
        assert_eq!(asked(), asks);
    }
    fails("export", "the disk is gone");
    let Answer::Failure(words) = call(&open, "export_graph", json!({})) else {
        panic!("a failure below is one here");
    };
    assert!(words.contains("the disk is gone"), "{words}");
}

/// An export says who wrote each thing last only when the call asks, whatever times it carries.
#[test]
fn an_export_says_who_wrote_each_thing_last_when_the_call_asks() {
    let open = holding(StandInReader::new());
    for times in [
        json!({}),
        json!({"stamps": true, "words_and_answer_stamps": true}),
    ] {
        let ask = |said: Value| {
            let mut args = times.clone();
            args["last_written"] = said;
            data(call(&open, "export_graph", args))
        };
        assert_eq!(
            ask(json!(true))["nodes"][0]["last_written"]["for"],
            "who:mia"
        );
        assert!(asked().contains(&"name_last_writers 0123456789abcdef".to_string()));
        for off in [json!(false), Value::Null] {
            assert!(ask(off)["nodes"][0].get("last_written").is_none());
            assert!(!asked().iter().any(|a| a.starts_with("name_last_writers")));
        }
    }
    fails("name_last_writers", "the disk is gone");
    let Answer::Failure(words) = call(&open, "export_graph", json!({"last_written": true})) else {
        panic!("a failure below is one here");
    };
    assert!(words.contains("the disk is gone"), "{words}");
}

/// An export is written where the session works, once; a file there is replaced only when the call says so, and one that
/// holds what the design does not only when it says that too; one that holds the same is not written at all.
#[test]
fn an_export_is_written_to_a_file_and_never_over_what_it_would_lose() {
    let folder = Folder::new("export");
    let open = holding(StandInReader::new());
    let export = |args: Value| call_by(&open, "export_graph", args, &folder.way(Files::Served));
    let made = data(export(json!({"path": "design.json"})));
    assert_eq!(made["wrote"], "created");
    assert_eq!(made["nodes"], 1);
    let at = folder.0.join("design.json");
    let written = std::fs::read_to_string(&at).unwrap();
    assert_eq!(made["bytes"], written.len());

    let refused = |answer: Answer, says: &str| match answer {
        Answer::BadArguments(words) => assert!(words.contains(says), "{words}"),
        other => panic!("not refused: {other:?}"),
    };
    refused(export(json!({"path": "design.json"})), "already exists");
    let same = data(export(json!({"path": "design.json", "overwrite": true})));
    assert_eq!(same["wrote"], "unchanged");
    assert_eq!(std::fs::read_to_string(&at).unwrap(), written);

    let theirs = a_document("0123456789abcdef", &["req:a", "req:theirs"]);
    std::fs::write(&at, theirs.to_file_text().unwrap()).unwrap();
    let over = json!({"path": "design.json", "overwrite": true});
    refused(export(over), "req:theirs");
    let whatever = json!({"path": "design.json", "overwrite": true, "accept_divergence": true});
    let forced = data(export(whatever));
    assert_eq!(forced["wrote"], "changed");
    assert_eq!(
        forced["prev_content_hash"],
        json!(theirs.compute_content_hash())
    );
    refused(export(json!({"path": "folder/"})), "item layout");
}

/// The design in SysML: the text and its report are the reply, or the text is the file's and the report the reply's.
#[test]
fn an_export_in_sysml_is_the_text_and_what_it_leaves_out() {
    let folder = Folder::new("sysml");
    let open = holding(StandInReader::new());
    let export = |mut args: Value| {
        args["format"] = json!("sysml");
        call_by(&open, "export_graph", args, &folder.way(Files::Served))
    };
    let text = "package 'alone' {\n}\n";
    let reply = data(export(json!({})));
    assert_eq!(reply["sysml"], text);
    assert_eq!(reply["report"]["records"]["held"], 3);
    assert_eq!(
        asked(),
        ["in_sysml alone"],
        "nothing is asked of `exchange`"
    );

    let written = data(export(json!({"path": "design.sysml"})));
    let at = folder.0.join("design.sysml");
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);
    assert_eq!(
        (&written["wrote"], &written["bytes"]),
        (&json!("created"), &json!(text.len()))
    );
    assert_eq!(written["report"], reply["report"]);
    assert!(written.get("sysml").is_none());

    let refused = |answer: Answer, says: &str| match answer {
        Answer::BadArguments(words) => assert!(words.contains(says), "{words}"),
        other => panic!("not refused: {other:?}"),
    };
    refused(export(json!({"path": "design.sysml"})), "already exists");
    let over = |path: &str| json!({"path": path, "overwrite": true});
    assert_eq!(data(export(over("design.sysml")))["wrote"], "unchanged");
    std::fs::write(&at, "package 'earlier' {}").unwrap();
    assert_eq!(data(export(over("design.sysml")))["wrote"], "changed");
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);

    // What belongs to the design's own document is refused with this one, and that document is never replaced by it.
    for of_the_other in [
        "stamps",
        "words_and_answer_stamps",
        "last_written",
        "accept_divergence",
    ] {
        refused(export(json!({of_the_other: true})), of_the_other);
        data(export(json!({of_the_other: false})));
    }
    let own = folder.0.join("design.json");
    let held = a_document("0123456789abcdef", &["req:a"])
        .to_file_text()
        .unwrap();
    std::fs::write(&own, &held).unwrap();
    refused(export(over("design.json")), "a design's own export");
    assert_eq!(std::fs::read_to_string(&own).unwrap(), held);

    let hosted = folder.way(Files::NotServed);
    let sent = json!({"format": "sysml", "path": "design.sysml"});
    refused(
        call_by(&open, "export_graph", sent.clone(), &hosted),
        "a path is not served here",
    );
    let answer = call_by(&open, "export_graph", sent, &folder.way(Files::ReadOnly));
    assert!(matches!(answer, Answer::NotAllowed(_)), "{answer:?}");

    fails("in_sysml", "the disk is gone");
    let Answer::Failure(words) = export(json!({})) else {
        panic!("a failure below is one here");
    };
    assert!(words.contains("the disk is gone"), "{words}");
}

/// Served for others, no path is opened, and nothing is asked of the modules below; for reading only, none is written.
#[test]
fn a_path_is_opened_only_where_files_are_served() {
    let folder = Folder::new("not-served");
    let open = holding(StandInReader::new());
    let hosted = folder.way(Files::NotServed);
    for (tool, args) in [
        ("export_graph", json!({"path": "design.json"})),
        ("import_graph", json!({"path": "design.json"})),
        (
            "external_dependency",
            json!({"id": "dep:b", "name": "B", "source": "s", "version": "1", "design_export": "b.json"}),
        ),
    ] {
        let Answer::BadArguments(words) = call_by(&open, tool, args, &hosted) else {
            panic!("{tool} opened a path");
        };
        assert!(words.starts_with("a path is not served here"), "{words}");
    }
    assert!(
        !asked()
            .iter()
            .any(|a| a.starts_with("import") || a.starts_with("export"))
    );
    let reading = folder.way(Files::ReadOnly);
    let answer = call_by(
        &open,
        "export_graph",
        json!({"path": "design.json"}),
        &reading,
    );
    assert!(matches!(answer, Answer::NotAllowed(_)), "{answer:?}");
    assert!(!folder.0.join("design.json").exists());
}

/// An import is handed the document, what the call asked of it, the values that settle intent, the writer and the stop
/// signal; and its report is the reply, with the unsigned records named.
#[test]
fn an_import_is_asked_as_the_call_says_and_its_report_is_the_reply() {
    let open = holding(StandInReader::new());
    let document = a_document("fedcba9876543210", &["req:a", "req:b"])
        .to_value()
        .unwrap();
    import_comes_to(ImportReport {
        nodes_written: 2,
        settled_without_approver: vec!["req:b".into()],
        ..ImportReport::default()
    });
    let reply = data(call(
        &open,
        "import_graph",
        json!({"document": document, "merge": true}),
    ));
    assert_eq!(reply["nodes_written"], 2);
    assert_eq!(reply["settled_without_approver"]["count"], 1);
    assert_eq!(reply["settled_without_approver"]["nodes"], json!(["req:b"]));
    assert_eq!(
        asked(),
        [
            "import 2 of fedcba9876543210 newer=false merge=true check=false add=false proposals=false stopped=false \
          settling=true by=None wait=10s"
        ]
    );
    for (argument, says) in [
        ("accept_newer", "newer=true"),
        ("add_only", "add=true"),
        ("proposals_only", "proposals=true"),
    ] {
        let _ = call(
            &open,
            "import_graph",
            json!({"document": document, argument: true}),
        );
        let asked = asked();
        assert!(asked[0].contains(says), "{asked:?}");
        assert_eq!(asked[0].matches("=true").count(), 2, "{asked:?}");
    }
    let stopped = Way::default();
    stopped.stop.raise();
    let _ = call_by(
        &open,
        "import_graph",
        json!({"document": document}),
        &stopped,
    );
    assert!(asked()[0].contains("stopped=true"));
}

/// A check says that it is one, and what it would do, under names no real import uses.
#[test]
fn an_import_that_only_checks_says_so_and_counts_what_it_would_write() {
    let open = holding(StandInReader::new());
    let document = a_document("fedcba9876543210", &["req:a"])
        .to_value()
        .unwrap();
    for faults in [vec![], vec!["req:a: it is held already".to_string()]] {
        import_comes_to(ImportReport {
            checked_only: true,
            faults: faults.clone(),
            would_write: Some(WouldWrite { nodes: 1, edges: 0 }),
            ..ImportReport::default()
        });
        let reply = data(call(
            &open,
            "import_graph",
            json!({"document": document, "check_only": true}),
        ));
        assert_eq!(reply["written"], false);
        assert_eq!(reply["would_be_refused"], !faults.is_empty());
        assert_eq!(reply["faults"], json!(faults));
        assert_eq!(reply["would_write"], json!({"nodes": 1, "edges": 0}));
        assert!(reply.get("nodes_written").is_none());
        assert!(asked()[0].contains("check=true"));
    }
}

/// A document comes one way at a time; a file is read where the session works; a refusal is in `exchange`'s words, and a
/// design that is busy is not answered here at all.
#[test]
fn an_import_reads_one_source_and_answers_a_refusal_in_its_words() {
    let folder = Folder::new("import");
    let open = holding(StandInReader::new());
    let here = folder.way(Files::Served);
    let document = a_document("fedcba9876543210", &["req:a"]);
    let both = json!({"document": document.to_value().unwrap(), "path": "design.json"});
    for args in [
        both,
        json!({}),
        json!({"document": {"nodes": 4}}),
        json!({"path": "missing.json"}),
    ] {
        let answer = call_by(&open, "import_graph", args, &here);
        assert!(matches!(answer, Answer::BadArguments(_)), "{answer:?}");
    }
    assert!(asked().is_empty());
    std::fs::write(
        folder.0.join("design.json"),
        document.to_file_text().unwrap(),
    )
    .unwrap();
    let _ = data(call_by(
        &open,
        "import_graph",
        json!({"path": "design.json"}),
        &here,
    ));
    assert!(asked()[0].starts_with("import 1 of fedcba9876543210"));

    fails("import", "it was written by a later version");
    let answer = call_by(&open, "import_graph", json!({"path": "design.json"}), &here);
    let Answer::BadArguments(words) = answer else {
        panic!("{answer:?}");
    };
    assert!(
        words.contains("it was written by a later version"),
        "{words}"
    );
    fails("import", "busy");
    let answer = call_by(&open, "import_graph", json!({"path": "design.json"}), &here);
    assert!(
        matches!(&answer, Answer::Failure(words) if words.starts_with("not begun")),
        "{answer:?}"
    );
}

/// The export of a pinned design, from a file or a folder of files, says what it is, and is put into a design in memory
/// with its index waited for and asked once, so that the first real search reports nothing of its own making.
#[test]
fn an_export_of_another_design_is_put_into_one_of_its_own() {
    let document = a_document("fedcba9876543210", &["req:a", "req:b"]);
    let export = Export::read(&document.to_file_text().unwrap()).unwrap();
    let says = export.says();
    assert_eq!(says.graph_id, "fedcba9876543210");
    assert_eq!(says.content_hash, document.compute_content_hash());
    assert_eq!(says.ids.len(), 2);
    assert!(Export::read("not a document").is_err());

    let open = holding(StandInReader::new());
    export.put_into(&open, StopSignal::default()).unwrap();
    let asks = asked();
    assert!(
        asks[0].starts_with("import 2 of fedcba9876543210 newer=false"),
        "{asks:?}"
    );
    assert!(asks[0].ends_with("wait=0ns"), "{asks:?}");
    assert_eq!(asks[1..], ["wait_confirmed", "search \"new\" None 1"]);
    for step in ["search", "wait_confirmed", "import"] {
        fails(step, "the disk is gone");
        let words = export.put_into(&open, StopSignal::default()).unwrap_err();
        assert!(words.contains("the disk is gone"), "{step}: {words}");
    }

    let mut files = ExportFiles::default();
    files
        .name(br#"{"graph_id": "fedcba9876543210", "schema_version": 1}"#)
        .unwrap();
    for id in ["req:b", "req:a"] {
        let item = json!({"node_type": "Requirement", "node_id": id, "properties": {"name": id}});
        files
            .add(&format!("nodes/{id}.json"), item.to_string().as_bytes())
            .unwrap();
    }
    assert!(files.name(b"nothing").is_err());
    assert!(
        files
            .add("nodes/other.json", b"nothing")
            .unwrap_err()
            .contains("nodes/other.json")
    );
    // Laid out in a folder, the same design says the same.
    assert_eq!(files.together().unwrap().says(), says);
}

/// Two export files joined by their texts: a file new on both sides, what is asked and answered, and what is refused.
#[test]
fn two_export_files_are_joined_by_their_texts() {
    let file = |says: &str| {
        json!({"graph_id": "abcdabcdabcdabcd", "nodes": [
            {"node_type": "Requirement", "node_id": "req:a", "properties": {"name": says}}]})
        .to_string()
    };
    let (ours, theirs) = (file("ours"), file("theirs"));
    let asked = join("", &ours, &theirs, &[]).unwrap();
    assert_eq!((asked.text, asked.conflicts.len()), (None, 1));
    let id = asked.conflicts[0].0.clone();
    let answered = |side: &str| join("", &ours, &theirs, &[(id.clone(), side.to_string())]);
    assert!(
        answered("theirs")
            .unwrap()
            .text
            .unwrap()
            .contains("\"theirs\"")
    );
    assert!(
        answered("mine")
            .unwrap_err()
            .contains("base, ours or theirs")
    );
    let twice = [(id.clone(), "ours".to_string()), (id, "theirs".to_string())];
    assert!(
        join("", &ours, &theirs, &twice)
            .unwrap_err()
            .contains("twice")
    );
    assert!(
        join("", &ours, "<<<<<<<", &[])
            .unwrap_err()
            .starts_with("theirs is not")
    );

    let spoilt = ours.replacen('{', "{\"content_hash\": \"sha256:0\",", 1);
    let said = join(&ours, &spoilt, &ours, &[]).unwrap();
    assert!(said.text.is_some());
    assert!(said.notes[0].starts_with("ours does not match its own content_hash"));
}
