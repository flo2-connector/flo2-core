//! The reply fields flo2-core adds to a tool reflow2 serves, read from the one place they are kept: `added.json`
//! beside this file (interface 10, rule 8 and section 11; detailed design 11, "What flo2-core adds to a reflow2
//! tool"). A test that sets flo2-core's reply of such a tool beside one reflow2 gave passes flo2-core's through
//! [`without_added`] where it masks the design's id, so reflow2's captured answers keep passing as captured and
//! nothing else is set aside. `added_one_place.rs` holds the list.
//!
//! The file's second list, `on_every_write`, holds the fields `callpath` puts on every write's reply in a stage of
//! its own. The tests here call each handler as the call path calls it and not through it, so no reply they compare
//! holds such a field, and [`without_added`] takes none off; `added_one_place.rs` holds that list too, and `host`'s
//! tests and the comparison script that starts the program read it from the same file.
//!
//! The argument flo2-core adds to every tool that writes shows in one place of reflow2's words: the refusal of an
//! argument a tool does not take lists every argument it does take. `with_what_every_write_takes`, in `replay.rs`
//! beside this file, says reflow2's refusal as flo2-core says it, from the code's own list of what is added, and
//! every test that sets such a refusal beside reflow2's passes reflow2's words through it.

use std::sync::LazyLock;

use serde_json::Value;

const KEPT: &str = include_str!("added.json");

static FIELDS: LazyLock<Vec<(String, String, String)>> = LazyLock::new(|| {
    let doc: Value = serde_json::from_str(KEPT).expect("added.json is JSON");
    doc["fields"]
        .as_array()
        .expect("added.json holds `fields`")
        .iter()
        .map(|row| {
            let text = |field: &str| -> String {
                row[field]
                    .as_str()
                    .unwrap_or_else(|| panic!("a row of added.json has no `{field}`"))
                    .to_string()
            };
            (text("tool"), text("field"), text("why"))
        })
        .collect()
});

/// Every row of the file: a tool, a top field of its reply that flo2-core adds, and why.
pub fn added_fields() -> &'static [(String, String, String)] {
    &FIELDS
}

/// Every row of the file's second list: a top field that is on every write's reply, and why. It names no tool.
// Read by `added_one_place.rs` alone of the tests that share this file.
#[allow(dead_code)]
pub fn added_on_every_write() -> Vec<(String, String)> {
    let doc: Value = serde_json::from_str(KEPT).expect("added.json is JSON");
    doc["on_every_write"]
        .as_array()
        .expect("added.json holds `on_every_write`")
        .iter()
        .map(|row| {
            let text = |field: &str| -> String {
                row[field]
                    .as_str()
                    .unwrap_or_else(|| panic!("a row of `on_every_write` has no `{field}`"))
                    .to_string()
            };
            assert_eq!(
                row.as_object().map(serde_json::Map::len),
                Some(2),
                "a row of `on_every_write` is a field and why, and names no tool"
            );
            (text("field"), text("why"))
        })
        .collect()
}

/// flo2-core's reply of `tool` with the fields flo2-core adds to that tool's reply taken off: what is left is what
/// reflow2 answers. Only that tool's replies are touched, and only at the top.
pub fn without_added(tool: &str, mut reply: Value) -> Value {
    if let Some(top) = reply.as_object_mut() {
        for (_, field, _) in added_fields().iter().filter(|(of, _, _)| of == tool) {
            top.remove(field);
        }
    }
    reply
}
