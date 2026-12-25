//! Which parts of the program ask the evaluator, and which may read delivery by the links alone. A reply that comes to rest
//! on the evaluator changes, so each file that asks it is named here; and a reading of delivery that leaves the steps out
//! would contradict every other reply, so the files that may name one are named too.

use std::path::{Path, PathBuf};

/// The files of `checks` outside the unit that ask it, from the crate's `src` folder.
const WHO_ASKS: [&str; 10] = [
    "defects/contradiction.rs",
    "defects/single_point_of_failure.rs",
    "far.rs",
    "gaps/deliveries.rs",
    "gaps/lines_of_reasoning.rs",
    "lib.rs",
    "reports/loop_status/awaiting.rs",
    "reports/reasoning.rs",
    "reports/reasoning_report.rs",
    "reports/reasoning_report/lists.rs",
];

/// The files that name the reading of delivery by the links alone: where it is, the one that adds the steps, and the
/// evaluator's own question.
const WITHOUT_STEPS: [&str; 3] = [
    "gaps/deliveries.rs",
    "gaps/delivery.rs",
    "reasoning/outside.rs",
];

/// The files that keep a result with the view itself. Each of these is read off the design alone; one that rests on the
/// reasoning may rest on what a call read of another design, and is kept through `crate::far`, which keeps it with the call.
const KEEPS_WITH_THE_VIEW: [&str; 4] = [
    "far.rs",
    "gaps/delivery.rs",
    "gaps/stands.rs",
    "reports/behind.rs",
];

fn files_under(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Whether a line of code names the unit or hands delivery an evaluator: a comment does not count, and nor does the
/// line that declares the unit, nor what is named after it: the checks about it, and the report that hands its answers on.
fn names_the_unit(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or("").trim();
    let code = code
        .replace("lines_of_reasoning", "")
        .replace("reports::reasoning", "");
    code != "mod reasoning;"
        && (code.contains("reasoning::")
            || code.contains("::reasoning")
            || code.contains(".standing_with("))
}

#[test]
fn who_asks_the_unit_is_known() {
    let mut asking = files_with(names_the_unit);
    asking.retain(|file| !file.starts_with("reasoning/"));
    assert_eq!(asking, WHO_ASKS);
}

#[test]
fn delivery_without_the_steps_is_asked_by_nothing_that_reports_it() {
    let names_it = |line: &str| {
        line.split("//")
            .next()
            .unwrap_or("")
            .contains("WithoutSteps")
    };
    let mut naming = files_with(names_it);
    naming.retain(|file| !file.starts_with("reasoning/tests/"));
    assert_eq!(naming, WITHOUT_STEPS);
}

#[test]
fn what_may_rest_on_another_design_is_not_kept_with_the_view() {
    let keeps = |line: &str| {
        let code = line.split("//").next().unwrap_or("");
        code.contains("views::kept") || code.contains("views::keep") || code.contains("kept_any")
    };
    let mut keeping = files_with(keeps);
    keeping.retain(|file| !file.starts_with("reasoning/tests/"));
    assert_eq!(keeping, KEEPS_WITH_THE_VIEW);
}

/// The files of the crate with such a line, by their paths from `src`, sorted.
fn files_with(line: impl Fn(&str) -> bool) -> Vec<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    files_under(&src, &mut files);
    assert!(files.len() > 50, "the whole crate is read: {}", files.len());
    let holds = |file: &PathBuf| {
        let text = std::fs::read_to_string(file).unwrap();
        text.lines().any(&line)
    };
    let from_src = |file: PathBuf| file.strip_prefix(&src).unwrap().display().to_string();
    let mut found: Vec<String> = files.into_iter().filter(holds).map(from_src).collect();
    found.sort();
    found
}

#[test]
fn a_use_of_the_unit_is_seen() {
    assert!(names_the_unit("use crate::reasoning::Reasoning;"));
    assert!(names_the_unit("    use crate::reasoning;"));
    assert!(names_the_unit("deliveries.standing_with(id, &mut steps)"));
    assert!(!names_the_unit("//! see `crate::reasoning`"));
    assert!(!names_the_unit("mod reasoning;"));
    assert!(!names_the_unit("use crate::reports::reasoning::Readings;"));
}
