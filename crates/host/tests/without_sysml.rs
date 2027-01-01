//! flo2-core built without the module `sysml` (docs/modules.md, "sysml"; detailed design 17), through the program's own
//! stages: it works, the export that is its own document is what it was, and the one in SysML is refused in plain words.
//!
//! Run by `cargo test -p host --no-default-features --test without_sysml`; a build with `sysml` has nothing here.
#![cfg(not(feature = "sysml"))]

use serde_json::json;

#[path = "shared/a_greenhouse.rs"]
mod a_greenhouse;
use a_greenhouse::Session;

#[test]
fn the_design_is_exported_and_sysml_is_refused() {
    let made = Session::greenhouse();
    let listed = made.program.list_tools().tools;
    assert!(listed.iter().any(|tool| tool.name == "export_graph"));
    for own in [json!({}), json!({"format": "json"})] {
        assert!(
            made.ok("export_graph", own)
                .to_string()
                .contains("req:warm")
        );
    }
    let words = made
        .call("export_graph", json!({"format": "sysml"}))
        .expect_err("refused");
    assert!(words.contains("built without sysml"), "{words}");
}
