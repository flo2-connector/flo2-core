//! reflow2's words that flo2-core says otherwise, read from the one place they are kept: `said_otherwise.json`
//! beside this file. The tests that compare flo2-core's answers with reflow2's captured ones read them here, and the
//! scripts that compare the two on any export (`tools/compare-*.py`) read the same file, so the two cannot come to
//! hold different lists. `said_otherwise_one_place.rs` holds that no script keeps words of its own.

use std::collections::BTreeMap;
use std::sync::LazyLock;

const KEPT: &str = include_str!("said_otherwise.json");

type Pairs = Vec<(&'static str, &'static str)>;

static LISTS: LazyLock<BTreeMap<String, Pairs>> = LazyLock::new(|| {
    let doc: serde_json::Value = serde_json::from_str(KEPT).expect("said_otherwise.json is JSON");
    let text = |pair: &serde_json::Value, field: &str| -> &'static str {
        let s = pair[field]
            .as_str()
            .unwrap_or_else(|| panic!("a pair of said_otherwise.json has no `{field}`"));
        Box::leak(s.to_string().into_boxed_str())
    };
    doc["lists"]
        .as_object()
        .expect("said_otherwise.json holds `lists`")
        .iter()
        .map(|(name, list)| {
            let pairs = list["pairs"]
                .as_array()
                .unwrap_or_else(|| panic!("the list `{name}` holds no `pairs`"))
                .iter()
                .map(|pair| (text(pair, "theirs"), text(pair, "ours")))
                .collect();
            (name.clone(), pairs)
        })
        .collect()
});

/// The pairs of one list of `said_otherwise.json`, in its order: reflow2's words, and flo2-core's.
pub fn said_otherwise(list: &str) -> &'static [(&'static str, &'static str)] {
    LISTS
        .get(list)
        .unwrap_or_else(|| panic!("said_otherwise.json holds no list `{list}`"))
}

/// The name of every list the file holds.
pub fn lists() -> Vec<&'static str> {
    LISTS.keys().map(String::as_str).collect()
}
