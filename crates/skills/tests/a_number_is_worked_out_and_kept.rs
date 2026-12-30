//! A guide that can meet a number sends it to a calculator, or is listed here with why it does not.
//!
//! The cause this is here for (2026-12-30, on a design of a glider): the brainstorm guide asked for a calculation's
//! record only when something is decided, so ideas were compared on numbers whose calculation nothing kept, and the
//! person had to say so. Each guide is written alone, and flo2's check of the same rule reads only its own guides.

/// The guides that name no calculator, each with why.
const NAMES_NONE: &[(&str, &str)] = &[
    (
        "adopt",
        "records what is there already; what it works out is counts the tools give",
    ),
    (
        "build-gate",
        "runs a check of the design; its numbers are the tools' own",
    ),
    (
        "design-an-argument",
        "weighs claims; a claim that is a calculation is handed to design-a-proof or design-a-phenomenon",
    ),
    (
        "genesis",
        "takes a brief down as intent; a number to work out is met in brainstorm, capture-intent or detect-and-ask",
    ),
    ("hub", "says which design a record goes to"),
    ("jot", "notes one sentence and asks nothing"),
    ("link-artifacts", "registers files"),
    ("optimize", "its numbers are measured, not worked out"),
    ("plan-increments", "puts work in order"),
    ("where-am-i", "reads back what the tools count"),
    ("where-does-it-go", "finds a place for a change"),
];

/// `text` on one line, each run of spaces and line ends one space.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn each_guide_names_a_calculator_or_is_listed_with_why_not() {
    for name in skills::NAMES {
        let body = skills::find(name).expect("a named skill is served").body;
        let names_one = body.to_lowercase().contains("calculat");
        let listed = NAMES_NONE.iter().any(|(n, _)| *n == name);
        assert!(
            names_one != listed,
            "{name}: names a calculator: {names_one}; listed as naming none: {listed}. Say in the guide where a \
             number is worked out and its record kept, or list it here with why it meets none"
        );
    }
    for (name, _) in NAMES_NONE {
        assert!(skills::NAMES.contains(name), "{name} is no guide");
    }
}

#[test]
fn brainstorm_asks_for_the_calculation_when_the_question_comes_up_and_to_keep_it() {
    let body = skills::find("brainstorm")
        .expect("brainstorm is served")
        .body;
    let thinking = body
        .split("\n## ")
        .find(|s| s.starts_with("2. What not to do while the thinking is still happening"))
        .map(on_one_line)
        .expect("the section on what to do while the thinking goes on");
    for words in [
        "Do not work a number out in your head",
        "when the question comes up",
        "its kept record, drawn `documents` to the idea",
        "With no calculator, write the arithmetic out",
    ] {
        assert!(
            thinking.contains(words),
            "the section does not say: {words}"
        );
    }
}
