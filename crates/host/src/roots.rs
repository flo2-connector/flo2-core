//! A program started in its own plugin's folder (detailed design 13, "The plugin files (R9)", decided while building
//! it on 2026-12-20).
//!
//! A client that follows the Agent Plugins specification 1.0.0 starts a plugin's server in the plugin's root unless
//! the plugin names another folder (section 7.2.1), and tells it where that root is in `PLUGIN_ROOT` (section 9.1).
//! There `./.flo2/graph` would be one design in a folder every project shares. So a program started on the default
//! place, in the folder `PLUGIN_ROOT` (or Claude Code's `CLAUDE_PLUGIN_ROOT`) names or below it, keeps no design
//! there: it asks its client for the client's folders (MCP roots, `roots/list`) and keeps the design in the first,
//! at `<that folder>/.flo2/graph`, through the holder of that place, as a program started in that folder would. A
//! client that offers no folder is served with every call that needs a design refused, saying why, and nothing is
//! written anywhere. A call from the shell there cannot ask, and is refused. Started anywhere else, nothing here
//! applies: Claude Code starts the program in the folder its session works in.
//!
//! The ask comes after the session has opened, as the protocol has a server ask nothing before the client says it is
//! initialised. So the program answers `initialize` itself, from the same opening the holder gives, then hands the
//! holder the client's messages as they came, and does not pass on the holder's second answer to `initialize`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use callpath::Program;
use callpath::session::{Connection, Counts};
use rmcp::ErrorData;
use rmcp::ServerHandler as _;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, InitializeRequestParams, InitializeResult,
    ListToolsResult, PaginatedRequestParams,
};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncWriteExt as _, BufReader};

use crate::local::{Already, pass, session_through_the_holder};

/// The settings a client names a plugin's root in: the Agent Plugins specification's (section 9.1), and Claude Code's.
pub const PLUGIN_ROOT_SETTINGS: [&str; 2] = ["PLUGIN_ROOT", "CLAUDE_PLUGIN_ROOT"];

/// How long the client is given to answer the ask for its folders: as long as a program waits for a holder.
pub const WAIT: Duration = crate::holder::WAIT;

/// The id of the program's own ask for the client's folders.
const ASK_ID: &str = "flo2-core/roots";

/// The plugin's root this program was started in, or below: `None` when it was started anywhere else, or no client
/// named a root.
pub fn plugin_folder() -> Option<PathBuf> {
    let here = std::fs::canonicalize(std::env::current_dir().ok()?).ok()?;
    PLUGIN_ROOT_SETTINGS
        .iter()
        .filter_map(std::env::var_os)
        .filter(|root| !root.is_empty())
        .filter_map(|root| std::fs::canonicalize(PathBuf::from(root)).ok())
        .find(|root| here.starts_with(root))
}

/// The opening of the refusal, naming the plugin's folder.
fn started_in(plugin: &Path) -> String {
    format!(
        "flo2-core was started in its plugin's own folder, {}, which every project shares, so it keeps no design \
         there.",
        plugin.display()
    )
}

/// The refusal of a call from the shell, or an import, started in the plugin's folder on the default place.
pub fn shell_refused(plugin: &Path) -> String {
    format!(
        "{} A call from the shell has no client to ask for the project's folder. Run it in the project's folder, \
         or name the design's place with --graph-path. Nothing was opened and nothing was written.",
        started_in(plugin)
    )
}

/// Why a session finds no folder to keep its design in.
fn no_folder(plugin: &Path, found: &str) -> String {
    format!(
        "{} It asks the client for the client's folders (MCP roots) and keeps the design in the first; {found}. \
         Nothing was read and nothing was written. Start flo2-core in the project's folder, or name the design's \
         place with --graph-path.",
        started_in(plugin)
    )
}

