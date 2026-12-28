//! The program as a client reaches it, for the tests that start it: over its input and output, as a coding agent starts
//! it, and hosted over HTTP behind a stand-in for the trusted gateway, as flo2.io reaches it. Every wait has an end:
//! what has not answered in [`LIMIT`] is ended, and the test fails.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// How long the program may take over one answer, over its start, or over its end.
pub const LIMIT: Duration = Duration::from_secs(60);

/// The version of the protocol the gateway speaks.
const VERSION: &str = "2025-06-18";

/// What the hosted program says before the port it listens at.
const LISTENING: &str = "serving over HTTP at http://127.0.0.1:";

/// The gateway the hosted program trusts.
pub const GATEWAY: &str = "flo2.io";

fn opening() -> Value {
    json!({"protocolVersion": VERSION, "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}})
}

/// A call's parameters.
fn call(tool: &str, args: &Value, meta: Option<&Value>) -> Value {
    let mut params = json!({"name": tool, "arguments": args});
    if let Some(meta) = meta {
        params["_meta"] = meta.clone();
    }
    params
}

/// An answer as the captures keep one: `result`, or `error` with its code and message.
fn as_captured(reply: &Value) -> Value {
    match reply.get("error") {
        Some(e) => json!({"error": {"code": e["code"], "message": e["message"]}}),
        None => json!({ "result": reply["result"] }),
    }
}

/// The program, as every test here starts it: on a machine named `box-a`, with a holder that ends soon after its last
/// session.
fn program(folder: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
    command
        .current_dir(folder)
        .env("FLO2_CORE_HOLDER_IDLE", "1")
        .env("XDG_RUNTIME_DIR", RunFolder::path())
        .env("HOSTNAME", "box-a");
    command
}

/// A process ended with the test, whatever becomes of it.
struct Ended(Child);

impl Drop for Ended {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Ended {
    /// Wait for it to end by itself.
    fn wait(&mut self) -> std::process::ExitStatus {
        let end = Instant::now() + LIMIT;
        while Instant::now() < end {
            if let Some(status) = self.0.try_wait().unwrap() {
                return status;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the program did not end in {LIMIT:?}");
    }
}

/// A session over the program's input and output.
pub struct Session {
    child: Ended,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    next: u64,
}

impl Session {
    /// Start the program in `folder`, with `args`, and open a session.
    pub fn start(folder: &Path, args: &[&str]) -> Self {
        let mut child = program(folder)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the program starts");
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    return;
                }
            }
        });
        let mut session = Self {
            child: Ended(child),
            input,
            lines,
            next: 1,
        };
        session.ask("initialize", opening());
        session.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        session
    }

    fn send(&mut self, message: &Value) {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{message}").unwrap();
        input.flush().unwrap();
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            // The program is ended when this fails, as the session is dropped.
            let line = self
                .lines
                .recv_timeout(LIMIT)
                .unwrap_or_else(|e| panic!("no answer to {method} in {LIMIT:?}: {e}"));
            let reply: Value = serde_json::from_str(&line).expect("one JSON message per line");
            if reply["id"] == json!(id) {
                return reply;
            }
        }
    }

    pub fn call(&mut self, tool: &str, args: &Value, meta: Option<&Value>) -> Value {
        as_captured(&self.ask("tools/call", call(tool, args, meta)))
    }

    /// The tools the program offers, as `tools/list` gives them.
    pub fn list(&mut self) -> Value {
        self.ask("tools/list", json!({}))["result"]["tools"].take()
    }

    /// Close the input, as a client does when it ends, and wait for the program to end.
    pub fn stop(mut self) {
        drop(self.input.take());
        let status = self.child.wait();
        assert!(status.success(), "the program ended with {status}");
    }
}

/// One call from the shell, by a program started in `folder` on the design at `store`, which must answer: its data.
pub fn one_call(folder: &Path, store: &Path, tool: &str, args: &Value) -> Value {
    let done = program(folder)
        .arg("--graph-path")
        .arg(store)
        .args(["--call", tool, "--args", &args.to_string()])
        .stdin(Stdio::null())
        .output()
        .expect("the program starts");
    let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let (out, err) = (said(&done.stdout), said(&done.stderr));
    assert!(done.status.success(), "{tool}: {out}{err}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{tool} answers in JSON ({e}): {out}"))
}

