//! A text that asks for a report on flo2-core says where it goes.
//!
//! The cause this is here for (F-004, 2026-12-29): when the texts were brought over from reflow2, the pointer to its
//! report-friction skill was removed, since flo2-core does not serve it, and the request around it was kept. The
//! check that no text names a tool or skill that is not served was content, and an agent was asked to report and told
//! nowhere to. So here each paragraph that calls something worth reporting is held to saying where, and the section
//! the others point to is held to naming a place that needs nothing but a shell and a person.

/// The heading of the section that says where a report goes.
const SECTION: &str = "If flo2-core gets in your way, say so";

/// Every text served: its name and its words.
fn texts() -> Vec<(&'static str, &'static str)> {
    let mut all = vec![
        ("the opening instructions", skills::INSTRUCTIONS),
        ("the pointer", skills::POINTER),
    ];
    all.extend(
        skills::NAMES
            .iter()
            .filter_map(|n| skills::find(n).map(|s| (*n, s.body))),
    );
    all
}

/// `text` on one line, each run of spaces and line ends one space.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The paragraphs of `text` that call something worth reporting and do not say where.
fn asks_and_names_nowhere(text: &str) -> Vec<String> {
    let blocks: Vec<String> = text.split("\n\n").map(on_one_line).collect();
    blocks
        .iter()
        .enumerate()
        .filter(|(at, block)| {
            let next = blocks.get(at + 1).map_or("", String::as_str);
            block.contains("worth reporting")
                && !block.contains(SECTION)
                && !block.contains("goes to the same place")
                && !next.starts_with("**Where it goes**")
        })
        .map(|(_, block)| block.clone())
        .collect()
}

#[test]
fn each_text_that_asks_for_a_report_says_where_it_goes() {
    let mut asked = 0;
    for (name, text) in texts() {
        asked += on_one_line(text).matches("worth reporting").count();
        assert_eq!(
            asks_and_names_nowhere(text),
            Vec::<String>::new(),
            "{name} asks for a report and names nowhere to send it"
        );
    }
    assert!(asked > 0, "no text asks for a report, so nothing was held");
}

#[test]
fn a_text_that_asks_and_names_nowhere_is_found() {
    let as_it_was = "Something fought you: that is worth\nreporting, and you are the only one who saw it.\n\nThis is \
                     about flo2-core.";
    assert_eq!(asks_and_names_nowhere(as_it_was).len(), 1);
}

#[test]
fn the_section_names_a_place_and_sends_nothing_unasked() {
    let sections = skills::sections();
    let section = sections
        .iter()
        .find(|s| s.title == SECTION)
        .expect("the section is served");
    let words = on_one_line(&section.body);
    for said in [
        "The place this project names for it",
        "<https://github.com/flo2-connector/flo2-core/issues>",
        "send nothing before they have read it and said yes",
        "Leave out what the design says, its ids, and the names of people, places and machines",
    ] {
        assert!(words.contains(said), "the section does not say: {said}");
    }
}