/// A session of a program started in the plugin's folder `plugin`: the design kept in the client's first folder,
/// through the holder of that place, or, when the client offers none, every call that needs a design refused.
pub async fn session(
    program: Arc<Program>,
    plugin: PathBuf,
    read_only: bool,
) -> Result<(), String> {
    let mut input = BufReader::new(tokio::io::stdin());
    let Some(first) = next_message(&mut input).await? else {
        return Ok(());
    };
    let opening: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
    let without = |found: &str, already: Already, input| {
        without_a_design(
            Arc::clone(&program),
            no_folder(&plugin, found),
            read_only,
            input,
            already,
        )
    };
    if opening.get("method").and_then(Value::as_str) != Some("initialize") {
        let found = "this client did not open the session with `initialize`, so it cannot be asked";
        return without(
            found,
            Already {
                lines: vec![first],
                answered: None,
            },
            input,
        )
        .await;
    }
    let id = opening.get("id").cloned().unwrap_or(Value::Null);
    if opening.pointer("/params/capabilities/roots").is_none() {
        let found = "this client offers none: its `initialize` names no `roots`";
        return without(
            found,
            Already {
                lines: vec![first],
                answered: None,
            },
            input,
        )
        .await;
    }
    let Some(answer) = opening
        .get("params")
        .cloned()
        .and_then(|params| serde_json::from_value::<InitializeRequestParams>(params).ok())
        .and_then(|params| {
            NoDesign::new(&program, String::new(), read_only)
                .negotiate_initialize(&params)
                .ok()
        })
    else {
        // The opening is not one the protocol library answers: the session's own server answers it, in its words.
        let found = "its `initialize` could not be answered";
        return without(
            found,
            Already {
                lines: vec![first],
                answered: None,
            },
            input,
        )
        .await;
    };
    say(&json!({"jsonrpc": "2.0", "id": id, "result": answer})).await?;
    let mut already = Already {
        lines: vec![first],
        answered: Some(id),
    };
    let asked = tokio::time::timeout(WAIT, ask_for_folders(&mut input, &mut already)).await;
    let folder = match asked {
        Err(_) => Err(format!(
            "this client did not answer within {} seconds",
            WAIT.as_secs()
        )),
        Ok(Err(why)) => return Err(why),
        Ok(Ok(None)) => return Ok(()),
        Ok(Ok(Some(answer))) => first_folder(&answer, &plugin),
    };
    match folder {
        Ok(folder) => {
            let place = folder.join(".flo2").join("graph");
            let mut hello =
                crate::holder::Hello::new(crate::holder::Way::Session, &place, read_only, false);
            hello.working_folder = folder;
            session_through_the_holder(hello, input, already).await
        }
        Err(found) => without(&found, already, input).await,
    }
}

/// The next message from the client, one a line, skipping empty lines; `None` when the input ends.
async fn next_message<I: AsyncRead + Unpin>(
    input: &mut BufReader<I>,
) -> Result<Option<String>, String> {
    loop {
        let mut line = String::new();
        let read = input
            .read_line(&mut line)
            .await
            .map_err(|e| format!("the client's input could not be read: {e}"))?;
        if read == 0 {
            return Ok(None);
        }
        if !line.trim().is_empty() {
            return Ok(Some(line.trim_end().to_string()));
        }
    }
}

/// Say one message to the client.
async fn say(message: &Value) -> Result<(), String> {
    let mut stdout = tokio::io::stdout();
    let line = format!("{message}\n");
    stdout
        .write_all(line.as_bytes())
        .await
        .and(stdout.flush().await)
        .map_err(|e| format!("the client could not be answered: {e}"))
}

/// Wait for the client to say it is initialised, then ask for its folders and wait for the answer. Every other
/// message the client sends meanwhile is kept, to be handed on in its order. `None` when the input ends first.
async fn ask_for_folders<I: AsyncRead + Unpin>(
    input: &mut BufReader<I>,
    already: &mut Already,
) -> Result<Option<Value>, String> {
    let mut asked = false;
    loop {
        let Some(line) = next_message(input).await? else {
            return Ok(None);
        };
        let message: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        if asked && message.get("id") == Some(&json!(ASK_ID)) && message.get("method").is_none() {
            return Ok(Some(message));
        }
        let initialised =
            message.get("method").and_then(Value::as_str) == Some("notifications/initialized");
        already.lines.push(line);
        if initialised && !asked {
            say(&json!({"jsonrpc": "2.0", "id": ASK_ID, "method": "roots/list"})).await?;
            asked = true;
        }
    }
}

/// The first folder the client's answer names, as a folder on this machine outside the plugin's; or why there is none.
fn first_folder(answer: &Value, plugin: &Path) -> Result<PathBuf, String> {
    if let Some(error) = answer.get("error") {
        let words = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("no words");
        return Err(format!(
            "this client answered the ask with an error: {words}"
        ));
    }
    let Some(first) = answer.pointer("/result/roots/0") else {
        return Err("this client offers none: it named no folder".to_string());
    };
    let uri = first.get("uri").and_then(Value::as_str).unwrap_or_default();
    let Some(folder) = folder_of(uri) else {
        return Err(format!(
            "the first folder this client names, {uri}, is not a file: address"
        ));
    };
    let Ok(folder) = std::fs::canonicalize(&folder) else {
        return Err(format!(
            "the first folder this client names, {uri}, is not on this machine"
        ));
    };
    if !folder.is_dir() {
        return Err(format!(
            "the first folder this client names, {uri}, is not a folder"
        ));
    }
    if folder.starts_with(plugin) {
        return Err(format!(
            "the first folder this client names, {uri}, is the plugin's own"
        ));
    }
    Ok(folder)
}

/// The path a `file:` address names: `file:///p` or `file://localhost/p`, with `%` and two hexadecimal digits read as
/// the byte they stand for.
fn folder_of(uri: &str) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt as _;
    let rest = uri.strip_prefix("file://")?;
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    if !path.starts_with('/') {
        return None;
    }
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    Some(PathBuf::from(std::ffi::OsString::from_vec(decoded)))
}