/// The runtime folder of the programs this test process starts, where each holder keeps its socket and its log, there
/// while any of these is. In the account's own runtime folder every design ever tested would leave a log behind, in
/// memory (102,304 of them, 400 MB, on the test machine on 2026-12-24). One for the process and not one in each test's
/// folder: a socket's path may be at most 103 bytes long.
pub struct RunFolder(());

/// How many [`RunFolder`]s there are.
static RUN_FOLDERS: Mutex<usize> = Mutex::new(0);

impl RunFolder {
    /// Its place: what a program is given as `XDG_RUNTIME_DIR`.
    pub fn path() -> PathBuf {
        std::env::temp_dir().join(format!("fcr-{}", std::process::id()))
    }

    pub fn new() -> Self {
        let mut there = Self::there();
        if *there == 0 {
            let _ = std::fs::remove_dir_all(Self::path());
            std::fs::create_dir_all(Self::path()).unwrap();
        }
        *there += 1;
        Self(())
    }

    fn there() -> MutexGuard<'static, usize> {
        RUN_FOLDERS.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for RunFolder {
    fn drop(&mut self) {
        let mut there = Self::there();
        *there -= 1;
        if *there == 0 {
            let _ = std::fs::remove_dir_all(Self::path());
        }
    }
}

/// A folder of the test's own, taken away with it, and the runtime folder of the programs it starts on it.
pub struct Folder(pub PathBuf, RunFolder);

impl Folder {
    pub fn new(name: &str) -> Self {
        let name = format!("f2c-{}-{}", std::process::id(), name.replace(' ', "-"));
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path, RunFolder::new())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A design made in `root/<name>`, where the hosted program finds it, from a document, by the shell's import. It takes
/// the document's id.
pub fn make(root: &Path, name: &str, document: &Value) {
    let folder = root.join(name).join(".reflow2");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("in.json");
    std::fs::write(&file, document.to_string()).unwrap();
    let child = program(root)
        .arg("--graph-path")
        .arg(folder.join("graph"))
        .arg("--import")
        .arg(&file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the program starts");
    let status = Ended(child).wait();
    assert!(status.success(), "{name} was not made: {status}");
    std::fs::remove_file(file).unwrap();
}

/// The program serving every design under a folder over HTTP, behind the gateway it trusts.
pub struct Hosted {
    child: Ended,
    port: u16,
    /// What it prints after the line that says where it listens, line by line.
    heard: Mutex<Receiver<String>>,
}

impl Hosted {
    /// Start it on the designs under `root`, trusting `gateway`, or none.
    pub fn start(root: &Path, gateway: Option<&str>) -> Self {
        Self::start_with(root, gateway, |_| {})
    }

    /// Start it as [`Hosted::start`] does, with what `more` puts on its command line and among its settings.
    pub fn start_with(root: &Path, gateway: Option<&str>, more: impl FnOnce(&mut Command)) -> Self {
        let mut command = program(root);
        if let Some(gateway) = gateway {
            command.env("REFLOW2_TRUSTED_GATEWAY", gateway);
        }
        command.args(["--http", "127.0.0.1:0", "--registry-root"]);
        command.arg(root);
        more(&mut command);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let said = BufReader::new(child.stderr.take().unwrap());
        let child = Ended(child);
        let (send, heard) = channel();
        // Read to its end, so that a full pipe never holds the program up.
        std::thread::spawn(move || {
            for line in said.lines().map_while(Result::ok) {
                let _ = send.send(line);
            }
        });
        let mut hosted = Self {
            child,
            port: 0,
            heard: Mutex::new(heard),
        };
        let line = hosted.wait_for(|line| line.contains(LISTENING));
        let (_, rest) = line.split_once(LISTENING).unwrap();
        hosted.port = rest.split('/').next().unwrap().parse().expect("its port");
        hosted
    }

    /// Wait for a line it prints that `matches`.
    pub fn wait_for(&self, matches: impl Fn(&str) -> bool) -> String {
        let end = Instant::now() + LIMIT;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let line = self.heard.lock().unwrap().recv_timeout(left);
            let line =
                line.unwrap_or_else(|e| panic!("the line was not printed in {LIMIT:?}: {e}"));
            if matches(&line) {
                return line;
            }
        }
    }

    /// Whether it has printed, since it was last asked, a line that `matches`.
    pub fn has_said(&self, matches: impl Fn(&str) -> bool) -> bool {
        self.heard
            .lock()
            .unwrap()
            .try_iter()
            .any(|line| matches(&line))
    }

    /// Send it `signal`, as a supervisor or a person at the terminal does.
    #[cfg(unix)]
    pub fn signal(&self, signal: rustix::process::Signal) {
        let pid = i32::try_from(self.child.0.id()).unwrap();
        let pid = rustix::process::Pid::from_raw(pid).expect("a running program has a number");
        rustix::process::kill_process(pid, signal).expect("the signal is sent");
    }

    /// Stop it, as a supervisor does, and wait for it to end.
    #[cfg(unix)]
    pub fn stop(mut self) {
        self.signal(rustix::process::Signal::TERM);
        let status = self.child.wait();
        assert!(status.success(), "the program ended with {status}");
    }

    /// The address of a design on it.
    pub fn address(&self, design: &str) -> String {
        format!("http://127.0.0.1:{}/g/{design}/", self.port)
    }

    /// A session at a design's address.
    pub fn open(&self, design: &str) -> AtAddress {
        let mut session = AtAddress {
            port: self.port,
            path: format!("/g/{design}/"),
            id: None,
            next: 1,
            opened: Value::Null,
        };
        session.opened = session.ask("initialize", opening());
        session.post(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        session
    }
}

/// A session at a design's address on the hosted program, one connection to a request.
pub struct AtAddress {
    port: u16,
    path: String,
    id: Option<String>,
    next: u64,
    /// The answer to the opening.
    pub opened: Value,
}

impl AtAddress {
    /// The messages answered to `message`.
    fn post(&mut self, message: &Value) -> Vec<Value> {
        let body = message.to_string();
        let session = self
            .id
            .as_ref()
            .map(|id| format!("Mcp-Session-Id: {id}\r\n"));
        let request = format!(
            "POST {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nAccept: application/json, \
             text/event-stream\r\nMCP-Protocol-Version: {VERSION}\r\n{}Content-Length: {}\r\nConnection: \
             close\r\n\r\n{body}",
            self.path,
            self.port,
            session.unwrap_or_default(),
            body.len(),
        );
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).expect("a connection");
        stream.set_read_timeout(Some(LIMIT)).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut got = Vec::new();
        stream
            .read_to_end(&mut got)
            .unwrap_or_else(|e| panic!("no answer to {message} in {LIMIT:?}: {e}"));
        let end = got
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("a head");
        let head = String::from_utf8_lossy(&got[..end]).to_ascii_lowercase();
        let status = head.split(' ').nth(1).unwrap_or_default();
        assert!(
            ["200", "202"].contains(&status),
            "{head}: {}",
            String::from_utf8_lossy(&got[end..])
        );
        let header = |name: &str| {
            head.lines()
                .find_map(|line| Some(line.strip_prefix(name)?.trim().to_string()))
        };
        if let Some(id) = header("mcp-session-id:") {
            self.id = Some(id);
        }
        let body = match header("transfer-encoding:") {
            Some(how) if how.contains("chunked") => unchunk(&got[end + 4..]),
            _ => got[end + 4..].to_vec(),
        };
        let body = String::from_utf8_lossy(&body).into_owned();
        let messages = body.lines().filter_map(|line| line.strip_prefix("data:"));
        messages
            .filter_map(|message| serde_json::from_str(message.trim()).ok())
            .collect()
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let message = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let answers = self.post(&message);
        let answer = answers.into_iter().find(|answer| answer["id"] == json!(id));
        answer.unwrap_or_else(|| panic!("no answer to {message}"))
    }

    pub fn call(&mut self, tool: &str, args: &Value, meta: Option<&Value>) -> Value {
        as_captured(&self.ask("tools/call", call(tool, args, meta)))
    }

    /// The tools as listed to a caller of whom the gateway says `meta`.
    pub fn list(&mut self, meta: &Value) -> Value {
        self.ask("tools/list", json!({ "_meta": meta }))["result"].clone()
    }
}

/// A body sent in chunks, put back together.
fn unchunk(mut rest: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    while let Some(end) = rest.windows(2).position(|w| w == b"\r\n") {
        let size = String::from_utf8_lossy(&rest[..end]).trim().to_string();
        let size = usize::from_str_radix(&size, 16).unwrap_or(0);
        let from = end + 2;
        if size == 0 || rest.len() < from + size + 2 {
            break;
        }
        body.extend_from_slice(&rest[from..from + size]);
        rest = &rest[from + size + 2..];
    }
    body
}
