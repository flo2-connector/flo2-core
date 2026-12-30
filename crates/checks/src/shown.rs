//! What a record is called where it is named in a list: its name, cut at a word when it is long. Said once, for every
//! report that names records and for whoever hands `checks` the increments it shows. `cut_name` is reflow2 0.105.0's
//! (`open_increments.rs`).

use graph::Record;

use crate::gaps::common::text;

const NAME_CHARS: usize = 76;

/// A long name cut at a space past its middle; none when it is short enough as it is.
pub fn cut_name(name: &str) -> Option<String> {
    if name.chars().count() <= NAME_CHARS {
        return None;
    }
    let head: String = name.chars().take(NAME_CHARS).collect();
    let kept = match head.rfind(char::is_whitespace) {
        Some(at) if at > NAME_CHARS / 2 => head[..at].trim_end(),
        _ => head.as_str(),
    };
    Some(format!("{kept}…"))
}

/// A record's name as an item is shown: its `name`, or for a question its `question`, the first that is not blank,
/// cut as `loop_status` cuts an open increment's name; and whether it was cut. None when the record holds neither,
/// or only blank ones. Said once, for what is next in the current increment, for what is accepted and scheduled
/// for nothing, and for a function a write left built with no requirement behind it (`reports/functions.rs`).
pub fn name_as_shown(record: &Record) -> (Option<String>, bool) {
    let called = ["name", "question"]
        .into_iter()
        .filter_map(|property| text(&record.properties, property))
        .find(|said| !said.trim().is_empty());
    let cut = called.and_then(cut_name);
    let name_cut = cut.is_some();
    (cut.or_else(|| called.map(str::to_string)), name_cut)
}

#[cfg(test)]
mod tests {
    use super::cut_name;

    #[test]
    fn a_long_name_is_cut_at_a_space_past_its_middle() {
        assert_eq!(cut_name("short"), None);
        let long = "word ".repeat(30);
        let cut = cut_name(&long).expect("cut");
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= 77);
    }
}
