//! A handler's answer, or a stage's refusal, made into the protocol's reply or error (detailed
//! design 12, file `reply.rs`, choice P6; interface 10, section 3).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service.rs` (`json_result`, `ok_markdown`,
//! and the error kinds its handlers answer with).

use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;
use tools::answer::{Answer, Reply, structured_only};

/// A handler's answer as the protocol's reply. A reply is data and one sentence of text, or a prose
/// document; a handler's refusal and bad arguments are a protocol error of the kind "bad
/// arguments", and a failure below is one of the kind "internal failure" (interface 10, section 3).
pub(crate) fn from_answer(answer: Answer) -> Result<CallToolResult, ErrorData> {
    match answer {
        Answer::Reply(Reply::Data(map)) => {
            let mut result = CallToolResult::structured(Value::Object(map));
            result.content = vec![ContentBlock::text(structured_only())];
            Ok(result)
        }
        Answer::Reply(Reply::Prose(text)) => {
            Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
        }
        Answer::Refusal(words) | Answer::BadArguments(words) => {
            Err(ErrorData::invalid_params(words, None))
        }
        Answer::BadArgumentsWithData(words, data) => {
            Err(ErrorData::invalid_params(words, Some(data)))
        }
        Answer::Failure(words) => Err(ErrorData::internal_error(words, None)),
    }
}

/// A refusal made before the handler ran: a reply marked as an error, its words whole in the text
/// (interface 10, section 3, the second shape).
pub fn refused_before_running(words: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(words)])
}

/// A tool name the list does not hold, in reflow2's words, as a protocol error. reflow2 points to
/// `find_tools`; while that tool is not served (it comes with build 2 of 8), the served tools are named
/// instead, so the refusal never points to a tool that is not there.
pub(crate) fn unknown_tool(name: &str) -> ErrorData {
    ErrorData::invalid_params(
        format!(
            "tool not found: no tool named `{name}` is served.{}",
            where_to_look()
        ),
        None,
    )
}

/// What a refusal of an unknown tool says to do next.
pub fn where_to_look() -> String {
    if tools::served::find("find_tools").is_some() {
        " find_tools finds a tool from a sentence in your own words.".to_string()
    } else {
        let names: Vec<String> = tools::served::served()
            .iter()
            .map(|t| format!("`{}`", t.entry.name))
            .collect();
        format!(" The tools served here: {}.", names.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn data_goes_in_structured_content_with_the_one_sentence_as_text() {
        let result = from_answer(Answer::data(json!({"node": null}))).unwrap();
        let v = serde_json::to_value(&result).unwrap();
        assert_eq!(v["structuredContent"], json!({"node": null}));
        assert_eq!(v["content"][0]["text"], structured_only());
        assert_eq!(v["isError"], false);
    }

    #[test]
    fn a_refusal_is_a_bad_arguments_error_and_a_failure_an_internal_one() {
        let refused = from_answer(Answer::Refusal("no".into())).unwrap_err();
        assert_eq!(refused.code, rmcp::model::ErrorCode::INVALID_PARAMS);
        let failed = from_answer(Answer::Failure("below".into())).unwrap_err();
        assert_eq!(failed.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
    }

    #[test]
    fn an_unknown_tool_is_refused_in_reflow2s_words() {
        // reflow2 0.105.0, captured over stdio on 2026-12-05: code -32602 and these words, which end
        // "find_tools finds a tool from a sentence in your own words." while that tool is served.
        let e = unknown_tool("no_such_tool");
        assert_eq!(e.code.0, -32602);
        assert_eq!(
            e.message,
            "tool not found: no tool named `no_such_tool` is served. The tools served here: `acknowledge_gaps`, `add_artifact`, `add_capability`, `add_change_event`, `add_component`, `add_constraint`, `add_decision`, `add_epoch`, `add_interface`, `add_release`, `add_requirement`, `add_verification`, `answer_question`, `arrival_delta`, `ask_question`, `authored_by`, `choices_in_doubt`, `close_increment`, `closure_report`, `coverage_report`, `create_edge`, `create_edges`, `create_node`, `create_nodes`, `delete_edge`, `delete_node`, `describe_schema`, `design_identity`, `detect_gaps`, `draw_edges`, `export_graph`, `gap_to_prompt`, `genesis`, `get_instructions`, `get_node`, `get_skill`, `governed_by`, `graph_report`, `import_graph`, `link_artifact`, `loop_status`, `open_questions`, `plan_epoch`, `propagate_from`, `realizes`, `receive_from_design`, `reconcile_artifacts`, `reconcile_verification`, `record_finding`, `release_includes_all`, `repair_report`, `replace_text`, `review_relations`, `scan_nodes`, `search_design`, `send_to_design`, `set_artifact_checksums`, `set_capability_status`, `set_closure_criterion`, `set_decision_status`, `set_interface_spec`, `set_quality_target`, `set_requirement_lineage`, `set_requirement_status`, `set_verification_status`, `snapshot_before_change`, `unclaimed_findings`, `what_next`."
        );
    }

    #[test]
    fn a_refusal_before_running_is_a_reply_marked_as_an_error() {
        let v = serde_json::to_value(refused_before_running("why".into())).unwrap();
        assert_eq!(v["isError"], true);
        assert_eq!(v["content"][0]["text"], "why");
    }
}
