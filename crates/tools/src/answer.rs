//! What a handler returns (interface 7, section 3; detailed design 11, file `answer.rs`).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service.rs` (`ok_json`, `envelope`,
//! `json_result`, `STRUCTURED_ONLY`). These are `tools`' own types: `callpath` turns them into the
//! protocol's (choice L7, P6), so nothing here names the protocol's SDK.

use serde_json::{Map, Value, json};

pub mod budget;

/// The one sentence of text every reply carries beside its data, for a client that shows only text
/// (interface 10, section 9: one shape for every client).
///
/// reflow2 0.105.0's sentence (`STRUCTURED_ONLY`) also names `list_skills`, which is not one of the
/// 74, and tells the reader to start the server with `--content-policy duplicate`, a flag that
/// shapes replies by client and is not carried. Both parts are taken out here, and every other word
/// is reflow2's (interface 10, section 8; confirmed on the owner's word of 2026-12-15).
///
/// The sentence also names four kept tools: three that return a prose document, and `loop_status`. Each is
/// named only once it is served, because a reply never points to a tool that is not served (interface 10,
/// rule 7); with all four served it is the sentence above, word for word.
pub fn structured_only() -> &'static str {
    static SENTENCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SENTENCE.get_or_init(|| sentence(crate::writers::is_served))
}

/// The sentence, naming only the tools `served` says are served.
fn sentence(served: impl Fn(&str) -> bool) -> String {
    let prose: Vec<&str> = [
        ("graph_report", "`graph_report` with `format` `markdown`"),
        ("get_instructions", "`get_instructions`"),
        ("get_skill", "`get_skill`"),
    ]
    .into_iter()
    .filter(|(tool, _)| served(tool))
    .map(|(_, named)| named)
    .collect();
    let prose = if prose.is_empty() {
        String::new()
    } else {
        format!(
            "the PROSE tools return their whole document in this field ({}), and ",
            prose.join(", ")
        )
    };
    let before_you_finish = if served("loop_status") {
        ", or `loop_status` before you finish"
    } else {
        ""
    };
    format!(
        "This reply's payload is in `structuredContent`. It is not duplicated here because sending every reply \
         twice was the difference between an answer a client could read and one it refused outright. IF THIS \
         SENTENCE IS ALL YOU CAN SEE, your harness forwards only `content` and you cannot change that from where \
         you are standing — so do this instead: {prose}REFUSALS arrive here in full, so a rejected call still \
         tells you why; for anything else, call `export_graph` with a `path` and read the file you just wrote. \
         Then tell whoever runs this server, because that file is a post-hoc check and not a read: it cannot \
         replace `search_design` before you create a node{before_you_finish}."
    )
}

/// A handler's answer (interface 7, section 3).
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// The content: `callpath` commits the batch, if there is one.
    Reply(Reply),
    /// The call was understood and is not done, in the tool's own words. The batch is discarded.
    Refusal(String),
    /// The arguments passed the check and still make no sense together. The batch is discarded.
    BadArguments(String),
    /// Bad arguments, with data beside the words that a client can branch on without reading them, as reflow2's
    /// refusal carries it (`gap_to_prompt`'s `reason: gap_closed`). The batch is discarded.
    BadArgumentsWithData(String, Value),
    /// The program was started so that this is never done, whatever the arguments: a request it does not take, as the
    /// call path refuses a write there. The batch is discarded.
    NotAllowed(String),
    /// Something below failed. The batch is discarded.
    Failure(String),
}

/// A reply: the data, its text, and what is beside it.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    /// Data, always one object (a list as a count and its items, one value under one name).
    Data(Map<String, Value>),
    /// A prose document: text only, no data (reflow2's `ok_markdown`).
    Prose(String),
}

impl Answer {
    /// A reply of data, put in reflow2's envelope.
    pub fn data(value: Value) -> Self {
        match envelope(value) {
            Value::Object(map) => Answer::Reply(Reply::Data(map)),
            // `envelope` always answers an object.
            other => Answer::Reply(Reply::Data(Map::from_iter([("value".to_string(), other)]))),
        }
    }

