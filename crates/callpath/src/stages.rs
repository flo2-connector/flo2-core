//! A call: the stages in order (interface 7, section 4; detailed design 12, "A call: the stages").
//!
//! Build 1 of 8 runs stages 1 to 8 on one design. Stage 1 asks no hub where a call is aimed (a hub
//! comes with build 8); stage 4 refuses a write on a design served for reading only, and names nobody
//! as the writer, as reflow2 does on a person's own machine when nobody is named; stage 9 attaches no
//! hints (they come with build 6, with the skills); stage 10 has nothing to hold: a handler holds its own
//! reply to its size (detailed design 12, row 10), and with no hints there is nothing to push it over.

use std::time::Duration;

use rmcp::ErrorData;
use rmcp::model::{CallToolResult, InitializeResult, ListToolsResult};
use serde_json::{Map, Value};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::list::Access;
use tools::served::{Files, Given, Handler, Tool, find, served};

use crate::listing::Listing;
use crate::receipt::{Echo, receipt, take_echo};
use crate::reply::{from_answer, refused_before_running, unknown_tool};
use crate::session::{CallFacts, Connection, Counts, Established};

pub use tools::assemble::{Assembled as OpenDesign, key_spaces, put_together};

/// The program's version, as the shell and a connection name it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How long a write waits for the design before it answers "busy" (choice P1).
pub const WRITE_WAIT: Duration = Duration::from_secs(10);

/// reflow2's refusal of a write on a design served for reading only, a protocol error of the kind
/// "bad request" (interface 10, section 3), with the program's name in place of reflow2's.
pub const READ_ONLY: &str = "this flo2-core server is READ-ONLY and refuses every write. The design can be \
     read, searched and reported on; nothing can be created, changed or deleted. \
     That is deliberate: a read-only surface bounds the exposure to confidentiality, \
     which is what lets it be reached before any authentication exists. To write, \
     use a session against a server started without --read-only.";

/// The call path, made once at start: the tool list in the protocol's types, and the program's version.
#[derive(Debug)]
pub struct Program {
    listing: Listing,
    version: &'static str,
}

impl Program {
    /// Make the call path for the tools that are served.
    pub fn new(version: &'static str) -> Result<Self, String> {
        Ok(Self {
            listing: Listing::new(served().iter().map(|t| t.entry))?,
            version,
        })
    }

    /// The answer to a new connection.
    pub fn opening(&self, held_in_memory: bool) -> InitializeResult {
        crate::opening::answer(self.version, None, held_in_memory)
    }

    /// The tool list.
    pub fn list_tools(&self) -> ListToolsResult {
        self.listing.result()
    }

    /// Whether the tool of this name writes, when it is served.
    pub fn writes(&self, name: &str) -> Option<bool> {
        find(name).map(|t| t.access() == Access::Writes)
    }

    /// Run one call on one open design, stage by stage.
    pub fn run_call(
        &self,
        design: &OpenDesign,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts,
        counts: &Counts,
    ) -> Result<CallToolResult, ErrorData> {
        match self.prepare(name, args, connection, counts) {
            Stage::Ready(ready) => self.run(design, ready, facts),
            Stage::Answered(answer) => answer,
        }
    }

    /// Stages 1 to 4, which need no design: find the tool, check and clean its arguments, and refuse a write the
    /// connection does not allow. `host` runs these before it makes a design at the first write, so a write that
    /// is refused makes nothing (detailed design 13, choice R2).
    pub fn prepare(
        &self,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        counts: &Counts,
    ) -> Stage {
        // When the call arrived: the day, read once here, so no handler reads the clock (interface 7, rule 7).
        let today = graph::dates::today_utc();
        // Stage 1: find the tool. An unknown tool is counted as a read, as reflow2 counts it.
        let Some(tool) = find(name) else {
            counts.count(false);
            return Stage::Answered(Err(unknown_tool(name)));
        };
        let writes = tool.access() == Access::Writes;
        counts.count(writes);
        let transport = if connection.through_shell {
            Transport::CallDoor
        } else {
            Transport::Session
        };

        // Stage 2: check the arguments against the form the tool served, then take out the general
        // arguments that are `callpath`'s own.
        let mut args = args.unwrap_or_default();
        let violations = check(&tool.entry.input_schema, &args);
        if !violations.is_empty() {
            return Stage::Answered(Ok(refused_before_running(refusal(
                name,
                &violations,
                transport,
            ))));
        }
        let echo = if writes {
            match take_echo(Some(&mut args)) {
                Ok(echo) => echo,
                Err(words) => return Stage::Answered(Ok(refused_before_running(words))),
            }
        } else {
            Echo::Node
        };
        let budget_chars = general_number(tool, &mut args, "budget_chars");

        // Stage 3: clean a write's text; an id holding a hidden character is refused. A tool that stores what
        // it is sent as given (`import_graph`) is not cleaned: its reply says what it found.
        let sanitized = if writes && !crate::clean::NOT_CLEANED.contains(&name) {
            match crate::clean::clean_arguments(&mut args) {
                Ok(block) => block,
                Err(words) => return Stage::Answered(Ok(refused_before_running(words))),
            }
        } else {
            None
        };

        // Stage 4: may this call write?
        if writes && connection.allows.read_only {
            return Stage::Answered(Err(ErrorData::invalid_request(READ_ONLY, None)));
        }
        let files = if !connection.allows.open_files {
            Files::NotServed
        } else if connection.allows.read_only {
            Files::ReadOnly
        } else {
            Files::Served
        };
        Stage::Ready(Ready {
            tool,
            args,
            echo,
            budget_chars,
            sanitized,
            files,
            today,
            transport,
        })
    }

