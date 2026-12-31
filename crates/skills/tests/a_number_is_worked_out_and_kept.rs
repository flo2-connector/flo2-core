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
        "work it out in the call that saves it: `add_decision` with `calculations`",
        "register the record it gives (`add_artifact`) and draw it `documents` to the idea",
        "With neither, write the arithmetic out",
    ] {
        assert!(
            thinking.contains(words),
            "the section does not say: {words}"
        );
    }
}

/// The calculator is inside since 2026-12-31: a guide that names a helper says before it that the number is worked out in the
/// call that saves it, and that the helper is for what flo2-core refuses.
#[test]
fn a_helper_is_named_only_for_what_is_refused_in_the_call_that_saves() {
    // That section says what another program's own records hold, not where to work a number out.
    let section = |name: &str, body: &str| match name {
        "design-a-proof" => body
            .split_once("## 4a. A statistical test")
            .map(|(before, _)| before.to_string())
            .expect("design-a-proof has its section on a statistical test"),
        _ => body.to_string(),
    };
    let mut named = 0;
    for name in skills::NAMES {
        let body = skills::find(name).expect("a named skill is served").body;
        let body = on_one_line(&section(name, body));
        let mut from = 0;
        while let Some(at) = body[from..].find("calculator helper") {
            let at = from + at;
            let start = (0..=at.saturating_sub(700))
                .rev()
                .find(|&i| body.is_char_boundary(i))
                .unwrap_or(0);
            let before = &body[start..at];
            assert!(
                before.contains("in the call that saves") || before.contains("in that same call"),
                "{name} sends a number to a helper without saying first that it is worked out where it is saved: \
                 …{before}"
            );
            assert!(
                before.contains("refuses"),
                "{name} does not say that the helper is for what is refused: …{before}"
            );
            named += 1;
            from = at + 1;
        }
    }
    assert!(named >= 7, "{named} places name a calculator helper");
}
