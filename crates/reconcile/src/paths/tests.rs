//! What the design claims of a list of paths, on `reconcile` alone (interface 17, section 11, the first list): a
//! stand-in of two lists is the design. No store is opened.

use super::*;
use crate::stand_in::{Fault, TYPES, TwoLists};

fn seen(path: &str, mass: u64) -> ObservedPath {
    ObservedPath {
        path: path.into(),
        mass,
    }
}

fn design() -> TwoLists {
    TwoLists::default()
        .with("Artifact", "art:a", &[("location", "src/a.rs")])
        .with("Artifact", "art:dotted", &[("location", "./src/dotted.rs")])
        .with(
            "Artifact",
            "art:vendor",
            &[("location", "vendor/"), ("granularity", "opaque")],
        )
        .with(
            "Artifact",
            "art:docs",
            &[("location", "docs"), ("granularity", "pending_expansion")],
        )
        .with(
            "Artifact",
            "art:archive",
            &[("location", "archive"), ("granularity", "opaque")],
        )
        .with("Artifact", "art:reco", &[("location", "archive/reco.py")])
        .with("Artifact", "art:foo", &[("location", "src/foo")])
        .with("Artifact", "art:twin-1", &[("location", "src/twin.rs")])
        .with("Artifact", "art:twin-2", &[("location", "src/twin.rs")])
        .with_record("Artifact", "art:nowhere")
        .with("Artifact", "art:empty", &[("location", "")])
        .with(
            "Artifact",
            "art:atomic",
            &[("location", "src/atomic.rs"), ("granularity", "atomic")],
        )
        .with("Artifact", "art:unswept", &[("location", "gone/file.rs")])
        .with(
            "Artifact",
            "art:deep",
            &[("location", "crates/core/src/lib.rs")],
        )
        .with("Requirement", "req:a", &[("location", "tools")])
}

fn compared(observed: &[ObservedPath], exclusions: &[&str]) -> PathsCompared {
    let exclusions: Vec<String> = exclusions.iter().map(|e| (*e).to_string()).collect();
    compare_paths(&design(), &TYPES, observed, &exclusions, None).unwrap()
}

fn regions(got: &PathsCompared) -> Vec<(&str, usize, u64)> {
    got.unclaimed_regions
        .iter()
        .map(|r| (r.path.as_str(), r.paths, r.mass))
        .collect()
}

#[test]
fn a_path_is_claimed_by_the_file_at_it_or_by_a_folder_above_it_and_not_by_a_longer_name() {
    let got = compared(
        &[
            seen("src/a.rs", 100),
            seen("./src/a.rs", 1),
            seen("src/dotted.rs", 20),
            seen("vendor/lib/a.c", 1000),
            seen("vendor", 1),
            seen("vendored/x.c", 3),
            seen("docs\\guide\\one.md", 10),
            seen("src/foo/inner.rs", 7),
            seen("src/foobar.rs", 8),
            seen("src/foo/", 9),
        ],
        &[],
    );
    assert_eq!((got.observed, got.claimed, got.unclaimed), (10, 8, 2));
    assert_eq!((got.claimed_mass, got.unclaimed_mass), (1148, 11));
    assert_eq!(
        regions(&got),
        [("src/foobar.rs", 1, 8), ("vendored", 1, 3)],
        "`src/foo` does not claim `src/foobar.rs`, and `vendor` does not claim `vendored`"
    );
}

#[test]
fn unclaimed_paths_roll_up_to_the_shallowest_folder_with_nothing_claimed_under_it() {
    let got = compared(
        &[
            seen("crates/core/src/lib.rs", 11),
            seen("crates/core/src/other.rs", 12),
            seen("crates/core/tests/t.rs", 13),
            seen("crates/cli/src/main.rs", 14),
            seen("crates/cli/src/args.rs", 15),
            seen("crates/cli/Cargo.toml", 1),
            seen("tools/a.py", 50),
            seen("tools/b.py", 60),
            seen("tools/c.py", 70),
            seen("tools/d.py", 80),
            seen("tools/sub/e.py", 90),
            seen("README.md", 30),
        ],
        &[],
    );
    assert_eq!(
        regions(&got),
        [
            ("tools", 5, 350),
            ("crates/cli", 3, 30),
            ("README.md", 1, 30),
            ("crates/core/tests", 1, 13),
            ("crates/core/src/other.rs", 1, 12),
        ],
        "a folder with nothing claimed under it is one region; beside a claimed file a path stands alone; a \
         record of another type claims nothing"
    );
    assert_eq!(
        got.unclaimed_regions[0].examples,
        ["tools/a.py", "tools/b.py", "tools/c.py"],
        "at most three examples, the first seen"
    );
}

#[test]
fn the_regions_come_largest_first_then_by_the_number_of_paths_then_by_path() {
    let sweep = [
        seen("b/1", 5),
        seen("a/1", 5),
        seen("c/1", 2),
        seen("c/2", 3),
        seen("d/1", 5),
        seen("d/2", 0),
        seen("e", 5),
        seen("small/x", 1),
        seen("big/x", 9),
    ];
    let got = compared(&sweep, &[]);
    let order: Vec<&str> = got
        .unclaimed_regions
        .iter()
        .map(|r| r.path.as_str())
        .collect();
    assert_eq!(order, ["big", "c", "d", "a", "b", "e", "small"]);
    let mut reversed = sweep.to_vec();
    reversed.reverse();
    let again = compared(&reversed, &[]);
    let order_again: Vec<&str> = again
        .unclaimed_regions
        .iter()
        .map(|r| r.path.as_str())
        .collect();
    assert_eq!(
        order, order_again,
        "the same regions in the same order, whatever order the sweep came in"
    );
}

