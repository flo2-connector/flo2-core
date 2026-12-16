//! The reply fields flo2-core adds to a tool reflow2 serves, read from the one place they are kept: `added.json`
//! beside this file (interface 10, rule 8 and section 11; detailed design 11, "What flo2-core adds to a reflow2
//! tool"). A test that sets flo2-core's reply of such a tool beside one reflow2 gave passes flo2-core's through
//! [`without_added`] where it masks the design's id, so reflow2's captured answers keep passing as captured and
//! nothing else is set aside. `added_one_place.rs` holds the list.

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