    /// A reply of data whose list or object is empty carries `empty_because` (reflow2's
    /// `ok_json_or_why`).
    pub(crate) fn data_or_why(value: Value, because: &str) -> Self {
        match Self::data(value) {
            Answer::Reply(Reply::Data(mut map)) => {
                let empty = match (map.get("items"), map.get("count")) {
                    (Some(Value::Array(items)), Some(_)) => items.is_empty(),
                    _ => map.is_empty(),
                };
                if empty {
                    map.insert("empty_because".into(), Value::String(because.to_string()));
                }
                Answer::Reply(Reply::Data(map))
            }
            other => other,
        }
    }

    /// Whether `callpath` commits the batch after this answer.
    pub fn commits(&self) -> bool {
        matches!(self, Answer::Reply(_))
    }
}

/// reflow2's envelope: a list becomes `{count, items}`, a value that is not an object becomes
/// `{value}`, an object stays as it is.
pub(crate) fn envelope(v: Value) -> Value {
    if let Value::Array(items) = v {
        let count = items.len();
        json!({ "count": count, "items": items })
    } else if !v.is_object() {
        json!({ "value": v })
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_becomes_a_count_and_its_items_and_a_value_goes_under_one_name() {
        assert_eq!(
            envelope(json!([1, 2])),
            json!({"count": 2, "items": [1, 2]})
        );
        assert_eq!(envelope(json!("x")), json!({"value": "x"}));
        assert_eq!(envelope(json!({"node": null})), json!({"node": null}));
    }

    #[test]
    fn only_a_reply_commits() {
        assert!(Answer::data(json!({})).commits());
        assert!(!Answer::Refusal("no".into()).commits());
        assert!(!Answer::BadArguments("no".into()).commits());
        assert!(!Answer::Failure("no".into()).commits());
    }

    /// reflow2 0.105.0's sentence, less the two parts taken out (see `structured_only`).
    const REFLOW2_LESS_TWO_PARTS: &str = "This reply's payload is in `structuredContent`. \
         It is not duplicated here because sending every reply twice was the difference between an \
         answer a client could read and one it refused outright. IF THIS SENTENCE IS ALL YOU CAN SEE, \
         your harness forwards only `content` and you cannot change that from where you are standing — \
         so do this instead: the PROSE tools return their whole document in this field (`graph_report` \
         with `format` `markdown`, `get_instructions`, `get_skill`), and REFUSALS arrive here in full, so \
         a rejected call still tells you why; for anything else, call `export_graph` with a `path` and \
         read the file you just wrote. Then tell whoever runs this server, because that file is a \
         post-hoc check and not a read: it cannot replace `search_design` before you create a node, or \
         `loop_status` before you finish.";

    #[test]
    fn the_sentence_names_only_kept_tools_and_of_them_only_the_served() {
        assert_eq!(sentence(|_| true), REFLOW2_LESS_TWO_PARTS);
        let kept: std::collections::BTreeSet<&str> = crate::list::captured()
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        let named: Vec<&str> = REFLOW2_LESS_TWO_PARTS
            .split('`')
            .skip(1)
            .step_by(2)
            .collect();
        for name in named {
            if name.chars().all(|c| c.is_ascii_lowercase() || c == '_') && name.contains('_') {
                assert!(kept.contains(name), "`{name}` is not one of the 74");
            }
        }
        assert!(crate::writers::names_only_served(structured_only()));
        assert_eq!(
            sentence(|tool| tool != "loop_status" && tool != "get_instructions"),
            REFLOW2_LESS_TWO_PARTS
                .replace(", `get_instructions`", "")
                .replace(", or `loop_status` before you finish", "")
        );
        assert!(
            sentence(|_| false).contains(
                "so do this instead: REFUSALS arrive here in full, so a rejected call still tells you why;"
            )
        );
    }
}