    /// Stages 5 to 8, on the open design.
    pub fn run(
        &self,
        design: &OpenDesign,
        ready: Ready,
        facts: &CallFacts,
    ) -> Result<CallToolResult, ErrorData> {
        let Ready {
            tool,
            args,
            echo,
            budget_chars,
            sanitized,
            files,
            today,
            transport,
        } = ready;
        let name = tool.entry.name.as_str();
        let writes = tool.access() == Access::Writes;

        // Stages 5 to 7: a view or a batch, the handler, then commit or discard.
        let identity = design.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: design.views(),
            search: design.search(),
            budget_chars,
            files,
            today,
            transport,
        };
        // Stage 4, its part on the design: a write's writer and acting agent must be contributors the design
        // holds, checked by `kinds` on a read view before any batch is opened, and refused in reflow2's words in a
        // reply marked as an error (detailed design 12, "Checking and crediting the writer"). reflow2's refusal of
        // a caller the gateway names and the design does not know (`unknown_caller_refusal`) comes with the
        // gateway, in build 7 of 8.
        if writes {
            match kinds::common::credit::check_writer(&design.design().view(), &writer_facts(facts))
            {
                Ok(Ok(())) => {}
                Ok(Err(words)) => return Ok(refused_before_running(words)),
                Err(e) => return Err(ErrorData::internal_error(e.to_string(), None)),
            }
        }
        let answer = match tool.handler {
            Handler::Reads(handler) => handler(&given, &design.design().view()),
            Handler::Writes(handler) => {
                let mut batch = match design.design().batch(WRITE_WAIT, writer_facts(facts)) {
                    Ok(batch) => batch,
                    Err(e @ graph::GraphError::Busy { .. }) => {
                        return Ok(refused_before_running(format!(
                            "`{name}` was not run: {e}. Send the call again."
                        )));
                    }
                    Err(e) => return Err(ErrorData::internal_error(e.to_string(), None)),
                };
                let answer = handler(&given, &mut batch);
                if answer.commits() {
                    // Stage 7: the writer's credit, then the commit. A failed credit fails the batch, and nothing
                    // is written (decided on 2026-12-05; interface 13).
                    if let Err(e) = kinds::common::credit::credit(&mut batch) {
                        batch.discard();
                        return Err(ErrorData::internal_error(e.to_string(), None));
                    }
                    if let Err(e) = batch.commit() {
                        return Err(ErrorData::internal_error(e.to_string(), None));
                    }
                } else {
                    batch.discard();
                }
                answer
            }
            // An import opens its own batch, in `exchange`, and commits or lets it go there. It credits nobody
            // (detailed design 8, choice X1).
            Handler::Imports(handler) => {
                match handler(&given, design.design(), writer_facts(facts)) {
                    Ok(answer) => answer,
                    Err(e @ graph::GraphError::Busy { .. }) => {
                        return Ok(refused_before_running(format!(
                            "`{name}` was not run: {e}. Send the call again."
                        )));
                    }
                    Err(e) => return Err(ErrorData::internal_error(e.to_string(), None)),
                }
            }
        };

        // Stage 8: a write's reply as a receipt, unless `echo` asks for the record; and what the
        // cleaning removed, so nothing is stripped silently.
        let answer = match answer {
            Answer::Reply(Reply::Data(map)) if writes => {
                let shaped = match echo {
                    Echo::Receipt => receipt(Value::Object(map)),
                    Echo::Node => Value::Object(map),
                };
                let mut map = match shaped {
                    Value::Object(map) => map,
                    other => Map::from_iter([("value".to_string(), other)]),
                };
                if let Some(block) = sanitized {
                    map.insert("sanitized".into(), block);
                }
                Answer::Reply(Reply::Data(map))
            }
            other => other,
        };
        from_answer(answer)
    }
}

/// Where a call stands after the stages that need no design.
#[derive(Debug)]
pub enum Stage {
    /// Ready for the design.
    Ready(Ready),
    /// Answered already: refused, or an unknown tool.
    Answered(Result<CallToolResult, ErrorData>),
}

/// A call through stages 1 to 4: its tool, and its arguments checked and cleaned.
#[derive(Debug)]
pub struct Ready {
    tool: &'static Tool,
    args: Map<String, Value>,
    echo: Echo,
    budget_chars: Option<u64>,
    sanitized: Option<Value>,
    files: Files,
    today: String,
    transport: Transport,
}

impl Ready {
    /// Whether the call writes.
    pub fn writes(&self) -> bool {
        self.tool.access() == Access::Writes
    }
}

/// A general argument the tool declares, taken out of its arguments.
fn general_number(tool: &Tool, args: &mut Map<String, Value>, name: &str) -> Option<u64> {
    let declared = tool
        .entry
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .is_some_and(|p| p.contains_key(name));
    if !declared {
        return None;
    }
    args.remove(name).and_then(|v| v.as_u64())
}

/// The writer's facts `graph` keeps with a batch, from the call's facts.
fn writer_facts(facts: &CallFacts) -> graph::WriterFacts {
    graph::WriterFacts {
        writes_for: facts.writes_for.id.clone(),
        established: match &facts.writes_for.established {
            Established::Gateway => graph::Established::Gateway,
            Established::CallerSaid => graph::Established::CallerSaid,
            Established::Nobody(why) => graph::Established::Nobody((*why).to_string()),
        },
        acting_agent: facts.acting_agent.id.clone(),
    }
}