#[test]
fn a_path_under_two_registered_locations_is_counted_once_and_neither_is_named_as_not_swept() {
    let got = compared(&[seen("archive/reco.py", 40), seen("src/twin.rs", 2)], &[]);
    assert_eq!((got.claimed, got.claimed_mass), (2, 42));
    assert_eq!(
        got.unobserved_locations,
        [
            "crates/core/src/lib.rs",
            "docs",
            "gone/file.rs",
            "src/a.rs",
            "src/atomic.rs",
            "src/dotted.rs",
            "src/foo",
            "vendor",
        ],
        "sorted, each once, in the one form; `archive`, `archive/reco.py` and `src/twin.rs` were swept; a file \
         that says no location, or an empty one, claims nothing and is not named"
    );
}

#[test]
fn an_excluded_path_is_named_with_the_exclusion_that_left_it_out_and_counted_nowhere_else() {
    let got = compared(
        &[
            seen("target/debug/x", 99_999),
            seen("target", 1),
            seen("targets/x", 7),
            seen("node_modules/p/i.js", 77),
            seen("vendor/lib/a.c", 1000),
            seen("src/a.rs", 100),
            seen("src/b.rs", 5),
        ],
        &[
            "./target/",
            "node_modules",
            "vendor",
            "src/a.rs",
            "target/debug",
        ],
    );
    let excluded: Vec<(&str, &str)> = got
        .excluded
        .iter()
        .map(|e| (e.path.as_str(), e.excluded_by.as_str()))
        .collect();
    assert_eq!(
        excluded,
        [
            ("target/debug/x", "target"),
            ("target", "target"),
            ("node_modules/p/i.js", "node_modules"),
            ("vendor/lib/a.c", "vendor"),
            ("src/a.rs", "src/a.rs"),
        ],
        "in the order seen, by the first exclusion that matches, each in its one form"
    );
    assert_eq!((got.observed, got.claimed, got.unclaimed), (2, 0, 2));
    assert_eq!(
        regions(&got),
        [("targets", 1, 7), ("src", 1, 5)],
        "nothing claimed is left under `src`"
    );
    assert!(
        got.unobserved_locations.contains(&"vendor".to_string())
            && got.unobserved_locations.contains(&"src/a.rs".to_string()),
        "an excluded path is not a path the sweep reported"
    );
}

#[test]
fn the_files_that_stand_for_a_folder_are_named_by_what_they_say_of_themselves() {
    let exclusions: Vec<String> = Vec::new();
    let got = compare_paths(&design(), &TYPES, &[], &exclusions, Some("2026-12-15")).unwrap();
    assert_eq!(got.pending_expansion, ["art:docs"]);
    assert_eq!(
        got.opaque_claims,
        ["art:archive", "art:vendor"],
        "in id order"
    );
    assert_eq!(got.swept_at.as_deref(), Some("2026-12-15"));
    assert_eq!((got.observed, got.claimed, got.unclaimed), (0, 0, 0));
    assert_eq!(
        got.unobserved_locations.len(),
        11,
        "an empty sweep reported none of them"
    );
    assert_eq!(
        compared(&[], &[]).swept_at,
        None,
        "an undated sweep is reported undated"
    );
}

#[test]
fn it_makes_one_read_whatever_the_size_of_the_sweep_or_of_the_design() {
    let exclusions = vec!["target".to_string()];
    for others in [1_000usize, 10_000] {
        let mut d = design();
        for n in 0..others {
            d = d.with_record("Requirement", &format!("req:{n:05}"));
        }
        let sweep: Vec<ObservedPath> = (0..others)
            .map(|n| seen(&format!("src/gen/{n}.rs"), 1))
            .collect();
        let got = compare_paths(&d, &TYPES, &sweep, &exclusions, None).unwrap();
        assert_eq!(got.unclaimed, others);
        let asked = d.asked();
        assert_eq!(
            (asked.records_of_type, asked.total()),
            (1, 1),
            "every registered file, read once"
        );
    }
}

#[test]
fn a_view_made_to_stop_or_to_fail_ends_it_with_no_answer() {
    let exclusions: Vec<String> = Vec::new();
    let stopped = compare_paths(
        &design().failing_at(1, Fault::Stopped),
        &TYPES,
        &[seen("a", 1)],
        &exclusions,
        None,
    );
    assert!(matches!(stopped, Err(Failed::Stopped)));
    let failed = compare_paths(
        &design().failing_at(1, Fault::Storage),
        &TYPES,
        &[seen("a", 1)],
        &exclusions,
        None,
    );
    assert!(matches!(
        &failed,
        Err(Failed::Storage(graph::GraphError::Storage(words))) if words == "the disk is gone"
    ));
}

#[test]
fn the_answer_serialises_under_reflow2s_field_names() {
    let got = compared(
        &[seen("src/a.rs", 3), seen("x/y", 4), seen("target/z", 5)],
        &["target"],
    );
    assert_eq!(
        serde_json::to_value(&got).unwrap(),
        serde_json::json!({
            "observed": 2,
            "claimed": 1,
            "unclaimed": 1,
            "claimed_mass": 3,
            "unclaimed_mass": 4,
            "unclaimed_regions": [{"path": "x", "paths": 1, "mass": 4, "examples": ["x/y"]}],
            "excluded": [{"path": "target/z", "excluded_by": "target"}],
            "unobserved_locations": [
                "archive", "archive/reco.py", "crates/core/src/lib.rs", "docs", "gone/file.rs", "src/atomic.rs",
                "src/dotted.rs", "src/foo", "src/twin.rs", "vendor",
            ],
            "swept_at": null,
            "pending_expansion": ["art:docs"],
            "opaque_claims": ["art:archive", "art:vendor"],
        })
    );
}