/// A session with no design: the list served, the stages that need none run, every call that needs one refused with
/// `why`. Served in this process over a pipe, so that the session's messages pass as they do to a holder.
async fn without_a_design<I>(
    program: Arc<Program>,
    why: String,
    read_only: bool,
    input: I,
    already: Already,
) -> Result<(), String>
where
    I: AsyncRead + Send + Unpin + 'static,
{
    use rmcp::ServiceExt as _;
    eprintln!("flo2-core: {why}");
    let (ours, theirs) = tokio::io::duplex(1 << 16);
    let (read, write) = tokio::io::split(theirs);
    let transport = rmcp::transport::async_rw::AsyncRwTransport::new_server(read, write)
        .with_max_line_length(usize::MAX);
    let served = NoDesign::new(&program, why, read_only);
    let serving = tokio::spawn(async move {
        if let Ok(running) = served.serve(transport).await {
            let _ = running.waiting().await;
        }
    });
    let (from, to) = tokio::io::split(ours);
    pass(input, from, to, already).await?;
    let _ = serving.await;
    Ok(())
}

/// The server of a session with no design.
#[derive(Debug, Clone)]
struct NoDesign {
    program: Arc<Program>,
    why: Arc<String>,
    connection: Arc<Connection>,
    counts: Arc<Counts>,
}

impl NoDesign {
    fn new(program: &Arc<Program>, why: String, read_only: bool) -> Self {
        Self {
            program: Arc::clone(program),
            why: Arc::new(why),
            connection: Arc::new(crate::session::own_machine(read_only, false)),
            counts: Arc::new(Counts::default()),
        }
    }
}

impl rmcp::ServerHandler for NoDesign {
    fn get_info(&self) -> InitializeResult {
        self.program.opening(&self.connection, false)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(self.program.list_tools())
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let meta = request
            .meta
            .as_ref()
            .map_or_else(|| context.meta.0.0.clone(), |m| m.0.0.clone());
        let this = self.clone();
        let name = request.name.to_string();
        let args = request.arguments;
        let answer = tokio::task::spawn_blocking(move || {
            match this.program.prepare(
                &name,
                args,
                &this.connection,
                &crate::session::facts_on_own_machine(Some(&meta)),
                &this.counts,
            ) {
                callpath::Stage::Answered(answer) => answer,
                callpath::Stage::Ready(_) => Ok(callpath::reply::refused_before_running(
                    this.why.as_str().to_string(),
                )),
            }
        })
        .await
        .map_err(|e| {
            ErrorData::internal_error(format!("the call stopped before it answered: {e}"), None)
        })?;
        answer.map(CallToolResponse::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_address_names_its_path() {
        assert_eq!(
            folder_of("file:///home/a/p"),
            Some(PathBuf::from("/home/a/p"))
        );
        assert_eq!(
            folder_of("file://localhost/home/a/p"),
            Some(PathBuf::from("/home/a/p"))
        );
        assert_eq!(
            folder_of("file:///home/a/my%20project"),
            Some(PathBuf::from("/home/a/my project"))
        );
        assert_eq!(folder_of("https://example.com/p"), None);
        assert_eq!(folder_of("file://elsewhere/p"), None);
        assert_eq!(folder_of("file:///p%2"), None);
    }

    #[test]
    fn the_first_folder_is_taken_and_one_that_is_not_a_folder_on_this_machine_is_said() {
        let dir = std::env::temp_dir().join(format!("flo2-core-roots-{}", std::process::id()));
        let plugin = dir.join("plugin");
        let project = dir.join("project");
        std::fs::create_dir_all(&plugin).unwrap();
        std::fs::create_dir_all(&project).unwrap();
        let plugin = std::fs::canonicalize(&plugin).unwrap();
        let project = std::fs::canonicalize(&project).unwrap();
        let roots = |uris: &[String]| json!({"jsonrpc": "2.0", "id": ASK_ID, "result": {"roots": uris.iter().map(|u| json!({"uri": u})).collect::<Vec<_>>()}});
        let address = |p: &Path| format!("file://{}", p.display());
        assert_eq!(
            first_folder(&roots(&[address(&project), address(&plugin)]), &plugin),
            Ok(project.clone())
        );
        assert!(
            first_folder(&roots(&[]), &plugin)
                .unwrap_err()
                .contains("named no folder")
        );
        assert!(
            first_folder(&roots(&[address(&plugin)]), &plugin)
                .unwrap_err()
                .contains("the plugin's own")
        );
        assert!(
            first_folder(&roots(&[address(&project.join("gone"))]), &plugin)
                .unwrap_err()
                .contains("not on this machine")
        );
        assert!(
            first_folder(
                &json!({"id": ASK_ID, "error": {"code": -32601, "message": "no roots"}}),
                &plugin
            )
            .unwrap_err()
            .contains("with an error: no roots")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
