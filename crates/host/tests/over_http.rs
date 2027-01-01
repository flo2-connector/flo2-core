//! The hosted way over HTTP, as build 7 of 8, steps 1 to 4, build it (detailed design 13, section 3, "The ways of
//! starting", "A request, hosted", "Finding a design", "Holding a design for a call, and closing it"; section 8). The
//! program is started as flo2.io's gateway starts reflow2 in its tests (`services/edge-gateway/test/fixtures/ports.ts`):
//! `--http 127.0.0.1:0` with `--registry-root`, the port read back from the line it prints once it listens. It
//! listens on the address the operator names, bound as given, as reflow2 binds it (step 1), and serves each design of
//! the folder at its own address, found by its identity file, opened once, held while its replies are sent, and
//! closed when unused or when room is needed (step 2). Each request passes the door's layers in reflow2 0.105.0's
//! order, with its status codes and words: the probes, the host names, the size, the address, the room for calls at
//! once, then the open (step 3). A design is opened only past every layer: each open is said on the program's error
//! output, so the lines it prints are the count of opens. Each call's metadata is read as interface 12 says (step
//! 4): the trusted gateway names the caller, the seat and the owners, a signature naming anyone else is refused,
//! with no gateway named nothing is signed or settled, nothing one call named is seen by the next, and a call past
//! its time is stopped. The agent the gateway names is taken for every write, and a write naming none is answered
//! and says "unknown agent" where its writer is shown (step 7). The program stops as choice R6 and reflow2's
//! `drain.rs` stop it (step 8): a call running at the first signal is answered and no new connection is taken, a
//! call still running when the grace runs out has its stop signal raised and writes nothing, every design is closed
//! within 2 seconds, and a second signal ends the program at once with 1. A design made while it runs, and a copy
//! made as flo2.io makes one, are served with no restart, and the container's entry starts it with flo2.io's settings
//! (step 9). SIGUSR1 copies every design while the program goes on serving, or is logged when there is nowhere to put
//! the copies (build 8 of 8, step 5).
//!
//! The designs are made as flo2.io makes them: the program started on a new folder's named place, sent one opening,
//! and its input closed. That opens a store, so the tests that make one run with the `rocksdb` feature, on by
//! default; the rest run with either feature set.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[cfg(feature = "rocksdb")]
use serde_json::{Value, json};

#[cfg(feature = "rocksdb")]
#[path = "../../tools/tests/shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;

/// The environment settings reflow2 reads, removed from every program a test starts unless the test sets them.
const SETTINGS: [&str; 3] = [
    "REFLOW2_TRUSTED_GATEWAY",
    "REFLOW2_HTTP_MAX_REQUEST_BYTES",
    "REFLOW2_CHECKPOINT_DIR",
];

/// The protocol version the gateway speaks, in which a session is opened and its id sent back.
#[cfg(feature = "rocksdb")]
const VERSION: &str = "2025-06-18";

/// A test's folder; short, since a holder's socket path under it may be at most 103 bytes long.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("foh-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A program started hosted, stopped when dropped.
struct Hosted {
    child: Child,
    /// What it printed, as far as it has been read.
    lines: Vec<String>,
    /// What it prints, line by line, not read yet.
    heard: mpsc::Receiver<String>,
    /// The address its line names.
    address: String,
}

impl Hosted {
    /// Start the program on `root` with `args` and the settings `env`, and wait up to 60 seconds for the line that
    /// says where it listens, as the gateway's fixture waits.
    fn start(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
        command.arg("--registry-root").arg(root).args(args);
        Self::started_by(command, env)
    }

    /// Start `command`, which starts the program hosted, with the settings `env`, and wait as [`Hosted::start`] does.
    fn started_by(mut command: Command, env: &[(&str, &str)]) -> Self {
        for name in SETTINGS {
            command.env_remove(name);
        }
        command.envs(env.iter().copied());
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let stderr = child.stderr.take().unwrap();
        let (said, heard) = mpsc::channel();
        // Read as it comes, so a full pipe never holds the program up.
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { return };
                if said.send(line).is_err() {
                    return;
                }
            }
        });
        // Held by the guard from the start, so a test that fails while waiting still stops the program.
        let mut hosted = Self {
            child,
            lines: Vec::new(),
            heard,
            address: String::new(),
        };
        let line = hosted.wait_for(
            |l| listening_at(l).is_some(),
            "the line that says where it listens",
        );
        hosted.address = listening_at(&line).unwrap();
        hosted
    }

    /// Read what it prints until a line `matches`, for up to 60 seconds in all, whatever else it prints; that line.
    fn wait_for(&mut self, matches: impl Fn(&str) -> bool, what: &str) -> String {
        let until = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            let left = until.saturating_duration_since(std::time::Instant::now());
            let Ok(line) = self.heard.recv_timeout(left) else {
                panic!("{what} was not printed; it printed: {:#?}", self.lines)
            };
            self.lines.push(line.clone());
            if matches(&line) {
                return line;
            }
        }
    }

    /// Every line it has printed so far that has been read, and those waiting.
    #[cfg(feature = "rocksdb")]
    fn said(&mut self) -> &[String] {
        while let Ok(line) = self.heard.try_recv() {
            self.lines.push(line);
        }
        &self.lines
    }

    /// How many lines it has printed, of those read, that start with `start`.
    #[cfg(feature = "rocksdb")]
    fn count(&mut self, start: &str) -> usize {
        self.said().iter().filter(|l| l.starts_with(start)).count()
    }

    /// The port the program took.
    fn port(&self) -> u16 {
        self.address
            .rsplit(':')
            .next()
            .and_then(|p| p.parse().ok())
            .expect("the address ends with its port")
    }
}

/// Signalling the program, and waiting for it to end (the stop, build 7 of 8, step 8).
#[cfg(all(unix, feature = "rocksdb"))]
impl Hosted {
    /// Send the program `signal`, as a supervisor or a person at the terminal sends it.
    fn signal(&self, signal: rustix::process::Signal) {
        let pid = rustix::process::Pid::from_raw(i32::try_from(self.child.id()).unwrap())
            .expect("a running program has a process id");
        rustix::process::kill_process(pid, signal).expect("the signal is sent");
    }

    /// Wait up to `within` for the program to end: its status, with every line it printed read. `None` when it
    /// has not ended by then.
    fn ended(&mut self, within: Duration) -> Option<std::process::ExitStatus> {
        let until = std::time::Instant::now() + within;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                // The reader ends when the program's error output closes.
                while let Ok(line) = self.heard.recv_timeout(Duration::from_secs(30)) {
                    self.lines.push(line);
                }
                return Some(status);
            }
            if std::time::Instant::now() >= until {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Hosted {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The address in reflow2's line `serving over HTTP at http://<address>/`, when `line` is it.
fn listening_at(line: &str) -> Option<String> {
    let (_, rest) = line.split_once("serving over HTTP at http://")?;
    let (address, _) = rest.split_once('/')?;
    Some(address.to_string())
}

/// The port in the line, read as the gateway's fixture reads it: `serving over HTTP at http://127.0.0.1:(\d+)/`.
fn port_as_the_gateway_reads_it(lines: &[String]) -> Option<u16> {
    lines.iter().find_map(|line| {
        let (_, rest) = line.split_once("serving over HTTP at http://127.0.0.1:")?;
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        rest[digits.len()..]
            .starts_with('/')
            .then(|| digits.parse().ok())
            .flatten()
    })
}

/// An HTTP answer, read whole.
#[derive(Debug)]
struct Reply {
    status: u16,
    /// Each header, its name in lower case.
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The protocol's messages in an event stream's `data:` lines.
    #[cfg(feature = "rocksdb")]
    fn messages(&self) -> Vec<Value> {
        self.body
            .lines()
            .filter_map(|l| l.strip_prefix("data:"))
            .filter_map(|d| serde_json::from_str(d.trim()).ok())
            .collect()
    }

    /// The one answer to the request `id`.
    #[cfg(feature = "rocksdb")]
    fn answer(&self, id: u64) -> Value {
        self.messages()
            .into_iter()
            .find(|m| m["id"] == json!(id))
            .unwrap_or_else(|| panic!("no answer to {id}: {self:#?}"))
    }
}

/// A request of `method` to `path` on the program at 127.0.0.1:`port`, with the headers a protocol client sends and
/// `headers`; the answer, the connection closed after it.
fn send(port: u16, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Reply {
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: \
         application/json, text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    head.push_str(body);
    send_as_written(port, &head)
}

/// `request`, written to the program at 127.0.0.1:`port` exactly as given; the answer, read until the program
/// closes the connection.
fn send_as_written(port: u16, request: &str) -> Reply {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the port takes a connection");
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut got = Vec::new();
    // Up to 5 minutes in all: an event stream kept open is sent a line now and then, so the wait for one read alone
    // would never end. A read that times out keeps what came before it.
    let until = std::time::Instant::now() + Duration::from_secs(300);
    let mut part = [0; 16 * 1024];
    while std::time::Instant::now() < until {
        match stream.read(&mut part) {
            Ok(0) | Err(_) => break,
            Ok(read) => got.extend_from_slice(&part[..read]),
        }
    }
    let end = got
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or(got.len());
    let head = String::from_utf8_lossy(&got[..end]).into_owned();
    let rest = got.get(end + 4..).unwrap_or_default();
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(n, v)| (n.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let chunked = headers
        .iter()
        .any(|(n, v)| n == "transfer-encoding" && v.contains("chunked"));
    let body = if chunked {
        unchunk(rest)
    } else {
        rest.to_vec()
    };
    Reply {
        status,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    }
}

/// A chunked body put back together.
fn unchunk(mut rest: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    while let Some(line_end) = rest.windows(2).position(|w| w == b"\r\n") {
        let size = String::from_utf8_lossy(&rest[..line_end]);
        let Ok(size) = usize::from_str_radix(size.trim(), 16) else {
            break;
        };
        let after = &rest[line_end + 2..];
        if size == 0 || after.len() < size {
            body.extend_from_slice(&after[..size.min(after.len())]);
            break;
        }
        body.extend_from_slice(&after[..size]);
        rest = after[size..]
            .strip_prefix(b"\r\n")
            .unwrap_or(&after[size..]);
    }
    body
}

/// A POST of `body` to `path`, as a protocol client sends one.
fn post(port: u16, path: &str, body: &str) -> Reply {
    send(port, "POST", path, &[], body)
}

const OPENING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"over-http-test","version":"0"}}}"#;

/// A session opened at a design's address, as the gateway opens one.
#[cfg(feature = "rocksdb")]
#[derive(Debug, Clone)]
struct Session {
    port: u16,
    path: String,
    id: String,
}

#[cfg(feature = "rocksdb")]
impl Session {
    /// Open a session at `path`: the opening, then the note that the client is ready. The opening's answer.
    fn open(port: u16, path: &str) -> (Self, Value) {
        let opened = post(port, path, OPENING);
        assert_eq!(opened.status, 200, "{opened:#?}");
        let id = opened
            .header("mcp-session-id")
            .unwrap_or_else(|| panic!("a session id: {opened:#?}"))
            .to_string();
        let session = Self {
            port,
            path: path.to_string(),
            id,
        };
        let ready = session.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        assert_eq!(ready.status, 202, "{ready:#?}");
        (session, opened.answer(1))
    }

    fn send(&self, message: &Value) -> Reply {
        self.send_to("POST", &self.path, &message.to_string())
    }

    /// A request of `method` with this session's id, at `path`, which may be another design's address.
    fn send_to(&self, method: &str, path: &str, body: &str) -> Reply {
        send(
            self.port,
            method,
            path,
            &[
                ("Mcp-Session-Id", &self.id),
                ("MCP-Protocol-Version", VERSION),
            ],
            body,
        )
    }

    /// Ask `method` with `params`, as the request `id`; the answer.
    fn ask(&self, id: u64, method: &str, params: Value) -> Value {
        let reply =
            self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        assert_eq!(reply.status, 200, "{reply:#?}");
        reply.answer(id)
    }

    /// A call with the metadata `meta`, as the gateway sends it in `params._meta`; the whole answer.
    fn call_with(&self, id: u64, tool: &str, args: Value, meta: Value) -> Value {
        self.ask(
            id,
            "tools/call",
            json!({"name": tool, "arguments": args, "_meta": meta}),
        )
    }

    /// A call's data; the reply must not be refused.
    fn call(&self, id: u64, tool: &str, args: Value) -> Value {
        let answer = self.ask(id, "tools/call", json!({"name": tool, "arguments": args}));
        assert!(
            answer["error"].is_null() && answer["result"]["isError"] != json!(true),
            "{tool} was refused: {answer}"
        );
        answer["result"]["structuredContent"].clone()
    }
}

/// The words of a refused answer: a reply marked as an error, or the protocol's error.
#[cfg(feature = "rocksdb")]
fn refusal(answer: &Value) -> String {
    if let Some(message) = answer["error"]["message"].as_str() {
        return message.to_string();
    }
    assert_eq!(
        answer["result"]["isError"],
        json!(true),
        "not refused: {answer}"
    );
    answer["result"]["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The data of an answer that was not refused.
#[cfg(feature = "rocksdb")]
fn data(answer: &Value) -> Value {
    assert!(
        answer["error"].is_null() && answer["result"]["isError"] != json!(true),
        "refused: {answer}"
    );
    answer["result"]["structuredContent"].clone()
}

fn run(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
    command.args(args);
    for name in SETTINGS {
        command.env_remove(name);
    }
    command.envs(env.iter().copied());
    ended_within(command, Duration::from_secs(120))
}

/// Run `command` until it ends, and what it printed; past `within` it is killed and the test fails, so a program
/// that serves where it should have refused is a failure and never a wait without end.
fn ended_within(mut command: Command, within: Duration) -> Output {
    fn read_whole(from: impl std::io::Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        // Read as it comes, so a full pipe never holds the program up.
        std::thread::spawn(move || {
            let (mut from, mut got) = (from, Vec::new());
            let _ = from.read_to_end(&mut got);
            got
        })
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let stdout = read_whole(child.stdout.take().unwrap());
    let stderr = read_whole(child.stderr.take().unwrap());
    let until = std::time::Instant::now() + within;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if std::time::Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "{command:?} had not ended after {within:?}; it printed: {}",
                String::from_utf8_lossy(&stderr.join().unwrap())
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    Output {
        status,
        stdout: stdout.join().unwrap(),
        stderr: stderr.join().unwrap(),
    }
}

/// The program started over its input and output on a design's named place, as flo2.io's gateway starts it to make a
/// design (`minter.ts`) and to fill in a copy of one (`copies.ts`): the place in reflow2's hosted layout and no other
/// flag, with the settings the gateway's own process holds. The holder it starts keeps its socket in `run` and stays
/// 1 second after. What it and that holder say goes to a file in `run` (`said_in`), for the holder outlives the test's
/// reading of a pipe.
#[cfg(feature = "rocksdb")]
fn started_as_the_gateway_does(store: &Path, run: &Path) -> Child {
    let said = std::fs::File::options()
        .create(true)
        .append(true)
        .open(run.join("said"))
        .unwrap();
    Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .arg("--graph-path")
        .arg(store)
        .env("REFLOW2_TRUSTED_GATEWAY", "flo2.io")
        .env("XDG_RUNTIME_DIR", run)
        .env("FLO2_CORE_HOLDER_IDLE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(said)
        .spawn()
        .expect("the program starts")
}

/// What the programs started with the runtime folder `run` have said so far.
#[cfg(feature = "rocksdb")]
fn said_in(run: &Path) -> String {
    std::fs::read_to_string(run.join("said")).unwrap_or_default()
}

/// The id the identity file beside `store` names, which is how flo2.io learns a design's id and finds its folder.
#[cfg(feature = "rocksdb")]
fn id_beside(store: &Path) -> String {
    let file = std::fs::read_to_string(store.with_file_name("graph.id.json")).unwrap();
    serde_json::from_str::<Value>(&file).unwrap()["graph_id"]
        .as_str()
        .unwrap()
        .to_string()
}

/// A design made in `root/<dir>` as flo2.io's `minter.ts` makes one: its `.reflow2` folder made, the program started
/// on the named place in it, sent one opening, and its input closed. The gateway takes the design as made when the
/// program ends with 0 having answered the opening, the answer told by the text `"id":1`; then it reads the id from
/// the identity file.
#[cfg(feature = "rocksdb")]
fn make(root: &Path, dir: &str, run: &Path) -> String {
    let store = root.join(dir).join(".reflow2").join("graph");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    let mut child = started_as_the_gateway_does(&store, run);
    {
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "{OPENING}").unwrap();
    }
    let ended = child.wait_with_output().unwrap();
    assert!(
        ended.status.success(),
        "the program ends with 0: {ended:?}; it said: {}",
        said_in(run)
    );
    let said = String::from_utf8_lossy(&ended.stdout);
    assert!(said.contains(r#""id":1"#), "{said}");
    let id = id_beside(&store);
    assert!(
        id.len() == 16 && id.chars().all(|c| c.is_ascii_hexdigit()),
        "{id}"
    );
    id
}

/// A root of designs and a runtime folder for the holders that make them, side by side in the test's folder.
#[cfg(feature = "rocksdb")]
fn root_and_run(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = folder(name);
    let (root, run) = (dir.join("d"), dir.join("r"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&run).unwrap();
    (dir, root, run)
}

#[test]
fn port_0_is_taken_and_the_printed_line_carries_the_real_port() {
    let root = folder("port");
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[
            ("REFLOW2_TRUSTED_GATEWAY", "flo2.io"),
            ("REFLOW2_HTTP_MAX_REQUEST_BYTES", "16MiB"),
        ],
    );
    let port = hosted.port();
    assert_ne!(port, 0, "the line names the port the system handed out");
    assert_eq!(
        port_as_the_gateway_reads_it(&hosted.lines),
        Some(port),
        "{:#?}",
        hosted.lines
    );
    TcpStream::connect(("127.0.0.1", port)).expect("the port named is the one listening");
    // reflow2's order: the open-file lines first, before any design is looked for (a raise, and a warning when
    // the limit is too low for the designs it may hold; whether either is said depends on the host's limits), then
    // what is under the folder and how it is served, then the caller rule, from the setting flo2.io sets, then the
    // listener's lines.
    let open_files = hosted
        .lines
        .iter()
        .take_while(|l| {
            l.starts_with("flo2-core: raised this server's open-file limit ")
                || l.starts_with("flo2-core: could not raise this server's open-file limit ")
                || l.starts_with("flo2-core: WARNING — this server may run out of file handles ")
        })
        .count();
    let served = &hosted.lines[open_files..];
    assert!(
        served[0].starts_with("flo2-core: WARNING — no designs found under "),
        "{:#?}",
        hosted.lines
    );
    assert!(served[1].starts_with("flo2-core: address a design as http://<addr>/g/<graph_id>/ ."));
    assert!(
        served[2].starts_with(
            "flo2-core: signatures are the caller's own — the trusted gateway `flo2.io` names the caller"
        ),
        "{:#?}",
        hosted.lines
    );
    // The size, read from its setting, reaches the protocol service, and the operator is told.
    assert!(
        hosted.lines.iter().any(|l| l
            == "flo2-core: this server takes at most 16777216 bytes (16 MiB) in one request \
                (--http-max-request-bytes; the default is 4 MiB)."),
        "{:#?}",
        hosted.lines
    );
    drop(hosted);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_request_for_no_design_is_not_found_and_nothing_is_written() {
    let root = folder("answer");
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    // An id the folder does not hold: 404, in reflow2's words, with no list and no wait.
    let unknown = post(port, "/g/0123456789abcdef/", OPENING);
    assert_eq!(unknown.status, 404, "{unknown:#?}");
    assert!(unknown.header("retry-after").is_none());
    assert_eq!(
        unknown.body,
        "flo2-core could not attach to design '0123456789abcdef': no design named `0123456789abcdef` is \
         registered here. A session names a design by its graph_id, and a filesystem path is not an alternative \
         route in — list what this server holds and name one of those.\n"
    );
    // A segment that climbs out of the folder is refused as reflow2 refuses it, as no such design.
    for climbing in ["/g/../", "/g/..", "/g/./"] {
        let refused = post(port, climbing, OPENING);
        assert_eq!(refused.status, 404, "{climbing}: {refused:#?}");
        assert!(
            refused
                .body
                .contains("is not a design id. Designs are named by graph_id, never by path"),
            "{climbing}: {refused:#?}"
        );
    }
    // Any other path: how a design is addressed, and no list of designs.
    let elsewhere = post(port, "/mcp", OPENING);
    assert_eq!(elsewhere.status, 404, "{elsewhere:#?}");
    assert_eq!(
        elsewhere.body,
        "flo2-core is serving SEVERAL designs here, so a request must name which one: POST to /g/<graph_id>/ \
         rather than to /mcp.\n\nA design is named by its graph_id, never by a filesystem path.\n"
    );
    assert_eq!(
        std::fs::read_dir(&root).unwrap().count(),
        0,
        "nothing was written into the folder"
    );
    drop(hosted);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn loopback_is_bound_when_named_another_address_only_when_named_and_a_port_alone_is_refused() {
    let root = folder("bind");
    // Loopback, named, is bound with no warning; and with no gateway named nobody can sign.
    let loopback = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    assert!(
        loopback.address.starts_with("127.0.0.1:"),
        "{}",
        loopback.address
    );
    assert_ne!(loopback.port(), 0);
    assert!(
        loopback
            .lines
            .iter()
            .any(|l| l.starts_with("flo2-core: WARNING — served for others")),
        "{:#?}",
        loopback.lines
    );
    assert!(
        !loopback
            .lines
            .iter()
            .any(|l| l.contains("reachable off this machine"))
    );
    drop(loopback);

    // A port alone names no host: reflow2 binds `--http` as given and refuses it, and so does this.
    let alone = run(
        &["--registry-root", root.to_str().unwrap(), "--http", "8900"],
        &[],
    );
    assert_eq!(alone.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&alone.stderr).lines().last(),
        Some("    invalid socket address"),
        "{}",
        String::from_utf8_lossy(&alone.stderr)
    );
    assert!(
        String::from_utf8_lossy(&alone.stderr)
            .contains("Error: could not bind 8900\n\nCaused by:\n"),
        "{}",
        String::from_utf8_lossy(&alone.stderr)
    );

    // Every address only when the operator names it, and then the operator is warned.
    let named = Hosted::start(&root, &["--http", "0.0.0.0:0"], &[]);
    assert!(named.address.starts_with("0.0.0.0:"), "{}", named.address);
    assert!(
        named
            .lines
            .iter()
            .any(|l| l.starts_with("flo2-core: WARNING — bound to 0.0.0.0:")
                && l.contains("which is reachable off this machine")),
        "{:#?}",
        named.lines
    );
    let answered = post(named.port(), "/g/0123456789abcdef/", OPENING);
    assert_eq!(answered.status, 404, "{answered:#?}");
    drop(named);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_bad_hosted_command_line_is_refused_before_anything_listens() {
    let root = folder("refused");
    let root_arg = root.to_str().unwrap();
    // A bad value: clap's refusal with reflow2's words, and 2.
    let bad = run(
        &[
            "--registry-root",
            root_arg,
            "--http",
            "127.0.0.1:0",
            "--http-max-request-bytes",
            "1KiB",
        ],
        &[],
    );
    assert_eq!(bad.status.code(), Some(2));
    let said = String::from_utf8_lossy(&bad.stderr);
    assert!(
        said.contains("\"1KiB\" is 1024 bytes, outside what this server accepts"),
        "{said}"
    );
    // A folder with no address, and an address with no folder: refused, and 1.
    let no_address = run(&["--registry-root", root_arg], &[]);
    assert_eq!(no_address.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&no_address.stderr).contains(
            "--registry-root serves SEVERAL designs and each is addressed as /g/<graph_id>/, so it needs --http"
        )
    );
    let no_folder = run(&["--http", "127.0.0.1:0"], &[]);
    assert_eq!(no_folder.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&no_folder.stderr)
            .contains("--http serves every design under one folder here")
    );
    // An address that cannot be bound is said, naming it.
    let unbound = run(
        &["--registry-root", root_arg, "--http", "not an address"],
        &[],
    );
    assert_eq!(unbound.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&unbound.stderr).contains("could not bind not an address"),
        "{}",
        String::from_utf8_lossy(&unbound.stderr)
    );
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_hosted_setting_is_refused_by_another_way_only_when_the_command_line_gives_it() {
    let dir = folder("settings");
    let place = dir.join("nothing").join(".flo2").join("graph");
    let place = place.to_str().unwrap();
    let read = [
        "--read-only",
        "--graph-path",
        place,
        "--call",
        "get_node",
        "--args",
        r#"{"id":"req:a"}"#,
    ];
    // flo2.io sets the first two for every program it starts. From the environment they are not the caller's word.
    let from_settings = run(
        &read,
        &[
            ("REFLOW2_TRUSTED_GATEWAY", "flo2.io"),
            ("REFLOW2_HTTP_MAX_REQUEST_BYTES", "16MiB"),
            ("REFLOW2_CHECKPOINT_DIR", dir.to_str().unwrap()),
        ],
    );
    let said = String::from_utf8_lossy(&from_settings.stderr);
    assert!(!said.contains("REFUSED rather than run"), "{said}");
    // Given on the command line, the gateway is refused by name, and nothing is opened.
    let mut given = read.to_vec();
    given.extend_from_slice(&["--http-trusted-gateway", "flo2.io"]);
    let refused = run(&given, &[]);
    assert_eq!(refused.status.code(), Some(1));
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(
        said.contains(
            "--call does not read --http-trusted-gateway, so this command was REFUSED rather than run with it \
             silently ignored. Nothing was opened and nothing was written."
        ),
        "{said}"
    );
    assert!(!dir.join("nothing").exists(), "nothing was made");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "rocksdb")]
#[test]
fn two_designs_in_one_folder_are_each_served_at_their_own_address_and_a_write_on_one_is_not_seen_on_the_other()
 {
    let (dir, root, run_dir) = root_and_run("two");
    let a = make(&root, "first", &run_dir);
    let b = make(&root, "second", &run_dir);
    let mut hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    assert!(
        hosted
            .lines
            .iter()
            .any(|l| l.contains(" serving 2 design(s) from ") && l.contains(&a) && l.contains(&b)),
        "{:#?}",
        hosted.lines
    );
    let port = hosted.port();
    let (on_a, opened_a) = Session::open(port, &format!("/g/{a}/"));
    let (on_b, opened_b) = Session::open(port, &format!("/g/{b}"));
    assert_eq!(opened_a["result"]["serverInfo"]["name"], "flo2-core");
    assert_eq!(opened_a["result"], opened_b["result"]);
    let tools_a = on_a.ask(2, "tools/list", json!({}));
    let tools_b = on_b.ask(2, "tools/list", json!({}));
    // Hosted, the list is exactly the one the program holds, which a person's own machine is sent too: each tool, in
    // its order, with every word of its entry.
    let program = callpath::Program::new(callpath::VERSION).expect("the call path");
    let built = serde_json::to_value(program.list_tools()).unwrap();
    assert_eq!(tools_a["result"]["tools"], built["tools"]);
    assert_eq!(tools_a["result"], tools_b["result"]);
    // Each address reaches its own design.
    assert_eq!(on_a.call(3, "design_identity", json!({}))["graph_id"], a);
    assert_eq!(on_b.call(3, "design_identity", json!({}))["graph_id"], b);
    let written = on_a.call(
        4,
        "add_requirement",
        json!({"id": "req:served-over-http", "name": "Served over HTTP",
               "statement": "A write at one design's address is read back there and nowhere else."}),
    );
    assert!(!written.is_null(), "{written}");
    let on_its_own = on_a.call(5, "get_node", json!({"id": "req:served-over-http"}));
    assert_eq!(on_its_own["node"]["graph_id"], a);
    assert_eq!(
        on_b.call(5, "get_node", json!({"id": "req:served-over-http"}))["node"],
        Value::Null,
        "not seen on the other"
    );
    // Each design was opened once, however many requests named it.
    assert_eq!(hosted.count(&format!("flo2-core: opened design {a}.")), 1);
    assert_eq!(hosted.count(&format!("flo2-core: opened design {b}.")), 1);
    drop(hosted);
    // The reply over HTTP is the reply the same tool gives from the shell on the same design.
    let store = root.join("first").join(".reflow2").join("graph");
    let shell = run(
        &[
            "--read-only",
            "--graph-path",
            store.to_str().unwrap(),
            "--call",
            "get_node",
            "--args",
            r#"{"id":"req:served-over-http"}"#,
        ],
        &[("XDG_RUNTIME_DIR", run_dir.to_str().unwrap())],
    );
    assert_eq!(shell.status.code(), Some(0), "{shell:?}");
    let from_the_shell: Value = serde_json::from_slice(&shell.stdout).unwrap();
    assert_eq!(from_the_shell, on_its_own);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "rocksdb")]
#[test]
fn an_unknown_id_a_real_design_outside_the_folder_and_a_climbing_path_are_no_such_design() {
    let (dir, root, run_dir) = root_and_run("unknown");
    let a = make(&root, "first", &run_dir);
    // A real design, beside the folder and not in it.
    let outside = make(&dir, "outside", &run_dir);
    let mut hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    for (path, id) in [
        (format!("/g/{outside}/"), outside.clone()),
        ("/g/first/".to_string(), "first".to_string()),
        (
            "/g/ffffffffffffffff/".to_string(),
            "ffffffffffffffff".to_string(),
        ),
    ] {
        let refused = post(port, &path, OPENING);
        assert_eq!(refused.status, 404, "{path}: {refused:#?}");
        assert!(
            refused.body.starts_with(&format!(
                "flo2-core could not attach to design '{id}': no design named `{id}` is registered here."
            )),
            "{path}: {refused:#?}"
        );
    }
    for climbing in ["/g/../", "/g/../outside/.reflow2/graph", "/g/./first"] {
        let refused = post(port, climbing, OPENING);
        assert_eq!(refused.status, 404, "{climbing}: {refused:#?}");
        assert!(refused.body.contains("is not a design id."), "{refused:#?}");
    }
    // Nothing was opened for any of them; the design in the folder still is, at its address.
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    assert_eq!(on_a.call(2, "design_identity", json!({}))["graph_id"], a);
    let opened: Vec<String> = hosted
        .said()
        .iter()
        .filter(|l| l.starts_with("flo2-core: opened design "))
        .cloned()
        .collect();
    assert_eq!(opened, [format!("flo2-core: opened design {a}.")]);
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "rocksdb")]
#[test]
fn at_the_limit_of_one_a_second_design_closes_the_first_when_it_is_not_held() {
    let (dir, root, run_dir) = root_and_run("limit");
    let a = make(&root, "first", &run_dir);
    let b = make(&root, "second", &run_dir);
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-max-open", "1"],
        &[],
    );
    let port = hosted.port();
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    assert_eq!(on_a.call(2, "design_identity", json!({}))["graph_id"], a);
    let (on_b, _) = Session::open(port, &format!("/g/{b}/"));
    assert_eq!(on_b.call(2, "design_identity", json!({}))["graph_id"], b);
    hosted.wait_for(
        |l| {
            l == format!("flo2-core: closed design {a} (to make room for {b}); 0 session(s) ended.")
        },
        "the first design closed to make room",
    );
    // The first session goes on: its next call opens its design again, closing the second.
    assert_eq!(on_a.call(3, "design_identity", json!({}))["graph_id"], a);
    hosted.wait_for(
        |l| {
            l == format!("flo2-core: closed design {b} (to make room for {a}); 0 session(s) ended.")
        },
        "the second design closed to make room",
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "rocksdb")]
#[test]
fn when_every_open_design_is_held_the_answer_is_503_with_a_wait_and_the_request_succeeds_when_sent_again()
 {
    let (dir, root, run_dir) = root_and_run("held");
    let a = make(&root, "first", &run_dir);
    let b = make(&root, "second", &run_dir);
    // A debug build's seam keeps `get_node` running, and its design held, for 3 seconds.
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-max-open", "1"],
        &[("FLO2_CORE_TEST_CALL_DELAY", "get_node=3000")],
    );
    let port = hosted.port();
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    on_a.call(
        2,
        "add_requirement",
        json!({"id": "req:held", "name": "Held", "statement": "A design is held until its reply is handed back."}),
    );
    // The slow call: its answer's first bytes leave as soon as it is queued, and its design stays held.
    let slow = {
        let on_a = on_a.clone();
        std::thread::spawn(move || on_a.call(3, "get_node", json!({"id": "req:held"})))
    };
    hosted.wait_for(
        |l| l == format!("flo2-core: a test holds `get_node` on design {a} for 3000 ms."),
        "the slow call running",
    );
    let busy = post(port, &format!("/g/{b}/"), OPENING);
    assert_eq!(busy.status, 503, "{busy:#?}");
    assert_eq!(busy.header("retry-after"), Some("5"));
    assert_eq!(
        busy.body,
        format!(
            "flo2-core could not serve design '{b}' right now: this server holds its limit of 1 open design(s) \
             and every one is serving a request right now — '{b}' was not opened. Try again in a few seconds; if \
             this keeps happening, raise --registry-max-open or run a second server.\n"
        )
    );
    // The slow call's reply arrives.
    let node = slow.join().expect("the slow call answers");
    assert_eq!(node["node"]["properties"]["name"], "Held", "{node}");
    // Sent again once the reply was handed back, the request succeeds, and the first design is closed for it.
    let (on_b, opened) = Session::open(port, &format!("/g/{b}/"));
    assert_eq!(opened["result"]["serverInfo"]["name"], "flo2-core");
    assert_eq!(on_b.call(2, "design_identity", json!({}))["graph_id"], b);
    hosted.wait_for(
        |l| {
            l == format!("flo2-core: closed design {a} (to make room for {b}); 0 session(s) ended.")
        },
        "the first design closed once its reply was handed back",
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "rocksdb")]
#[test]
fn a_failed_open_is_remembered_and_not_tried_again_within_30_seconds() {
    let (dir, root, run_dir) = root_and_run("failed");
    let good = make(&root, "good", &run_dir);
    let broken = make(&root, "broken", &run_dir);
    // The store is there and will not open: its CURRENT file names no manifest.
    let store = root.join("broken").join(".reflow2").join("graph");
    std::fs::remove_dir_all(&store).unwrap();
    std::fs::create_dir_all(&store).unwrap();
    std::fs::write(store.join("CURRENT"), "MANIFEST-999999\n").unwrap();
    let mut hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    let first = post(port, &format!("/g/{broken}/"), OPENING);
    assert_eq!(first.status, 503, "{first:#?}");
    assert_eq!(first.header("retry-after"), Some("30"));
    assert!(
        first.body.starts_with(&format!(
            "flo2-core could not serve design '{broken}' right now: the design at "
        )),
        "{first:#?}"
    );
    let again = post(port, &format!("/g/{broken}/"), OPENING);
    assert_eq!(again.status, 503, "{again:#?}");
    assert_eq!(again.body, first.body, "the same refusal, remembered");
    // What is printed is in order: once the good design's open is said, a second try at the broken one would
    // have been said before it.
    let (on_good, _) = Session::open(port, &format!("/g/{good}/"));
    assert_eq!(
        on_good.call(2, "design_identity", json!({}))["graph_id"],
        good
    );
    hosted.wait_for(
        |l| l == format!("flo2-core: opened design {good}."),
        "the good design opened",
    );
    assert_eq!(
        hosted.count(&format!("flo2-core: could not open design {broken} ")),
        1,
        "one open in 30 seconds: {:#?}",
        hosted.lines
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "rocksdb")]
#[test]
fn the_idle_sweep_closes_a_design_and_closing_it_ends_no_session() {
    let (dir, root, run_dir) = root_and_run("idle");
    let a = make(&root, "first", &run_dir);
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-idle", "1s"],
        &[],
    );
    assert!(
        hosted
            .lines
            .iter()
            .any(|l| l.contains("Designs open ON DEMAND, a design nobody uses for 1s is closed")),
        "{:#?}",
        hosted.lines
    );
    let port = hosted.port();
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    on_a.call(
        2,
        "add_requirement",
        json!({"id": "req:kept", "name": "Kept", "statement": "A session outlives the close of its design."}),
    );
    // The sweep runs every second, and closes the design once unused for 1 second.
    hosted.wait_for(
        |l| l == format!("flo2-core: closed design {a} (idle); 0 session(s) ended."),
        "the idle design closed",
    );
    // The same session, by the same id, is answered: its next call opens the design again.
    let read = on_a.call(3, "get_node", json!({"id": "req:kept"}));
    assert_eq!(read["node"]["properties"]["name"], "Kept", "{read}");
    hosted.wait_for(
        |l| l == format!("flo2-core: opened design {a}."),
        "the design opened again",
    );
    assert_eq!(hosted.count(&format!("flo2-core: opened design {a}.")), 2);
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_probes_answer_first_as_reflow2_answers_them_whatever_host_is_named() {
    let root = folder("probes");
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    // Alive, and ready, even to a host no allowlist names, as an orchestrator probes by an address of its own.
    let alive = send_as_written(
        port,
        "GET /healthz HTTP/1.1\r\nHost: pod-10-0-0-7.example\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(alive.status, 200, "{alive:#?}");
    assert_eq!(alive.body, "alive\n");
    assert_eq!(alive.header("cache-control"), Some("no-store"));
    assert_eq!(alive.header("x-content-type-options"), Some("nosniff"));
    let ready = send_as_written(
        port,
        "GET /readyz HTTP/1.1\r\nHost: pod-10-0-0-7.example\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(ready.status, 200, "{ready:#?}");
    let lines: Vec<&str> = ready.body.lines().collect();
    assert_eq!(lines.len(), 4, "{ready:#?}");
    assert_eq!(lines[0], "ready: the design is served");
    assert!(lines[1].starts_with("open files: "), "{ready:#?}");
    assert_eq!(lines[2], "views held: 0");
    assert_eq!(
        lines[3],
        "designs open: 0 of 64; calls being answered: 0 of 128, 0 waiting for room; memory the stores share: 0 of 128 \
         MiB"
    );
    assert!(ready.header("x-reflow2-open-files").is_some(), "{ready:#?}");
    assert!(
        ready.header("x-reflow2-open-file-limit").is_some(),
        "{ready:#?}"
    );
    let head = send_as_written(
        port,
        "HEAD /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(head.status, 200, "{head:#?}");
    // Any other method at a probe's address goes through the door like any request: the host gate, then the address.
    let posted = send_as_written(
        port,
        "POST /readyz HTTP/1.1\r\nHost: pod-10-0-0-7.example\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(posted.status, 403, "{posted:#?}");
    let posted = post(port, "/healthz", OPENING);
    assert_eq!(posted.status, 404, "{posted:#?}");
    assert!(
        posted.body.contains("rather than to /healthz."),
        "{posted:#?}"
    );
    drop(hosted);
    std::fs::remove_dir_all(&root).unwrap();
}

/// Interface 12, section 5: an answer given before the request's body is read reaches the one who sent it, whatever is
/// still on its way, and says that the connection closes, so nothing more is sent on it. Every layer that answers so
/// is asked, with a body far larger than what the system holds on its way. A client that sends its whole request
/// before it reads the answer, as most do, met a reset instead of the answer, and sent its next request on a
/// connection already closed.
#[test]
fn an_answer_given_before_the_body_is_read_arrives_and_says_the_connection_closes() {
    let root = folder("early");
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--http-max-request-bytes", "64KiB"],
        &[],
    );
    let port = hosted.port();
    let here = format!("Host: 127.0.0.1:{port}\r\n");
    let big = "x".repeat(8 << 20);
    let stated = format!("Content-Length: {}\r\n\r\n{big}", big.len());
    let grown = format!(
        "Transfer-Encoding: chunked\r\n\r\n{:x}\r\n{big}\r\n0\r\n\r\n",
        big.len()
    );
    for (what, status, says, request) in [
        (
            "a host not listed",
            403,
            "rebound.example",
            format!("POST /g/a/ HTTP/1.1\r\nHost: rebound.example\r\n{stated}"),
        ),
        (
            "no host",
            400,
            "no Host header",
            format!("POST /g/a/ HTTP/1.1\r\n{stated}"),
        ),
        (
            "a length stated over the limit",
            413,
            "Request too large",
            format!("POST /g/a/ HTTP/1.1\r\n{here}{stated}"),
        ),
        (
            "a body that grows past the limit",
            413,
            "Request too large",
            format!("POST /g/a/ HTTP/1.1\r\n{here}{grown}"),
        ),
        (
            "a body on a method whose body is not read",
            404,
            "",
            format!("DELETE /nowhere HTTP/1.1\r\n{here}{stated}"),
        ),
        (
            "a head larger than the program reads",
            431,
            "",
            format!("GET /healthz HTTP/1.1\r\n{here}X-Large: {big}\r\n\r\n"),
        ),
        (
            "a probe with a body",
            200,
            "",
            format!("GET /healthz HTTP/1.1\r\n{here}{stated}"),
        ),
    ] {
        // Several times, since what was lost was lost most times and not always.
        for _ in 0..5 {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            for set in [TcpStream::set_read_timeout, TcpStream::set_write_timeout] {
                set(&stream, Some(Duration::from_secs(60))).unwrap();
            }
            stream
                .write_all(request.as_bytes())
                .unwrap_or_else(|e| panic!("{what}: the whole request is taken: {e}"));
            let mut got = Vec::new();
            stream
                .read_to_end(&mut got)
                .unwrap_or_else(|e| panic!("{what}: the answer is read to its end: {e}"));
            let got = String::from_utf8_lossy(&got);
            let (head, body) = got.split_once("\r\n\r\n").unwrap();
            assert!(
                head.starts_with(&format!("HTTP/1.1 {status} ")),
                "{what}: {got}"
            );
            assert!(body.contains(says), "{what}: {got}");
            assert!(
                head.to_ascii_lowercase().contains("\r\nconnection: close"),
                "{what} says that the connection closes: {got}"
            );
        }
    }
    // A client that asks before it sends a body is told no, and is not told to go on.
    let asked = send_as_written(
        port,
        &format!(
            "POST /g/a/ HTTP/1.1\r\n{here}Expect: 100-continue\r\nContent-Length: {}\r\n\r\n",
            big.len()
        ),
    );
    assert_eq!(asked.status, 413, "{asked:#?}");
    // A request read whole keeps its connection when it is refused: a second one on it is answered too.
    let small = format!("POST /nowhere HTTP/1.1\r\n{here}Content-Length: 2\r\n");
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .unwrap();
    stream
        .write_all(format!("{small}\r\n{{}}{small}Connection: close\r\n\r\n{{}}").as_bytes())
        .unwrap();
    let mut both = String::new();
    stream.read_to_string(&mut both).unwrap();
    assert_eq!(both.matches("HTTP/1.1 404 ").count(), 2, "{both}");
    assert_eq!(
        both.to_ascii_lowercase()
            .matches("connection: close")
            .count(),
        1,
        "only the second, which asked for it: {both}"
    );
}

/// Interface 12, section 10: a request over the size limit is answered 413 and reaches no design; and the host gate,
/// the address and the gateway's id rule answer before any design is found or opened.
#[cfg(feature = "rocksdb")]
#[test]
fn a_host_not_listed_no_host_an_over_size_request_and_a_bad_id_are_refused_before_any_design_is_opened()
 {
    let (dir, root, run_dir) = root_and_run("layers");
    let a = make(&root, "first", &run_dir);
    let mut hosted = Hosted::start(
        &root,
        &[
            "--http",
            "127.0.0.1:0",
            "--http-allow-host",
            "engine.example",
            "--http-max-request-bytes",
            "64KiB",
        ],
        &[],
    );
    let port = hosted.port();
    let address = format!("/g/{a}/");
    let headers =
        "Content-Type: application/json\r\nAccept: application/json, text/event-stream\r\n";
    // 2. A host not listed: 403, naming it, the hosts allowed and the flag.
    let elsewhere = send_as_written(
        port,
        &format!(
            "POST {address} HTTP/1.1\r\nHost: rebound.example:8900\r\n{headers}Content-Length: {}\r\nConnection: \
             close\r\n\r\n{OPENING}",
            OPENING.len()
        ),
    );
    assert_eq!(elsewhere.status, 403, "{elsewhere:#?}");
    assert!(
        elsewhere.body.starts_with(
            "flo2-core refused this request: it is addressed to Host \"rebound.example:8900\", and this server \
             answers only the hosts it was told to: localhost, 127.0.0.1, ::1, engine.example.\n\nTo let requests \
             addressed to that name in, restart the server with:\n\n    --http-allow-host rebound.example\n"
        ),
        "{elsewhere:#?}"
    );
    hosted.wait_for(
        |l| {
            l.starts_with(
                "flo2-core: refused a request addressed to Host \"rebound.example:8900\" (403)",
            )
        },
        "the refused host logged",
    );
    // A host named by `--http-allow-host` passes, on any port.
    let named = send_as_written(
        port,
        &format!(
            "POST /g/ffffffffffffffff/ HTTP/1.1\r\nHost: Engine.Example:443\r\n{headers}Content-Length: \
             {}\r\nConnection: close\r\n\r\n{OPENING}",
            OPENING.len()
        ),
    );
    assert_eq!(named.status, 404, "{named:#?}");
    // No host: 400.
    let no_host = send_as_written(
        port,
        &format!(
            "POST {address} HTTP/1.1\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{OPENING}",
            OPENING.len()
        ),
    );
    assert_eq!(no_host.status, 400, "{no_host:#?}");
    assert_eq!(
        no_host.body,
        "flo2-core refused this request: it carries no Host header.\n"
    );
    // 3. A length stated over the limit: 413 at once, in reflow2's words, with nothing of the body sent or read.
    let over = send_as_written(
        port,
        &format!(
            "POST {address} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{headers}Content-Length: 65537\r\nConnection: \
             close\r\n\r\n"
        ),
    );
    assert_eq!(over.status, 413, "{over:#?}");
    assert_eq!(
        over.body,
        "Request too large: this server takes at most 65536 bytes (0.06 MiB) in one request, and this one was \
         larger, so nothing in it was read. An operator raises the limit with --http-max-request-bytes <SIZE> or \
         REFLOW2_HTTP_MAX_REQUEST_BYTES=<SIZE> (for example 16MiB, up to 512MiB). A caller sends less at once: a \
         smaller document, or the same records in parts."
    );
    // The size comes before the address: an over-size request to no design is 413 too.
    let over_nowhere = send_as_written(
        port,
        &format!(
            "POST /mcp HTTP/1.1\r\nHost: localhost\r\n{headers}Content-Length: 70000\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(over_nowhere.status, 413, "{over_nowhere:#?}");
    // 4. An id outside the gateway's rule is not looked up, and is answered as reflow2 answers an id it does not
    // hold; an id the folder does not hold, likewise.
    let too_long = "a".repeat(129);
    for id in [too_long.as_str(), "has.a.dot", "ffffffffffffffff"] {
        let refused = post(port, &format!("/g/{id}/"), OPENING);
        assert_eq!(refused.status, 404, "{id}: {refused:#?}");
        assert!(
            refused.body.starts_with(&format!(
                "flo2-core could not attach to design '{id}': no design named `{id}` is registered here."
            )),
            "{id}: {refused:#?}"
        );
    }
    // Past every layer, the design is opened, once; what is printed is in order, so an open for any refusal above
    // would have been said before this one.
    let (on_a, _) = Session::open(port, &address);
    assert_eq!(on_a.call(2, "design_identity", json!({}))["graph_id"], a);
    hosted.wait_for(
        |l| l == format!("flo2-core: opened design {a}."),
        "the design opened",
    );
    let opens: Vec<String> = hosted
        .said()
        .iter()
        .filter(|l| l.contains(" opened design ") || l.contains("could not open design"))
        .cloned()
        .collect();
    assert_eq!(
        opens,
        [format!("flo2-core: opened design {a}.")],
        "{:#?}",
        hosted.lines
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Interface 12, section 5, layer 5 (choice R5): past the calls at once, a request waits up to 5 seconds for room,
/// then is answered 503 with a wait of 5 seconds, and is answered when sent again.
#[cfg(feature = "rocksdb")]
#[test]
fn past_the_calls_at_once_a_request_waits_5_seconds_then_is_told_to_wait_and_is_answered_when_sent_again()
 {
    let (dir, root, run_dir) = root_and_run("calls");
    let a = make(&root, "first", &run_dir);
    let b = make(&root, "second", &run_dir);
    // A debug build's seam keeps `get_node` running, and its room taken, for 7 seconds.
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--calls-at-once", "1"],
        &[("FLO2_CORE_TEST_CALL_DELAY", "get_node=7000")],
    );
    let port = hosted.port();
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    let slow = {
        let on_a = on_a.clone();
        std::thread::spawn(move || on_a.call(2, "get_node", json!({"id": "req:none"})))
    };
    hosted.wait_for(
        |l| l == format!("flo2-core: a test holds `get_node` on design {a} for 7000 ms."),
        "the slow call running",
    );
    // A request for another design, past the one call at once: it waits for room, then is told to wait.
    let asked = std::time::Instant::now();
    let full = post(port, &format!("/g/{b}/"), OPENING);
    let waited = asked.elapsed();
    assert_eq!(full.status, 503, "{full:#?}");
    assert_eq!(full.header("retry-after"), Some("5"));
    assert_eq!(
        full.body,
        format!(
            "flo2-core could not serve design '{b}' right now: this server is answering its limit of 1 call(s) at \
             once, and no room came within 5 seconds — '{b}' was not reached. Try again in a few seconds; if this \
             keeps happening, raise --calls-at-once or run a second server.\n"
        )
    );
    assert!(
        waited >= Duration::from_millis(4900) && waited < Duration::from_secs(7),
        "it waited {waited:?}"
    );
    // The design of the request given no room was not opened: a host refused now is logged after anything said
    // before it, so once that line is read, an open of the other design would have been read too.
    let marker = send_as_written(
        port,
        "GET /mcp HTTP/1.1\r\nHost: marker.example\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(marker.status, 403, "{marker:#?}");
    hosted.wait_for(
        |l| l.starts_with("flo2-core: refused a request addressed to Host \"marker.example\""),
        "the marker line",
    );
    assert_eq!(
        hosted.count(&format!("flo2-core: opened design {b}.")),
        0,
        "{:#?}",
        hosted.lines
    );
    // The slow call's reply arrives, and the request sent again is answered.
    slow.join().expect("the slow call answers");
    let (on_b, _) = Session::open(port, &format!("/g/{b}/"));
    assert_eq!(on_b.call(2, "design_identity", json!({}))["graph_id"], b);
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Settled on 2026-12-21: a session belongs to the design address it was opened at. Its id sent to another design's
/// address is not known there, 404 in rmcp's words, as reflow2, with a table of sessions for each design, answers
/// it; a close sent there closes nothing, and since rmcp 3.17.0 (2026-12-22) is answered 404 too, where it was
/// answered 202 as if it had closed something.
#[cfg(feature = "rocksdb")]
#[test]
fn a_session_is_known_only_at_the_design_address_it_was_opened_at() {
    let (dir, root, run_dir) = root_and_run("sessions");
    let a = make(&root, "first", &run_dir);
    let b = make(&root, "second", &run_dir);
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    let at_b = format!("/g/{b}/");
    let call = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                      "params": {"name": "design_identity", "arguments": {}}})
    .to_string();
    let elsewhere = on_a.send_to("POST", &at_b, &call);
    assert_eq!(elsewhere.status, 404, "{elsewhere:#?}");
    assert_eq!(elsewhere.body, "Not Found: Session not found");
    let stream_elsewhere = on_a.send_to("GET", &at_b, "");
    assert_eq!(stream_elsewhere.status, 404, "{stream_elsewhere:#?}");
    assert_eq!(stream_elsewhere.body, "Not Found: Session not found");
    // A close sent to the other address closes nothing: the session goes on at its own.
    let closed_elsewhere = on_a.send_to("DELETE", &at_b, "");
    assert_eq!(closed_elsewhere.status, 404, "{closed_elsewhere:#?}");
    assert_eq!(closed_elsewhere.body, "Not Found: Session not found");
    assert_eq!(on_a.call(3, "design_identity", json!({}))["graph_id"], a);
    // At its own address, in either form of the address, it is known; closed there, it is gone.
    let other_form = on_a.send_to("POST", &format!("/g/{a}"), &call);
    assert_eq!(other_form.status, 200, "{other_form:#?}");
    let closed = on_a.send_to("DELETE", &on_a.path, "");
    assert_eq!(closed.status, 202, "{closed:#?}");
    let gone = on_a.send_to("POST", &on_a.path, &call);
    assert_eq!(gone.status, 404, "{gone:#?}");
    assert_eq!(gone.body, "Not Found: Session not found");
    let closed_again = on_a.send_to("DELETE", &on_a.path, "");
    assert_eq!(closed_again.status, 404, "{closed_again:#?}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// An answer already sent is given again to a client that lost it, asked by the last event it read, for as long as
/// `--replies-kept` says: a minute unless set, as rmcp and reflow2 have it, and not at all with 0, which is an empty
/// stream. The calls themselves are answered alike.
#[cfg(feature = "rocksdb")]
#[test]
fn an_answer_already_sent_is_given_again_for_as_long_as_it_is_kept() {
    for (told, kept) in [(&[][..], true), (&["--replies-kept", "0"][..], false)] {
        let (dir, root, run_dir) = root_and_run("answerskept");
        let id = make(&root, "first", &run_dir);
        let args = [&["--http", "127.0.0.1:0"], told].concat();
        let hosted = Hosted::start(&root, &args, &[]);
        let port = hosted.port();
        let (session, _) = Session::open(port, &format!("/g/{id}/"));
        let call = json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
                          "params": {"name": "design_identity", "arguments": {}}});
        let answered = session.send(&call);
        assert_eq!(data(&answered.answer(7))["graph_id"], id);
        // The stream's first event holds nothing but its id: a client that read that far lost the answer.
        let first = answered
            .body
            .lines()
            .find_map(|line| line.strip_prefix("id:"))
            .expect("the first event has an id")
            .trim();
        let again = send(
            port,
            "GET",
            &session.path,
            &[
                ("Mcp-Session-Id", &session.id),
                ("MCP-Protocol-Version", VERSION),
                ("Last-Event-ID", first),
            ],
            "",
        );
        assert_eq!(again.status, 200, "{again:#?}");
        if kept {
            assert_eq!(again.answer(7), answered.answer(7));
        } else {
            assert!(again.messages().is_empty(), "{again:#?}");
        }
        drop(hosted);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// What rmcp 3.17.0 refuses and 3.12.1 took (2026-12-22), each by the protocol's own words: a tool's arguments sent
/// as null, which its schema of `tools/call` does not allow, and a session's or a version's header sent twice, which
/// two readers of one request could read two ways. A call that leaves its arguments out is answered as before, in a
/// session and in the version of 2026-07-28, where each call stands alone.
#[cfg(feature = "rocksdb")]
#[test]
fn null_arguments_and_a_header_sent_twice_are_refused_and_arguments_left_out_are_not() {
    let (dir, root, run_dir) = root_and_run("notallowed");
    let id = make(&root, "first", &run_dir);
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    let path = format!("/g/{id}/");
    let (session, _) = Session::open(port, &path);
    let left_out = session.ask(2, "tools/call", json!({"name": "design_identity"}));
    assert_eq!(data(&left_out)["graph_id"], id);
    let null = session.ask(
        3,
        "tools/call",
        json!({"name": "design_identity", "arguments": null}),
    );
    assert_eq!(null["error"]["code"], -32602, "{null}");
    assert_eq!(
        null["error"]["data"]["detail"], "null value not allowed for field `arguments`",
        "{null}"
    );

    // Each call standing alone: no session, and the version, the method and the tool named in the headers too.
    let alone = |request: u64, params: Value| {
        let mut params = params;
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {"name": "a test", "version": "1"},
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        send(
            port,
            "POST",
            &path,
            &[
                ("MCP-Protocol-Version", "2026-07-28"),
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", "design_identity"),
            ],
            &json!({"jsonrpc": "2.0", "id": request, "method": "tools/call", "params": params})
                .to_string(),
        )
    };
    let answered = alone(4, json!({"name": "design_identity"}));
    assert_eq!(answered.status, 200, "{answered:#?}");
    assert_eq!(answered.header("mcp-session-id"), None, "{answered:#?}");
    let answered = answered.answer(4);
    assert_eq!(data(&answered)["graph_id"], id);
    assert_eq!(answered["result"]["resultType"], "complete", "{answered}");
    let null = alone(5, json!({"name": "design_identity", "arguments": null}));
    assert_eq!(null.answer(5)["error"]["code"], -32602, "{null:#?}");

    let call = json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call",
                      "params": {"name": "design_identity", "arguments": {}}})
    .to_string();
    let twice = |name: &str, value: &str| {
        send(
            port,
            "POST",
            &path,
            &[
                ("Mcp-Session-Id", &session.id),
                ("MCP-Protocol-Version", VERSION),
                (name, value),
            ],
            &call,
        )
    };
    let two_sessions = twice("Mcp-Session-Id", &session.id);
    assert_eq!(two_sessions.status, 400, "{two_sessions:#?}");
    assert_eq!(
        two_sessions.body,
        "Bad Request: duplicate Mcp-Session-Id header"
    );
    let two_versions = twice("MCP-Protocol-Version", VERSION);
    assert_eq!(two_versions.status, 400, "{two_versions:#?}");
    let said: Value = serde_json::from_str(&two_versions.body).unwrap();
    assert_eq!(
        (&said["id"], &said["error"]["message"]),
        (&json!(6), &json!("duplicate MCP-Protocol-Version header")),
        "{said}"
    );
    // The session goes on after each refusal.
    assert_eq!(
        session.call(7, "design_identity", json!({}))["graph_id"],
        id
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What rmcp answers otherwise since 3.17.1 (2027-01-01): in the version of 2026-07-28 a notification need not name its
/// method in a header, which the protocol asks of requests alone, and one named otherwise than its body is still refused;
/// and the last event read, sent twice, is refused as a session's header is.
#[cfg(feature = "rocksdb")]
#[test]
fn a_notification_need_not_name_its_method_in_a_header_and_the_last_event_is_sent_once() {
    let (dir, root, run_dir) = root_and_run("notices");
    let id = make(&root, "first", &run_dir);
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    let path = format!("/g/{id}/");
    let told = json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {
        "requestId": 1,
        "_meta": {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {"name": "a test", "version": "1"},
            "io.modelcontextprotocol/clientCapabilities": {},
        },
    }})
    .to_string();
    let tell = |method: &[(&str, &str)]| {
        let version = [("MCP-Protocol-Version", "2026-07-28")];
        send(port, "POST", &path, &[&version, method].concat(), &told)
    };
    for method in [&[][..], &[("Mcp-Method", "notifications/cancelled")][..]] {
        let taken = tell(method);
        assert_eq!(taken.status, 202, "{method:?}: {taken:#?}");
    }
    let otherwise = tell(&[("Mcp-Method", "tools/list")]);
    assert_eq!(otherwise.status, 400, "{otherwise:#?}");

    let (session, _) = Session::open(port, &path);
    let twice = send(
        port,
        "GET",
        &path,
        &[
            ("Mcp-Session-Id", &session.id),
            ("MCP-Protocol-Version", VERSION),
            ("Last-Event-ID", "0"),
            ("Last-Event-ID", "0"),
        ],
        "",
    );
    assert_eq!(twice.status, 400, "{twice:#?}");
    assert!(
        twice.body.starts_with("Bad Request: duplicate ")
            && twice.body.to_lowercase().contains("last-event-id"),
        "{twice:#?}"
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// As reflow2 0.105.0 does after an import gives an empty design the document's id: the design stays open under the
/// address it was opened at and answers there until it is closed; the new address cannot open the store the old one
/// holds, 503 with a wait of 30 seconds, remembered; once the design is closed the old address is no such design,
/// and the design is found under its new id.
#[cfg(feature = "rocksdb")]
#[test]
fn after_an_import_gives_a_design_a_new_id_the_old_address_answers_until_the_design_closes() {
    let (dir, root, run_dir) = root_and_run("renamed");
    let old = make(&root, "first", &run_dir);
    let new = "abcdabcdabcdabcd";
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-idle", "3s"],
        &[],
    );
    let port = hosted.port();
    let (on_old, _) = Session::open(port, &format!("/g/{old}/"));
    let imported = on_old.call(
        2,
        "import_graph",
        json!({"document": {"graph_id": new, "nodes": [
            {"node_type": "Requirement", "node_id": "req:moved",
             "properties": {"name": "Moved", "statement": "Imported under another id."}}]}}),
    );
    assert_eq!(imported["adopted_identity"], new, "{imported}");
    // The identity file beside the store now names the new id.
    let file =
        std::fs::read_to_string(root.join("first").join(".reflow2").join("graph.id.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&file).unwrap()["graph_id"],
        new
    );
    // The old address goes on answering, on the same design.
    let read = on_old.call(3, "get_node", json!({"id": "req:moved"}));
    assert_eq!(read["node"]["properties"]["name"], "Moved", "{read}");
    // The new address finds the design, and cannot open the store its old address holds: try again in 30 seconds.
    let held = post(port, &format!("/g/{new}/"), OPENING);
    assert_eq!(held.status, 503, "{held:#?}");
    assert_eq!(held.header("retry-after"), Some("30"));
    assert!(
        held.body.starts_with(&format!(
            "flo2-core could not serve design '{new}' right now: "
        )),
        "{held:#?}"
    );
    // Once the design is closed, the old address is no such design.
    hosted.wait_for(
        |l| l == format!("flo2-core: closed design {old} (idle); 0 session(s) ended."),
        "the design closed",
    );
    let gone = on_old.send(&json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
                                   "params": {"name": "design_identity", "arguments": {}}}));
    assert_eq!(gone.status, 404, "{gone:#?}");
    assert!(
        gone.body.starts_with(&format!(
            "flo2-core could not attach to design '{old}': no design named `{old}` is registered here."
        )),
        "{gone:#?}"
    );
    // The failed open of the new address is remembered for its 30 seconds, as in reflow2.
    let remembered = post(port, &format!("/g/{new}/"), OPENING);
    assert_eq!(remembered.status, 503, "{remembered:#?}");
    assert_eq!(remembered.body, held.body);
    drop(hosted);
    // Started again, the design is served under its new id, and the old one is no such design.
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let port = hosted.port();
    let (on_new, _) = Session::open(port, &format!("/g/{new}/"));
    assert_eq!(
        on_new.call(2, "design_identity", json!({}))["graph_id"],
        new
    );
    let read = on_new.call(3, "get_node", json!({"id": "req:moved"}));
    assert_eq!(read["node"]["properties"]["name"], "Moved", "{read}");
    assert_eq!(post(port, &format!("/g/{old}/"), OPENING).status, 404);
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The gateway's line in the opening text, in reflow2 0.105.0's words (`caller.rs`, `handshake_note`).
#[cfg(feature = "rocksdb")]
const BEHIND_THE_GATEWAY: &str = "🔏 SERVED FOR OTHERS BEHIND A TRUSTED GATEWAY (`flo2.io`), which names the caller \
     on each call. Every signature a call writes (AUTHORED_BY, author or approver) is the caller's own: one naming \
     anyone else is REFUSED, and nothing is written. Sign as yourself.\n\n";

/// The line with no gateway named, in reflow2 0.105.0's words.
#[cfg(feature = "rocksdb")]
const WITHOUT_KNOWING_WHO: &str = "🔏 SERVED FOR OTHERS (`--registry-root` serves designs for other people) WITHOUT \
     KNOWING WHO IS CALLING: reads and proposals work, and nothing can be signed or settled (an approver, an \
     accepted or deferred decision, a requirement past proposed, a rule's `enforced`) — each is REFUSED, and \
     nothing is written.\n\n";

/// Two people the design knows, written by a call that names nobody, as a proposal.
#[cfg(feature = "rocksdb")]
fn two_people(session: &Session) {
    session.call(
        90,
        "create_nodes",
        json!({"nodes": [
            {"node_type": "Contributor", "id": "who:ann", "props": {"name": "Ann"}},
            {"node_type": "Contributor", "id": "who:bo", "props": {"name": "Bo"}}]}),
    );
}

/// Several callers over one connection, as flo2.io's gateway sends them: `loop_status` tells each what it did itself (the
/// owner's word of 2026-12-28), and a call that names no seat what the connection's own calls did.
#[cfg(feature = "rocksdb")]
#[test]
fn behind_the_gateway_each_seat_is_told_its_own_reads_and_writes() {
    let (dir, root, run_dir) = root_and_run("counted-apart");
    let a = make(&root, "first", &run_dir);
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    // One write that names no seat.
    two_people(&session);
    let by = |who: &str, seat: &str| json!({"reflow2/writes_for": who, "reflow2/seat": seat});
    let (first, second) = (by("who:ann", "seat-1"), by("who:bo", "seat-2"));
    let write = json!({"id": "req:one", "name": "One", "statement": "One valve is brass."});
    data(&session.call_with(2, "add_requirement", write, first.clone()));
    for n in 3..6 {
        data(&session.call_with(n, "get_node", json!({"id": "req:one"}), first.clone()));
    }
    let told = |n: u64, meta: Value| {
        let status = data(&session.call_with(n, "loop_status", json!({}), meta));
        let of = &status["session"];
        (
            of["reads"].clone(),
            of["writes"].clone(),
            of["counted"].clone(),
            of["note"].clone(),
        )
    };
    // This is the second's first call, and its note is about it, not about a server that others have called. A call is
    // counted once it is answered, as in reflow2.
    let (reads, writes, counted, note) = told(6, second.clone());
    assert_eq!((reads, writes, counted), (json!(0), json!(0), json!(false)));
    let note = note.as_str().unwrap();
    assert!(
        note.starts_with("this connection has carried at most one call of this caller"),
        "{note}"
    );
    assert_eq!(
        told(7, first),
        (json!(3), json!(1), json!(true), json!(null))
    );
    // The second's own two readings before, and nothing of the first's.
    told(8, second.clone());
    assert_eq!(
        told(9, second),
        (json!(2), json!(0), json!(true), json!(null))
    );
    let (reads, writes, ..) = told(10, json!({}));
    assert_eq!((reads, writes), (json!(0), json!(1)));
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Interface 12, sections 3 and 4, behind the trusted gateway: the caller is the one the call's metadata names, its
/// seat and the design's owners are taken, and a signature naming anyone else is refused in reflow2's words with
/// nothing written. The opening says so, in reflow2's words, with the gateway's name flo2.io's upgrade check reads.
#[cfg(feature = "rocksdb")]
#[test]
fn behind_the_gateway_the_caller_is_the_one_it_names_and_a_signature_naming_another_is_refused() {
    let (dir, root, run_dir) = root_and_run("gateway");
    let a = make(&root, "first", &run_dir);
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let (session, opened) = Session::open(hosted.port(), &format!("/g/{a}/"));
    let opening = opened["result"]["instructions"].as_str().unwrap();
    assert!(opening.starts_with(BEHIND_THE_GATEWAY), "{opening}");
    assert!(opening.contains("BEHIND A TRUSTED GATEWAY (`flo2.io`)"));
    two_people(&session);
    let ann = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "seat-1",
                     "reflow2/design_owners": ["who:ann"]});
    // The caller signs as themself, and the write is credited to them.
    let signed = session.call_with(
        2,
        "add_requirement",
        json!({"id": "req:signed", "name": "Signed by its caller",
               "statement": "A requirement the caller settles carries the caller's own signature.",
               "status": "accepted", "approver": "who:ann"}),
        ann.clone(),
    );
    data(&signed);
    let read = data(&session.call_with(
        3,
        "get_node",
        json!({"id": "req:signed", "include_edges": true}),
        ann.clone(),
    ))
    .to_string();
    assert!(
        read.contains("who:ann") && !read.contains("who:bo"),
        "{read}"
    );
    // The seat the gateway named is the session's.
    let status = data(&session.call_with(4, "loop_status", json!({}), ann.clone()));
    assert_eq!(status["session"]["seat"], "seat-1", "{status}");
    // The owners it named are the design's for this call: a decision for one of them lands as the owner's to move,
    // and for anyone else as a question for the owner.
    let for_the_owner = data(&session.call_with(
        5,
        "add_decision",
        json!({"id": "dec:for-the-owner", "name": "Asked by the owner", "decision": "Valves are brass.",
               "no_relation_note": "Searched valves; nothing near."}),
        ann.clone(),
    ));
    assert!(
        for_the_owner
            .to_string()
            .contains("only the owner's word moves it"),
        "{for_the_owner}"
    );
    let not_the_owner =
        json!({"reflow2/writes_for": "who:bo", "reflow2/design_owners": ["who:ann"]});
    let for_another = data(&session.call_with(
        6,
        "add_decision",
        json!({"id": "dec:not-the-owner", "name": "Asked by another", "decision": "Pipes are copper.",
               "no_relation_note": "Searched pipes; nothing near."}),
        not_the_owner,
    ));
    assert!(
        for_another
            .to_string()
            .contains("this call was made for nobody who owns this design"),
        "{for_another}"
    );
    // A signature naming another is refused, in reflow2's words, and nothing is written.
    let refused = refusal(&session.call_with(
        7,
        "add_requirement",
        json!({"id": "req:for-another", "name": "Signed for another",
               "statement": "A requirement approved in someone else's name.",
               "status": "accepted", "approver": "who:bo"}),
        ann.clone(),
    ));
    assert!(
        refused.contains(
            "REFUSED, and nothing was written: this call is who:ann's (the trusted gateway `flo2.io` named them on \
             this call in _meta[\"reflow2/writes_for\"]), and it would record an AUTHORED_BY naming who:bo"
        ),
        "{refused}"
    );
    let link = refusal(&session.call_with(
        8,
        "authored_by",
        json!({"from_id": "req:signed", "contributor_id": "who:bo", "role": "author"}),
        ann.clone(),
    ));
    assert!(
        link.contains("an AUTHORED_BY on 'req:signed' naming who:bo")
            && link.contains("someone else's name"),
        "{link}"
    );
    let read =
        data(&session.call_with(9, "get_node", json!({"id": "req:for-another"}), ann.clone()));
    assert_eq!(read["node"], Value::Null, "nothing was written: {read}");
    let signed = data(&session.call_with(
        10,
        "get_node",
        json!({"id": "req:signed", "include_edges": true}),
        ann,
    ))
    .to_string();
    assert!(!signed.contains("who:bo"), "{signed}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Interface 8, section 8, and the named difference of interface 10, section 8 (build 8, step 2): a design of the
/// folder pins another of it at its address, and the pinned design is read through the finder, as the gateway's list
/// on each call allows. Listed, the declaration takes its fingerprint and `upstream_status` says it is unchanged,
/// then moved once it has been written to; not listed, it is not looked at, and the finding says why. A search names
/// it as not searched either way.
#[cfg(feature = "rocksdb")]
#[test]
fn a_pinned_design_is_read_when_the_gateway_lists_it_and_said_not_to_have_been_when_it_does_not() {
    let (dir, root, run_dir) = root_and_run("pinned");
    let a = make(&root, "first", &run_dir);
    let b = make(&root, "second", &run_dir);
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    let (other, _) = Session::open(hosted.port(), &format!("/g/{b}/"));
    let both = json!({"reflow2/readable_graph_ids": [a, b]});
    let one = json!({"reflow2/readable_graph_ids": [a]});
    let address = format!("https://designs.example/g/{b}/mcp");
    let declared = data(&session.call_with(
        2,
        "external_dependency",
        json!({"id": "dep:b", "name": "valve", "source": "https://designs.example", "version": "v1",
               "graph_id": b, "design_address": address, "relation": ["part_of"]}),
        both.clone(),
    ));
    assert_eq!(declared["address_baseline"]["taken"], true, "{declared}");
    let status = |id, meta: &Value| {
        let report = data(&session.call_with(id, "upstream_status", json!({}), meta.clone()));
        report["findings"][0].clone()
    };
    assert_eq!(status(3, &both)["kind"], "unchanged");
    two_people(&other);
    assert_eq!(status(4, &both)["kind"], "moved");
    let not_listed = status(5, &one);
    assert_eq!(not_listed["kind"], "not_observed", "{not_listed}");
    let detail = not_listed["detail"].as_str().unwrap();
    assert!(
        detail.starts_with(&format!("Nobody looked at {address} on this pass"))
            && detail.contains(&format!("design {b} is not in the set of designs")),
        "{detail}"
    );
    let found = session.call(6, "search_design", json!({"query": "valve"}));
    assert_eq!(found["not_searched"][0]["design"], json!(b), "{found}");
    drop(hosted);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Interface 8, sections 2 and 3 (build 8, step 12): hosted, no path is ever opened, whatever a pin says. A design that
/// came with a pin naming an export file of this machine, there and readable, says nothing of what the file holds: the
/// pinned design is not looked at, a search asked to be over it is over this design alone, its mark means nothing,
/// `member` is refused, and a link into it is drawn unlooked for. On a person's own machine each of these reads the
/// file (`reflow2_local_pins.rs`).
#[cfg(feature = "rocksdb")]
#[test]
fn hosted_no_path_a_pin_names_is_ever_opened() {
    let (dir, root, run_dir) = root_and_run("no-path");
    let a = make(&root, "first", &run_dir);
    let pinned = "bbbbbbbbbbbbbbbb";
    let file = dir.join("pinned.json");
    let valve = json!({"name": "The valve", "statement": "The valve opens."});
    let held = json!({"graph_id": pinned, "edges": [],
        "nodes": [{"node_type": "Requirement", "node_id": "req:valve", "properties": valve}]});
    std::fs::write(&file, held.to_string()).unwrap();
    for gateway in [&[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")][..], &[]] {
        let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], gateway);
        let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
        let meta = json!({"reflow2/readable_graph_ids": [a, pinned]});
        let ask = |id, tool: &str, args: Value| session.call_with(id, tool, args, meta.clone());
        let pin = json!({"name": "valve", "resource_type": "design-dependency", "version": "v1",
            "dependency_graph_id": pinned, "design_export": file.to_string_lossy(), "design_export_hash": "sha256:1"});
        let own = json!({"name": "The pump", "statement": "The pump starts."});
        let nodes = json!([
            {"node_type": "Resource", "node_id": "dep:b", "properties": pin},
            {"node_type": "Requirement", "node_id": "req:pump", "properties": own},
        ]);
        let brought = json!({"document": {"graph_id": a, "nodes": nodes, "edges": []}});
        data(&ask(2, "import_graph", brought));

        let status = data(&ask(3, "upstream_status", json!({})));
        assert_eq!(status["findings"][0]["kind"], "not_observed", "{status}");
        let query = json!({"query": "valve", "tracked_designs": true});
        let found = data(&ask(4, "search_design", query));
        let note = found["tracked_note"].as_str().unwrap();
        assert!(
            note.contains("does not read the export file a pin names"),
            "{note}"
        );
        assert!(found.get("read_from").is_none(), "{found}");
        assert!(!found["hits"].to_string().contains("req:valve"), "{found}");
        let marked = json!({"id": format!("{pinned}:req:valve")});
        assert_eq!(data(&ask(5, "get_node", marked))["node"], Value::Null);
        let refused = ask(6, "get_node", json!({"id": "req:valve", "member": pinned}));
        assert!(
            refused
                .to_string()
                .contains("honoured only through a hub's address"),
            "{refused}"
        );
        let link = json!({"relation": "DEPENDS_ON", "other_design": pinned, "other_id": "req:none",
            "evidence": "The pump needs it."});
        let drawn = data(&ask(
            7,
            "review_relations",
            json!({"node_id": "req:pump", "links": [link]}),
        ));
        assert_eq!(drawn["state"], "linked", "{drawn}");
        drop(hosted);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// Interface 8, sections 3 and 4, over HTTP (build 8, step 3): behind the gateway, a call to a design it sent a list
/// of members with is a hub's. Its list of tools is the hub's form; a read runs on the hub and each member the call
/// may read, with room for two open designs and three members, and one not listed readable is named and not opened;
/// a call aimed at a member runs there, and a write is the caller's own in it; and an import aimed at an empty member
/// leaves the identity file beside its store naming the id it took, so the next open finds it.
#[cfg(feature = "rocksdb")]
#[test]
fn a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read() {
    let (dir, root, run_dir) = root_and_run("hub");
    let [hub, a, b, empty, private] =
        ["hub", "first", "second", "empty", "private"].map(|name| make(&root, name, &run_dir));
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-max-open", "2"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let port = hosted.port();
    let (on_a, _) = Session::open(port, &format!("/g/{a}/"));
    two_people(&on_a);
    let (session, _) = Session::open(port, &format!("/g/{hub}/"));
    let meta = json!({
        "reflow2/writes_for": "who:ann",
        "reflow2/readable_graph_ids": [hub, a, b, empty],
        "reflow2/view_graph_ids": [a, private, b, empty],
    });
    // The list: a hub's when its members are sent with the asking, and the plain one when they are not.
    let program = callpath::Program::new(callpath::VERSION).expect("the call path");
    let forms = [program.list_tools_on_a_hub(), program.list_tools()];
    let [on_a_hub, plain] = forms.map(|list| serde_json::to_value(list).unwrap()["tools"].clone());
    let listed = session.ask(2, "tools/list", json!({ "_meta": meta }));
    assert_eq!(listed["result"]["tools"], on_a_hub);
    let listed = session.ask(3, "tools/list", json!({}));
    assert_eq!(listed["result"]["tools"], plain);

    let aimed = json!({"id": "who:ann", "member": a});
    let one = data(&session.call_with(4, "get_node", aimed, meta.clone()));
    assert_eq!(one["node"]["node_id"], format!("{a}:who:ann"), "{one}");
    let every = data(&session.call_with(5, "get_node", json!({"id": "who:ann"}), meta.clone()));
    let parts = every["by_design"].as_object().unwrap();
    assert_eq!(
        parts.keys().collect::<std::collections::BTreeSet<_>>(),
        [&hub, &a, &b, &empty].into(),
        "each was opened in turn, with room for one beside the hub: {every}"
    );
    assert!(
        parts.values().all(|part| part.get("error").is_none()),
        "{every}"
    );
    assert_eq!(parts[&a]["node"]["node_id"], format!("{a}:who:ann"));
    assert_eq!(every["unreachable"], json!([private]));
    assert_eq!(every["view"], json!([a, private, b, empty]));

    let one = json!({"id": format!("{a}:req:lid"), "name": "The lid", "statement": "The lid shuts by itself."});
    let written = data(&session.call_with(6, "add_requirement", one, meta.clone()));
    assert_eq!(written["node_id"], format!("{a}:req:lid"), "{written}");
    let there = on_a.call(
        7,
        "get_node",
        json!({"id": "req:lid", "include_edges": true}),
    );
    author_row(&there, "req:lid", "who:ann");
    let refused = refusal(&session.call_with(
        8,
        "add_requirement",
        json!({"id": "req:lid", "name": "The lid", "statement": "The lid shuts.", "member": b}),
        meta.clone(),
    ));
    assert!(
        refused.contains("no Contributor 'who:ann' exists"),
        "{refused}"
    );
    let refused = refusal(&session.call_with(
        9,
        "get_node",
        json!({"id": "who:ann", "member": private}),
        meta.clone(),
    ));
    assert!(
        refused.contains("is not in the set of designs"),
        "{refused}"
    );

    // A change's spread goes on into the design that refers to what it reached, and on from there, back and forth, with
    // that one place: the design a call is aimed at is let go while its walk is carried on, and the hub is entered too.
    let refers = |in_design: &str, id: &str, to: &str, record: &str| {
        json!({
            "nodes": [
                {"node_type": "Requirement", "id": id, "props": {"name": id, "statement": format!("What {id} asks.")}},
                {"node_type": "Resource", "id": format!("xref:{to}:{record}"), "props": {
                    "name": record, "resource_type": "design-node-reference", "design_graph_id": to,
                    "design_node_id": record}},
            ],
            "member": in_design,
        })
    };
    let nobody =
        json!({"reflow2/readable_graph_ids": [hub, a, b], "reflow2/view_graph_ids": [a, b]});
    for (n, (at, id, to, record)) in [
        (&b, "req:rim", &a, "req:lid"),
        (&hub, "req:ring", &b, "req:rim"),
    ]
    .into_iter()
    .enumerate()
    {
        let made = refers(at, id, to, record);
        let link = json!({"edge_type": "DEPENDS_ON", "from_id": id, "to_id": format!("xref:{to}:{record}"), "member": at});
        data(&session.call_with(20 + 2 * n as u64, "create_nodes", made, nobody.clone()));
        data(&session.call_with(21 + 2 * n as u64, "create_edge", link, nobody.clone()));
    }
    let change = json!({"seed_ids": [format!("{a}:req:lid")]});
    let spread = data(&session.call_with(24, "propagate_from", change, meta.clone()));
    let rows = spread["across_designs"].as_array().unwrap();
    let entered: Vec<&Value> = rows.iter().map(|row| &row["design"]).collect();
    assert_eq!(entered, [&json!(b), &json!(hub)], "{spread}");
    assert_eq!(
        rows[1]["radius"]["direct_ring"][0]["node_id"],
        format!("{hub}:req:ring"),
        "{spread}"
    );

    // Nobody is named on the import, as when a person's own design is brought in before anyone is recorded in it.
    let new = "abcdabcdabcdabcd";
    let mut nobody = meta.clone();
    nobody.as_object_mut().unwrap().remove("reflow2/writes_for");
    let document = json!({"graph_id": new, "nodes": [{"node_type": "Requirement", "node_id": "req:moved",
        "properties": {"name": "Moved", "statement": "Imported under another id."}}]});
    let imported = data(&session.call_with(
        10,
        "import_graph",
        json!({"document": document, "member": empty}),
        nobody,
    ));
    assert_eq!(imported["adopted_identity"], new, "{imported}");
    let file =
        std::fs::read_to_string(root.join("empty").join(".reflow2").join("graph.id.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&file).unwrap()["graph_id"],
        new
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The done test of "a design in a hub says what it is a part of" (interface 10, section 11, `stands_to_others`): a hub of
/// three designs, one with no relation anywhere, is named by `loop_status`, and the line goes once the relation is recorded,
/// in the hub or in another member, or once a person says that it belongs to nothing.
#[cfg(feature = "rocksdb")]
#[test]
fn a_design_of_a_hub_with_no_place_is_named_until_its_place_is_recorded() {
    let (dir, root, run_dir) = root_and_run("places");
    let [hub, a, b, c] =
        ["hub", "first", "second", "third"].map(|name| make(&root, name, &run_dir));
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-max-open", "2"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let port = hosted.port();
    let (session, _) = Session::open(port, &format!("/g/{hub}/"));
    two_people(&session);
    let meta = json!({
        "reflow2/writes_for": "who:ann",
        "reflow2/readable_graph_ids": [hub, a, b, c],
        "reflow2/view_graph_ids": [a, b, c],
    });
    let mut n = 10;
    let mut ask = |tool: &str, args: Value| {
        n += 1;
        data(&session.call_with(n, tool, args, meta.clone()))
    };
    let pin = |of: &str, by: &str, relation: &[&str]| {
        json!({"id": format!("dep:{of}"), "name": of, "source": "flo2.io", "version": "1", "graph_id": of,
               "relation": relation, "member": by})
    };
    let not_placed = |reply: &Value| -> Vec<String> {
        let rows = reply["stands_to_others"]["not_placed"].as_array();
        let ids = rows
            .into_iter()
            .flatten()
            .map(|row| row["design"].as_str().unwrap().to_string());
        ids.collect()
    };
    // The caller is known in the first design too, where its pin of the third is written.
    let ann = json!({"node_type": "Contributor", "id": "who:ann", "props": {"name": "Ann"}});
    let listed = json!({"reflow2/readable_graph_ids": [hub, a], "reflow2/view_graph_ids": [a]});
    let made = json!({"nodes": [ann], "member": a});
    data(&session.call_with(9, "create_nodes", made, listed));
    ask("external_dependency", pin(&a, &hub, &["part_of"]));
    ask("external_dependency", pin(&b, &hub, &["part_of"]));
    let said = ask("loop_status", json!({"member": hub}));
    assert_eq!(not_placed(&said), [c.as_str()], "{said}");
    assert_eq!(said["clean"], false);
    let line = said["next"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .as_str()
        .unwrap();
    assert!(
        line.contains("NO PLACE IN THE HUB YET") && line.contains(&c),
        "{line}"
    );
    // Asked of a member, each is told of itself: who names it, or that none does.
    let of_a = ask("loop_status", json!({"member": a}));
    assert_eq!(
        of_a["stands_to_others"]["named_by"][0]["design"], hub,
        "{of_a}"
    );
    assert!(not_placed(&of_a).is_empty());
    assert_eq!(
        not_placed(&ask("loop_status", json!({"member": c}))),
        [c.as_str()]
    );

    // Its place is recorded, in another member: the line goes.
    ask("external_dependency", pin(&c, &a, &["part_of"]));
    let said = ask("loop_status", json!({"member": hub}));
    assert!(said.get("stands_to_others").is_none(), "{said}");
    assert!(!said["next"].to_string().contains("NO PLACE IN THE HUB YET"));
    // The hub pins it with no relation stated: the first design has said it, so it is not asked again.
    let mut unsaid = pin(&c, &hub, &[]);
    unsaid.as_object_mut().unwrap().remove("relation");
    ask("external_dependency", unsaid);
    let said = ask("loop_status", json!({"member": hub}));
    assert!(said.get("members_unlinked").is_none(), "{said}");
    // The pin that says it is taken away, so it is asked of both again; and a person says it belongs to nothing.
    ask(
        "delete_node",
        json!({"node_type": "Resource", "id": format!("dep:{c}"), "member": a}),
    );
    let said = ask("loop_status", json!({"member": hub}));
    assert_eq!(not_placed(&said), [c.as_str()], "{said}");
    assert!(said.get("members_unlinked").is_none(), "asked once: {said}");
    let gap = said["stands_to_others"]["not_placed"][0]["answer_under"].clone();
    let answer =
        json!({"gap_id": gap, "affected_ids": [c], "reason": "It stands by itself, they said."});
    let kept = ask("acknowledge_gaps", json!({"gaps": [answer], "member": hub}));
    assert_eq!(
        kept["recorded_answers"][0]["belongs_to_nothing"], true,
        "{kept}"
    );
    let said = ask("loop_status", json!({"member": hub}));
    assert!(said.get("stands_to_others").is_none(), "{said}");

    // At the member's own address the designs the caller may read say who names it, and nothing is owed.
    let (alone, _) = Session::open(port, &format!("/g/{a}/"));
    let own = json!({"reflow2/readable_graph_ids": [hub, a]});
    let of_a = data(&alone.call_with(2, "loop_status", json!({}), own));
    assert_eq!(
        of_a["stands_to_others"]["named_by"][0]["design"], hub,
        "{of_a}"
    );
    let unlisted = data(&alone.call_with(3, "loop_status", json!({}), json!({})));
    assert!(unlisted.get("stands_to_others").is_none(), "{unlisted}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The done test of "one question about a hub of several designs says which increment each is on and what it still owes"
/// (interface 10, section 11, `open_now`): asked of the hub, each design with something open has its row, whether it is open
/// in the program or was closed to make room; asked of every design, the same table stands beside their replies.
#[cfg(feature = "rocksdb")]
#[test]
fn one_question_about_a_hub_says_what_is_open_in_each_of_its_designs() {
    let (dir, root, run_dir) = root_and_run("open-now");
    let [hub, a, b, c] =
        ["hub", "first", "second", "third"].map(|name| make(&root, name, &run_dir));
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--registry-max-open", "2"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{hub}/"));
    two_people(&session);
    let meta = json!({
        "reflow2/writes_for": "who:ann",
        "reflow2/readable_graph_ids": [hub, a, b, c],
        "reflow2/view_graph_ids": [a, b, c],
    });
    let mut n = 10;
    let mut ask = |tool: &str, args: Value| {
        n += 1;
        data(&session.call_with(n, tool, args, meta.clone()))
    };
    for (id, name) in [(&a, "First"), (&b, "Second")] {
        let ann = json!({"node_type": "Contributor", "id": "who:ann", "props": {"name": "Ann"}});
        let step = json!({"node_type": "Capability", "id": "cap:step", "props": {"name": "A step", "description": "What the step gives.", "status": "planned"}});
        let epoch = json!({"node_type": "DesignEpoch", "id": "epoch:now",
                           "props": {"name": name, "status": "planned", "epoch_type": "milestone", "sequence": 1}});
        // The caller is known in it from here on, so this one write is made for nobody.
        let listed =
            json!({"reflow2/readable_graph_ids": [hub, id], "reflow2/view_graph_ids": [id]});
        let made = json!({"nodes": [ann, step, epoch], "member": id});
        data(&session.call_with(9, "create_nodes", made, listed));
        ask(
            "draw_edges",
            json!({"edges": [{"tool": "schedule_for", "arguments": {"item_id": "cap:step", "target_id": "epoch:now"}}],
                   "member": id}),
        );
    }
    let table = ask("loop_status", json!({"member": hub}))["open_now"].take();
    let rows = table["designs"]
        .as_array()
        .unwrap_or_else(|| panic!("{table}"));
    let on: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| {
            let increment = &row["increment"];
            assert_eq!(increment["steps_left"], 1, "{row}");
            (
                row["design"].as_str().unwrap(),
                increment["name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(on, [(a.as_str(), "First"), (b.as_str(), "Second")]);
    assert_eq!(
        rows[0]["increment"]["next"][0]["id"],
        format!("{a}:cap:step")
    );
    assert_eq!(
        table["nothing_open_in"], 2,
        "the hub and the third: {table}"
    );
    // Two places for four designs, so every one was closed since: the same answer, from what was kept.
    let again = ask("loop_status", json!({"member": hub}))["open_now"].take();
    assert_eq!(again, table);

    // Of one member, its own row; of every design, the table.
    let own = ask("loop_status", json!({"member": a}));
    assert_eq!(
        own["open_now"]["designs"][0]["increment"]["name"], "First",
        "{own}"
    );
    let every = ask("loop_status", json!({}));
    assert_eq!(every["open_now"], table, "{every}");
    let parts = every["by_design"].to_string();
    assert!(!parts.contains("open_now"), "{every}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Interface 12, section 4, with no gateway named: a call can read and propose, and its own word credits the write;
/// signing or settling is refused in reflow2's words, with nothing written. The opening says so.
#[cfg(feature = "rocksdb")]
#[test]
fn with_no_gateway_a_call_reads_and_proposes_and_cannot_sign_or_settle() {
    let (dir, root, run_dir) = root_and_run("nogateway");
    let a = make(&root, "first", &run_dir);
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let (session, opened) = Session::open(hosted.port(), &format!("/g/{a}/"));
    let opening = opened["result"]["instructions"].as_str().unwrap();
    assert!(opening.starts_with(WITHOUT_KNOWING_WHO), "{opening}");
    two_people(&session);
    let ann = json!({"reflow2/writes_for": "who:ann"});
    // A proposal is written, credited to the name the call gave.
    data(&session.call_with(
        2,
        "add_requirement",
        json!({"id": "req:proposed", "name": "Proposed with nobody known",
               "statement": "A requirement proposed where the server knows nobody is written."}),
        ann.clone(),
    ));
    let read = data(&session.call_with(3, "get_node", json!({"id": "req:proposed"}), ann.clone()));
    assert_eq!(read["node"]["node_id"], "req:proposed", "{read}");
    let why = "this server is served for others (`--registry-root` serves designs for other people) and declares \
               no way of establishing who is calling, so nobody can sign or settle intent through it.";
    // A settle is refused, and so is a signature, each in reflow2's words.
    let settle = refusal(&session.call_with(
        4,
        "set_requirement_status",
        json!({"requirement_id": "req:proposed", "status": "accepted"}),
        ann.clone(),
    ));
    assert!(
        settle.contains("REFUSED, and nothing was written: this call would settle intent")
            && settle.contains(why),
        "{settle}"
    );
    let sign = refusal(&session.call_with(
        5,
        "add_decision",
        json!({"id": "dec:signed", "name": "Signed with nobody known", "decision": "Valves are brass.",
               "status": "accepted", "approver": "who:ann", "no_relation_note": "Searched valves; nothing near."}),
        ann.clone(),
    ));
    assert!(
        sign.contains(
            "REFUSED, and nothing was written: this call would record who:ann as the approver"
        ) && sign.contains(why),
        "{sign}"
    );
    let after = data(&session.call_with(6, "get_node", json!({"id": "req:proposed"}), ann.clone()));
    assert_eq!(after["node"]["properties"]["status"], "proposed", "{after}");
    let none = data(&session.call_with(7, "get_node", json!({"id": "dec:signed"}), ann));
    assert_eq!(none["node"], Value::Null, "{none}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The author link from `from` to `to` in `get_node`'s list of links of `read`.
#[cfg(feature = "rocksdb")]
fn author_row(read: &Value, from: &str, to: &str) -> Value {
    read["edges"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["edge_type"] == "AUTHORED_BY" && r["from_id"] == from && r["to_id"] == to)
        .unwrap_or_else(|| panic!("no author link {from} -> {to}: {read}"))
        .clone()
}

/// Build 7 of 8, step 7, over HTTP behind the trusted gateway (interface 12, section 3; interface 10, section 11,
/// "Beside a writer shown: the member `who_acted`"). (b): the agent the gateway names on a hosted call is taken for
/// every write, of each kind that records an agent: the writer's credit, an approval, a link a tool draws, and a
/// question's answer, each with the agent beside the person. (c): a write that names no agent is never refused, and
/// the reply that shows its writer says "unknown agent" beside reflow2's fields, with nothing stored for it.
#[cfg(feature = "rocksdb")]
#[test]
fn behind_the_gateway_the_agent_it_names_is_taken_for_every_write_and_a_write_naming_none_is_not_refused()
 {
    let (dir, root, run_dir) = root_and_run("whoacted");
    let a = make(&root, "first", &run_dir);
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    session.call(
        90,
        "create_nodes",
        json!({"nodes": [
            {"node_type": "Contributor", "id": "who:ann", "props": {"name": "Ann"}},
            {"node_type": "Contributor", "id": "who:bot",
             "props": {"name": "A coding agent", "kind": "automated_agent"}}]}),
    );
    let through = json!({"reflow2/writes_for": "who:ann", "reflow2/acting_agent": "who:bot"});
    let no_agent = json!({"reflow2/writes_for": "who:ann"});

    // (b) A write credited to the caller, an approval, a link drawn and an answer, each through the agent named.
    data(&session.call_with(
        2,
        "add_requirement",
        json!({"id": "req:through", "name": "Written through the agent",
               "statement": "A requirement the agent writes for its person."}),
        through.clone(),
    ));
    data(&session.call_with(
        3,
        "set_requirement_status",
        json!({"requirement_id": "req:through", "status": "accepted", "approver": "who:ann"}),
        through.clone(),
    ));
    data(&session.call_with(
        4,
        "ask_question",
        json!({"id": "question:through", "question": "Which valve is it?", "asked_of": "who:ann",
               "about": ["req:through"]}),
        through.clone(),
    ));
    let answered = data(&session.call_with(
        5,
        "answer_question",
        json!({"question_id": "question:through", "answer": "The brass one.", "answered_by": "who:ann"}),
        through.clone(),
    ));
    assert!(answered.get("who_acted").is_none(), "{answered}");
    let read = data(&session.call_with(
        6,
        "get_node",
        json!({"id": "req:through", "include_edges": true}),
        through.clone(),
    ));
    let row = author_row(&read, "req:through", "who:ann");
    assert_eq!(
        row["properties"]["authored_via"],
        json!(["who:bot"]),
        "the credit: {row}"
    );
    assert_eq!(
        row["properties"]["approved_via"],
        json!(["who:bot"]),
        "the approval: {row}"
    );
    assert!(row.get("who_acted").is_none(), "{row}");
    // The agent is drawn as acting for its person.
    let bot = data(&session.call_with(
        7,
        "get_node",
        json!({"id": "who:bot", "include_edges": {"edge_types": ["ACTS_FOR"]}}),
        through.clone(),
    ));
    assert_eq!(bot["edges"]["items"][0]["to_id"], "who:ann", "{bot}");
    let question = data(&session.call_with(
        8,
        "get_node",
        json!({"id": "question:through"}),
        through.clone(),
    ));
    assert_eq!(
        question["node"]["properties"]["answered_via"], "who:bot",
        "{question}"
    );
    assert!(question["node"].get("who_acted").is_none(), "{question}");
    let drawn = data(&session.call_with(
        9,
        "authored_by",
        json!({"from_id": "question:through", "contributor_id": "who:ann", "role": "reviewer"}),
        through,
    ));
    assert_eq!(
        drawn["properties"]["reviewed_via"],
        json!(["who:bot"]),
        "{drawn}"
    );

    // (c) The same writes naming no agent: each is answered, and nothing names an agent.
    data(&session.call_with(
        10,
        "add_requirement",
        json!({"id": "req:no-agent", "name": "Written with no agent named",
               "statement": "A requirement written for its person with no agent named."}),
        no_agent.clone(),
    ));
    data(&session.call_with(
        11,
        "set_requirement_status",
        json!({"requirement_id": "req:no-agent", "status": "accepted", "approver": "who:ann"}),
        no_agent.clone(),
    ));
    data(&session.call_with(
        12,
        "ask_question",
        json!({"id": "question:no-agent", "question": "Which pipe is it?", "asked_of": "who:ann",
               "about": ["req:no-agent"]}),
        no_agent.clone(),
    ));
    let answered = data(&session.call_with(
        13,
        "answer_question",
        json!({"question_id": "question:no-agent", "answer": "The copper one.", "answered_by": "who:ann"}),
        no_agent.clone(),
    ));
    assert_eq!(
        answered["who_acted"],
        json!({"answered_via": "unknown agent"}),
        "{answered}"
    );
    let read = data(&session.call_with(
        14,
        "get_node",
        json!({"id": "req:no-agent", "include_edges": true}),
        no_agent.clone(),
    ));
    let row = author_row(&read, "req:no-agent", "who:ann");
    // reflow2's fields are as stored, with no agent; the member beside them says so.
    assert!(
        row["properties"].get("authored_via").is_none()
            && row["properties"].get("approved_via").is_none(),
        "{row}"
    );
    assert_eq!(
        row["who_acted"],
        json!({"approved_via": "unknown agent", "authored_via": "unknown agent"}),
        "{row}"
    );
    let question =
        data(&session.call_with(15, "get_node", json!({"id": "question:no-agent"}), no_agent));
    assert_eq!(
        question["node"]["who_acted"],
        json!({"answered_via": "unknown agent"}),
        "{question}"
    );
    // A proposal naming nobody at all is answered too.
    session.call(
        16,
        "add_requirement",
        json!({"id": "req:nobody", "name": "Pumps are serviced yearly",
               "statement": "Every pump in the plant room is serviced once a year."}),
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Interface 12, section 3: nothing the gateway sends is remembered between calls. A call that names the caller
/// may settle; the next, on the same session, that names nobody may not, and is told so in reflow2's words.
#[cfg(feature = "rocksdb")]
#[test]
fn what_the_gateway_sent_with_one_call_is_not_seen_by_the_next() {
    let (dir, root, run_dir) = root_and_run("forgets");
    let a = make(&root, "first", &run_dir);
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    two_people(&session);
    let ann = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "seat-1"});
    data(&session.call_with(
        2,
        "add_requirement",
        json!({"id": "req:one", "name": "The first", "statement": "The first requirement is proposed."}),
        ann.clone(),
    ));
    data(&session.call_with(
        3,
        "set_requirement_status",
        json!({"requirement_id": "req:one", "status": "accepted", "approver": "who:ann"}),
        ann,
    ));
    data(&session.call(
        4,
        "add_requirement",
        json!({"id": "req:two", "name": "The second", "statement": "The second requirement is proposed."}),
    ));
    let next = refusal(&session.ask(
        5,
        "tools/call",
        json!({"name": "set_requirement_status",
               "arguments": {"requirement_id": "req:two", "status": "accepted", "approver": "who:ann"}}),
    ));
    assert!(
        next.contains(
            "this server takes the caller from its trusted gateway `flo2.io`, which named nobody on this call (no \
             _meta[\"reflow2/writes_for\"])"
        ),
        "{next}"
    );
    // Nor the seat.
    let status = data(&session.ask(
        6,
        "tools/call",
        json!({"name": "loop_status", "arguments": {}}),
    ));
    assert_eq!(status["session"]["seat"], "", "{status}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Interface 12, section 5, and detailed design 13, choice R5: a call's time runs from when its request reached the
/// door, and at its end the call's stop signal is raised, so a write still running writes nothing. The test holds a
/// call past a time of 1 second with the debug seam `FLO2_CORE_TEST_CALL_DELAY`.
#[cfg(feature = "rocksdb")]
#[test]
fn a_call_past_its_time_is_stopped_and_writes_nothing() {
    let (dir, root, run_dir) = root_and_run("calltime");
    let a = make(&root, "first", &run_dir);
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--call-time", "1"],
        &[
            ("REFLOW2_TRUSTED_GATEWAY", "flo2.io"),
            ("FLO2_CORE_TEST_CALL_DELAY", "add_requirement=2500"),
        ],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    let stopped = refusal(&session.ask(
        2,
        "tools/call",
        json!({"name": "add_requirement",
               "arguments": {"id": "req:slow", "name": "Too slow",
                             "statement": "A requirement whose call runs past its time."}}),
    ));
    assert!(
        stopped.contains("`add_requirement` was stopped before it wrote")
            && stopped.contains("Nothing was written."),
        "{stopped}"
    );
    hosted.wait_for(
        |l| {
            l.starts_with("flo2-core: `add_requirement` on design ")
                && l.contains("ran past its call time of 1s")
        },
        "the line that says the call ran past its time",
    );
    let read = session.call(3, "get_node", json!({"id": "req:slow"}));
    assert_eq!(read["node"], Value::Null, "nothing was written: {read}");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Detailed design 13, choice R6 and section 8, "The stop", with reflow2's `drain.rs`: a call running when the
/// first stop signal comes is answered, no new connection is taken from then on, the design is closed with its
/// session ended, and the program says so in reflow2's words and ends with 0. The call is kept running by the
/// debug seam for longer than it takes to send the signal once it is seen running, and less than the grace.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn a_call_running_at_the_stop_is_answered_no_new_connection_is_taken_and_the_program_ends_with_0() {
    let (dir, root, run_dir) = root_and_run("stop");
    let a = make(&root, "first", &run_dir);
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--shutdown-grace", "30"],
        &[("FLO2_CORE_TEST_CALL_DELAY", "get_node=5000")],
    );
    let port = hosted.port();
    let (session, _) = Session::open(port, &format!("/g/{a}/"));
    session.call(
        2,
        "add_requirement",
        json!({"id": "req:stop", "name": "Answered at the stop",
               "statement": "A call running when the program is told to stop is answered."}),
    );
    let slow = {
        let session = session.clone();
        std::thread::spawn(move || session.call(3, "get_node", json!({"id": "req:stop"})))
    };
    hosted.wait_for(
        |l| l == format!("flo2-core: a test holds `get_node` on design {a} for 5000 ms."),
        "the slow call running",
    );
    hosted.signal(rustix::process::Signal::TERM);
    hosted.wait_for(
        |l| {
            l == "flo2-core: stopping (SIGTERM) — no new connections; 1 request(s) in progress get up to 30s to \
                  finish."
        },
        "the line that says the stop has begun",
    );
    // The listener was let go before that line was said.
    assert!(
        TcpStream::connect(("127.0.0.1", port)).is_err(),
        "no new connection is taken once the stop has begun"
    );
    let node = slow
        .join()
        .expect("the call running at the stop is answered");
    assert_eq!(
        node["node"]["properties"]["name"], "Answered at the stop",
        "{node}"
    );
    let status = hosted
        .ended(Duration::from_secs(60))
        .expect("the program ends");
    assert_eq!(status.code(), Some(0), "{:#?}", hosted.lines);
    for line in [
        format!("flo2-core: closed design {a} (the server is stopping); 1 session(s) ended."),
        "flo2-core: stopped (SIGTERM). 1 request(s) in progress finished within the 30s grace. 1 session(s) ended. \
         1 design(s) closed, every store released cleanly."
            .to_string(),
    ] {
        assert!(hosted.lines.contains(&line), "{line}\n{:#?}", hosted.lines);
    }
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Choice R6, steps 2 to 4: a call still running when the grace runs out has its stop signal raised, so a write it
/// has not committed writes nothing; then its design is closed within 2 seconds, and the program says the call was
/// cut off and every store released cleanly. The debug seam keeps the write running until its stop signal is
/// raised, so the test waits on that event, not on a time.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn a_call_still_running_when_the_grace_runs_out_is_stopped_writes_nothing_and_its_design_is_closed()
{
    let (dir, root, run_dir) = root_and_run("cutoff");
    let a = make(&root, "first", &run_dir);
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--shutdown-grace", "1"],
        &[("FLO2_CORE_TEST_CALL_DELAY", "add_requirement=600000")],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    let write = {
        let session = session.clone();
        std::thread::spawn(move || {
            session.send(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": {"name": "add_requirement",
                           "arguments": {"id": "req:cut", "name": "Cut off",
                                         "statement": "A write still running when the grace runs out."}}}))
        })
    };
    hosted.wait_for(
        |l| l == format!("flo2-core: a test holds `add_requirement` on design {a} for 600000 ms."),
        "the write running",
    );
    hosted.signal(rustix::process::Signal::TERM);
    let status = hosted
        .ended(Duration::from_secs(60))
        .expect("the program ends");
    assert_eq!(status.code(), Some(0), "{:#?}", hosted.lines);
    for line in [
        "flo2-core: stopping (SIGTERM) — no new connections; 1 request(s) in progress get up to 1s to finish."
            .to_string(),
        "flo2-core: a test's hold on `add_requirement` ends: its stop signal is raised.".to_string(),
        format!("flo2-core: closed design {a} (the server is stopping); 1 session(s) ended."),
        "flo2-core: stopped (SIGTERM). 1 request(s) were in progress; 1 were still running when the 1s grace ran \
         out and were cut off. Raise --shutdown-grace if that is too short. 1 session(s) ended. 1 design(s) \
         closed, every store released cleanly."
            .to_string(),
    ] {
        assert!(hosted.lines.contains(&line), "{line}\n{:#?}", hosted.lines);
    }
    // Its reply may not reach the client: its stream ended with its session.
    let _ = write.join();
    drop(hosted);
    let store = root.join("first").join(".reflow2").join("graph");
    let shell = run(
        &[
            "--read-only",
            "--graph-path",
            store.to_str().unwrap(),
            "--call",
            "get_node",
            "--args",
            r#"{"id":"req:cut"}"#,
        ],
        &[("XDG_RUNTIME_DIR", run_dir.to_str().unwrap())],
    );
    assert_eq!(shell.status.code(), Some(0), "{shell:?}");
    let read: Value = serde_json::from_slice(&shell.stdout).unwrap();
    assert_eq!(read["node"], Value::Null, "nothing was written: {read}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Choice R6 and reflow2's `main.rs` (lines 3636-3642): a second signal while the program is stopping ends it at
/// once with 1, without draining. The grace is 60 seconds and the call running is held far past it, so an end
/// within 30 seconds is the second signal's.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn a_second_signal_ends_the_program_at_once_with_1() {
    let (dir, root, run_dir) = root_and_run("second");
    let a = make(&root, "first", &run_dir);
    let loader = dir.join("loader");
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0", "--shutdown-grace", "60"],
        &[
            ("FLO2_CORE_TEST_CALL_DELAY", "get_node=600000"),
            ("LD_DEBUG", "files"),
            ("LD_DEBUG_OUTPUT", loader.to_str().unwrap()),
        ],
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{a}/"));
    let slow = {
        let session = session.clone();
        std::thread::spawn(move || {
            session.send(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": {"name": "get_node", "arguments": {"id": "req:none"}}}))
        })
    };
    hosted.wait_for(
        |l| l == format!("flo2-core: a test holds `get_node` on design {a} for 600000 ms."),
        "the slow call running",
    );
    hosted.signal(rustix::process::Signal::TERM);
    hosted.wait_for(
        |l| {
            l.starts_with(
                "flo2-core: stopping (SIGTERM) — no new connections; 1 request(s) in progress",
            )
        },
        "the line that says the stop has begun",
    );
    hosted.signal(rustix::process::Signal::INT);
    let status = hosted
        .ended(Duration::from_secs(30))
        .expect("the second signal ends the program at once");
    assert_eq!(status.code(), Some(1), "{:#?}", hosted.lines);
    assert!(
        hosted
            .lines
            .iter()
            .any(|l| l == "flo2-core: SIGINT while stopping — exiting now, without draining."),
        "{:#?}",
        hosted.lines
    );
    assert!(
        !hosted
            .lines
            .iter()
            .any(|l| l.starts_with("flo2-core: stopped (")),
        "nothing was drained: {:#?}",
        hosted.lines
    );
    no_exit_handler_ran(&dir);
    let _ = slow.join();
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The program ended without running what its libraries registered for its end, by the word of the system's loader,
/// asked for with `LD_DEBUG=files` and written to `dir`: it names each library it loads, and each one it takes down.
///
/// Root cause of 2026-12-28 (flo2-core's design): an ordinary exit takes RocksDB's own statics down while the stop's
/// close of a store may still be running on another thread, and the program then ends by an abort in place of its
/// exit code. That is too rare to test by repeating (3 of 529 ends by a second signal), so what is held here is its
/// condition, which shows every time.
#[cfg(all(unix, feature = "rocksdb"))]
fn no_exit_handler_ran(dir: &Path) {
    if !cfg!(all(target_os = "linux", target_env = "gnu")) {
        return;
    }
    let said: String = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("loader")
        })
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    assert!(said.contains("calling init"), "the loader said nothing");
    assert!(
        !said.contains("calling fini"),
        "the program ended by an ordinary exit: a store still closing would abort it"
    );
}

/// The ordinary stop ends the same way, since a design may still be held, or its close still running, when the time
/// for closing has run out.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn the_ordinary_stop_runs_no_exit_handler_either() {
    let (dir, root, _) = root_and_run("ordinary-end");
    let loader = dir.join("loader");
    let mut hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[
            ("LD_DEBUG", "files"),
            ("LD_DEBUG_OUTPUT", loader.to_str().unwrap()),
        ],
    );
    hosted.signal(rustix::process::Signal::TERM);
    let status = hosted
        .ended(Duration::from_secs(30))
        .expect("the program stops");
    assert_eq!(status.code(), Some(0), "{:#?}", hosted.lines);
    no_exit_handler_ran(&dir);
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What is in the folder the copies go to, by name.
#[cfg(all(unix, feature = "rocksdb"))]
fn sets_in(copies: &Path) -> Vec<String> {
    let mut sets: Vec<String> = std::fs::read_dir(copies)
        .into_iter()
        .flatten()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    sets.sort();
    sets
}

/// The line that says a whole set was made.
#[cfg(all(unix, feature = "rocksdb"))]
fn a_whole_set(line: &str) -> bool {
    line.starts_with("flo2-core: checkpointed the designs this server serves: set=")
}

/// The content hash of the design whose store is at `store`, opened by the program from the shell.
#[cfg(feature = "rocksdb")]
fn hash_at(store: &Path, run_dir: &Path) -> String {
    let shell = run(
        &[
            "--graph-path",
            store.to_str().unwrap(),
            "--call",
            "export_graph",
        ],
        &[
            ("XDG_RUNTIME_DIR", run_dir.to_str().unwrap()),
            ("FLO2_CORE_HOLDER_IDLE", "1"),
        ],
    );
    assert_eq!(shell.status.code(), Some(0), "{shell:?}");
    let export: Value = serde_json::from_slice(&shell.stdout).unwrap();
    export["content_hash"].as_str().unwrap().to_string()
}

/// Detailed design 13, "A copy of every design while it is open", with reflow2's
/// `a_signal_copies_every_design_into_one_whole_set_and_the_server_keeps_serving`: on SIGUSR1 a running program
/// copies the design it holds open and is writing to, and one it does not. Every write made meanwhile is answered.
/// Each copy opens with this program, the closed design's with the content hash it had, and the open one's with the
/// hash of one of the commits that were made, neither the first nor the last. The copy is held by the debug seam, so
/// writes are made before it, while it is held and after it.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn a_copy_of_every_design_is_taken_on_the_signal_while_one_is_written_to_and_opens_as_it_was() {
    let (dir, root, run_dir) = root_and_run("copied");
    let written = make(&root, "written", &run_dir);
    let closed = make(&root, "closed", &run_dir);
    let copies = dir.join("c");
    let mut hosted = Hosted::start(
        &root,
        &[
            "--http",
            "127.0.0.1:0",
            "--checkpoint-dir",
            copies.to_str().unwrap(),
        ],
        &[(
            "FLO2_CORE_TEST_COPY_DELAY",
            &format!("{written}=1000,{closed}=500"),
        )],
    );
    assert!(
        hosted.lines.iter().any(|l| l
            == &format!(
                "flo2-core: SIGUSR1 takes a checkpoint of every design this server serves into {} \
                 (--checkpoint-dir). A copy is opened by flo2-core, not by reflow2.",
                copies.display()
            )),
        "{:#?}",
        hosted.lines
    );
    let (session, _) = Session::open(hosted.port(), &format!("/g/{written}/"));
    let write = move |n: u64| -> String {
        session.call(
            2 * n + 10,
            "create_nodes",
            json!({"nodes": [{"node_type": "Actor", "id": format!("act:a{n}"),
                              "props": {"name": format!("Actor {n}")}}]}),
        );
        let export = session.call(2 * n + 11, "export_graph", json!({}));
        export["content_hash"].as_str().unwrap().to_string()
    };
    let mut hashes: Vec<String> = (0..3).map(&write).collect();
    let before = hashes.len();
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let writer = {
        let done = std::sync::Arc::clone(&done);
        std::thread::spawn(move || {
            let mut hashes = Vec::new();
            for n in 3.. {
                let last = done.load(std::sync::atomic::Ordering::SeqCst);
                hashes.push(write(n));
                if last {
                    return hashes;
                }
            }
            unreachable!()
        })
    };
    hosted.signal(rustix::process::Signal::USR1);
    let line = hosted.wait_for(a_whole_set, "the line that says the set is whole");
    done.store(true, std::sync::atomic::Ordering::SeqCst);
    hashes.extend(writer.join().expect("every write is answered"));
    assert!(line.contains(" copied=2 failed=0 took_ms="), "{line}");

    let sets = sets_in(&copies);
    assert_eq!(sets.len(), 1, "{sets:?}");
    let set = copies.join(&sets[0]);
    assert!(line.contains(&format!("set={} ", set.display())), "{line}");
    let result: Value =
        serde_json::from_slice(&std::fs::read(set.join("result.json")).unwrap()).unwrap();
    assert_eq!(result["stamp"], sets[0]);
    for one in result["designs"].as_array().unwrap() {
        let open = one["graph_id"] == written.as_str();
        assert_eq!(one["was_open"], open, "{result}");
        assert_eq!(one["folder"], if open { "written" } else { "closed" });
    }
    let copy = |folder: &str| set.join(folder).join("graph");
    assert_eq!(id_beside(&copy("written")), written);
    assert_eq!(id_beside(&copy("closed")), closed);
    let copied = hash_at(&copy("written"), &run_dir);
    let at = hashes
        .iter()
        .position(|h| *h == copied)
        .unwrap_or_else(|| panic!("the copy holds a commit that was made: {copied} of {hashes:?}"));
    assert!(
        at >= before && at + 1 < hashes.len(),
        "{at} of {} writes, {before} of them before the signal",
        hashes.len()
    );
    // The design that was not open is served as before, and its copy is what it holds.
    let (session, _) = Session::open(hosted.port(), &format!("/g/{closed}/"));
    let export = session.call(2, "export_graph", json!({}));
    assert_eq!(hash_at(&copy("closed"), &run_dir), export["content_hash"]);
    hosted.signal(rustix::process::Signal::TERM);
    let status = hosted
        .ended(Duration::from_secs(60))
        .expect("the program ends");
    assert_eq!(status.code(), Some(0), "{:#?}", hosted.lines);
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// reflow2's `a_server_with_nowhere_to_put_a_copy_survives_the_signal_and_says_why`: with no folder for the copies
/// the signal is logged, and the program goes on.
#[cfg(unix)]
#[test]
fn with_nowhere_to_put_a_copy_the_signal_is_logged_and_the_program_goes_on() {
    let root = folder("nowhere");
    let mut hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    assert!(
        hosted.lines.iter().any(|l| l
            == "flo2-core: SIGUSR1 is logged and does nothing: no --checkpoint-dir was given."),
        "{:#?}",
        hosted.lines
    );
    let pid = rustix::process::Pid::from_raw(i32::try_from(hosted.child.id()).unwrap()).unwrap();
    for _ in 0..2 {
        rustix::process::kill_process(pid, rustix::process::Signal::USR1).unwrap();
        hosted.wait_for(
            |l| {
                l == "flo2-core: SIGUSR1 received, and nothing was copied: this server was started without \
                      --checkpoint-dir (or REFLOW2_CHECKPOINT_DIR), so it has nowhere to put a checkpoint."
            },
            "the line that says nothing was copied",
        );
        assert_eq!(send(hosted.port(), "GET", "/healthz", &[], "").status, 200);
    }
    assert!(hosted.child.try_wait().unwrap().is_none());
    drop(hosted);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir_all(&root).unwrap();
}

/// A stop while a design is being copied, one that is open and one that is not: the call running is answered within
/// the grace, every store is let go and the program ends with 0, and what was copied keeps the name that says it is
/// not whole, with no result file. The copy is held by the debug seam for far longer than the test waits, until the
/// stop ends it.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn a_stop_during_a_copy_leaves_no_whole_set_and_the_call_running_is_answered() {
    let (dir, root, run_dir) = root_and_run("copystop");
    let open = make(&root, "open", &run_dir);
    let closed = make(&root, "closed", &run_dir);
    for (held, copies) in [(&open, dir.join("c1")), (&closed, dir.join("c2"))] {
        let mut hosted = Hosted::start(
            &root,
            &["--http", "127.0.0.1:0", "--shutdown-grace", "30"],
            &[
                ("REFLOW2_CHECKPOINT_DIR", copies.to_str().unwrap()),
                ("FLO2_CORE_TEST_COPY_DELAY", &format!("{held}=600000")),
                ("FLO2_CORE_TEST_CALL_DELAY", "get_node=4000"),
            ],
        );
        let (session, _) = Session::open(hosted.port(), &format!("/g/{open}/"));
        session.call(
            2,
            "create_nodes",
            json!({"nodes": [{"node_type": "Actor", "id": "act:a", "props": {"name": "One"}}]}),
        );
        hosted.signal(rustix::process::Signal::USR1);
        hosted.wait_for(
            |l| l == format!("flo2-core: a test holds the copy of design {held} for 600000 ms."),
            "the copy running",
        );
        let slow = std::thread::spawn(move || {
            session.call(3, "get_node", json!({"id": "act:a", "node_type": "Actor"}))
        });
        hosted.wait_for(
            |l| l.starts_with("flo2-core: a test holds `get_node` on design "),
            "the slow call running",
        );
        hosted.signal(rustix::process::Signal::TERM);
        let node = slow.join().expect("the call running is answered");
        assert_eq!(node["node"]["properties"]["name"], "One", "{node}");
        let status = hosted
            .ended(Duration::from_secs(60))
            .expect("the program ends");
        assert_eq!(status.code(), Some(0), "{:#?}", hosted.lines);
        let sets = sets_in(&copies);
        assert_eq!(sets.len(), 1, "{sets:?}");
        assert!(sets[0].ends_with(".partial"), "{sets:?}");
        assert!(!copies.join(&sets[0]).join("result.json").exists());
        for said in [
            format!(
                " of 2 copied. {} is not a whole set, and is left as it is.",
                copies.join(&sets[0]).display()
            ),
            "1 request(s) in progress finished within the 30s grace. 1 session(s) ended. 1 design(s) closed, every \
             store released cleanly."
                .to_string(),
        ] {
            assert!(
                hosted.lines.iter().any(|l| l.ends_with(&said)),
                "{said}\n{:#?}",
                hosted.lines
            );
        }
        assert!(!hosted.lines.iter().any(|l| a_whole_set(l)));
        drop(hosted);
        // No copy left a store held or in doubt.
        for folder in ["open", "closed"] {
            hash_at(&root.join(folder).join(".reflow2").join("graph"), &run_dir);
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Signals that come while a copy is being taken are one more ask, answered after it, as in reflow2: one set at a
/// time, each under its own name, and none lost or half made.
#[cfg(all(unix, feature = "rocksdb"))]
#[test]
fn a_second_signal_during_a_copy_makes_one_more_set_after_it() {
    let (dir, root, run_dir) = root_and_run("copytwice");
    let a = make(&root, "first", &run_dir);
    let copies = dir.join("c");
    let mut hosted = Hosted::start(
        &root,
        &[
            "--http",
            "127.0.0.1:0",
            "--checkpoint-dir",
            copies.to_str().unwrap(),
        ],
        &[("FLO2_CORE_TEST_COPY_DELAY", &format!("{a}=2000"))],
    );
    hosted.signal(rustix::process::Signal::USR1);
    let held = format!("flo2-core: a test holds the copy of design {a} for 2000 ms.");
    hosted.wait_for(|l| l == held, "the first copy running");
    for _ in 0..3 {
        hosted.signal(rustix::process::Signal::USR1);
    }
    for _ in 0..2 {
        hosted.wait_for(a_whole_set, "a whole set");
    }
    // One set at a time: each is held, then whole.
    let in_order: Vec<bool> = hosted
        .said()
        .iter()
        .filter(|l| **l == held || a_whole_set(l))
        .map(|l| a_whole_set(l))
        .collect();
    assert_eq!(in_order, [false, true, false, true], "{:#?}", hosted.lines);
    // A stop now would find a third copy running, or make none: neither leaves another name.
    hosted.signal(rustix::process::Signal::TERM);
    let status = hosted
        .ended(Duration::from_secs(60))
        .expect("the program ends");
    assert_eq!(status.code(), Some(0), "{:#?}", hosted.lines);
    drop(hosted);
    let sets = sets_in(&copies);
    assert_eq!(sets.len(), 2, "{sets:?}");
    for set in &sets {
        assert!(!set.ends_with(".partial"), "{sets:?}");
        assert_eq!(id_beside(&copies.join(set).join("first").join("graph")), a);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A folder for the copies inside the folder of designs is refused before anything listens, however it is given, and
/// nothing is made. reflow2 takes one.
#[test]
fn a_folder_for_the_copies_inside_the_folder_of_designs_is_refused_at_start() {
    let root = folder("copyinside");
    let inside = root.join(".checkpoints");
    let (root_arg, inside_arg) = (root.to_str().unwrap(), inside.to_str().unwrap());
    let start = ["--registry-root", root_arg, "--http", "127.0.0.1:0"];
    let mut by_flag = start.to_vec();
    by_flag.extend_from_slice(&["--checkpoint-dir", inside_arg]);
    for refused in [
        run(&by_flag, &[]),
        run(&start, &[("REFLOW2_CHECKPOINT_DIR", inside_arg)]),
    ] {
        assert_eq!(refused.status.code(), Some(1), "{refused:?}");
        let said = String::from_utf8_lossy(&refused.stderr);
        assert!(
            said.starts_with(&format!(
                "Error: --checkpoint-dir (or REFLOW2_CHECKPOINT_DIR) names {inside_arg}, which is inside {root_arg}, \
                 where the designs are kept."
            )),
            "{said}"
        );
    }
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir_all(&root).unwrap();
}

/// reflow2 0.105.0's `acknowledge_gaps`, served for others, captured on 2026-12-21: one program behind a stand-in for
/// the trusted gateway (`REFLOW2_TRUSTED_GATEWAY=flo2.io`) and one with no gateway named, each serving one made-up
/// design, every call sent with the `_meta` the gateway sends, and each acknowledgement that was written read back
/// whole with its links (`captured/acknowledgements_served_for_others.json`). reflow2 was named `box-a` (its
/// `HOSTNAME`), and each design's id is written `<design>`.
#[cfg(feature = "rocksdb")]
const ACKNOWLEDGEMENTS_CAPTURED: &str =
    include_str!("captured/acknowledgements_served_for_others.json");

/// reflow2's answer as flo2-core gives it: its words where they point to what flo2-core does not keep, and the program's
/// own name (interface 10, section 8).
#[cfg(feature = "rocksdb")]
fn as_answered_here(theirs: &Value) -> Value {
    let mut answer = as_said_here(theirs);
    as_here::AsHere::new().named_as_here(&mut answer);
    answer
}

/// reflow2's words as flo2-core says them where reflow2 points to what flo2-core does not keep (interface 10, rule 7
/// and section 8): `add_contributor`, `check_intent_authority`, and the session's own `writes_for`.
#[cfg(feature = "rocksdb")]
fn as_said_here(theirs: &Value) -> Value {
    match theirs {
        Value::String(s) => {
            let mut s = s
                .replace(
                    "Create them with add_contributor, or omit",
                    "Record them as a Contributor first, or omit",
                )
                .replace(
                    "says that needs a name, so check_intent_authority will report them. Pass",
                    "says that needs a name. Pass",
                )
                .replace(
                    "(Named by this session's `writes_for`, or by the request's `_meta` key",
                    "(Named by the request's `_meta` key",
                );
            const CALL: &str = "CALL `add_contributor` FIRST with id '";
            while let Some(at) = s.find(CALL) {
                let rest = &s[at + CALL.len()..];
                let id = &rest[..rest.find('\'').expect("the id is quoted")];
                let said = format!("{CALL}{id}', then");
                let here = format!("RECORD the Contributor '{id}' FIRST, then");
                s = s.replacen(&said, &here, 1);
            }
            Value::String(s)
        }
        Value::Array(items) => Value::Array(items.iter().map(as_said_here).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), as_said_here(v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The design's id written `<design>` wherever a reply carries it, as the capture writes reflow2's.
#[cfg(feature = "rocksdb")]
fn design_masked(reply: &Value) -> Value {
    match reply {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| {
                    let v = if k == "graph_id" {
                        json!("<design>")
                    } else {
                        design_masked(v)
                    };
                    (k.clone(), v)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(design_masked).collect()),
        other => other.clone(),
    }
}

/// flo2-core's reply of `tool` with the members it puts beside reflow2's fields where a reply shows who wrote
/// something taken off (build 7, step 7; interface 10, section 11), from the one place they are kept: at any depth,
/// except inside a `properties` object, which is as stored. What is left is what reflow2 answers.
#[cfg(feature = "rocksdb")]
fn without_who_acted(tool: &str, mut reply: Value) -> Value {
    fn take_off(value: &mut Value, members: &[&str]) {
        match value {
            Value::Object(map) => {
                map.retain(|name, _| !members.contains(&name.as_str()));
                for (name, inner) in map.iter_mut() {
                    if name != "properties" {
                        take_off(inner, members);
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|v| take_off(v, members)),
            _ => {}
        }
    }
    let kept: Value = serde_json::from_str(include_str!("../../tools/tests/shared/added.json"))
        .expect("added.json is JSON");
    let members: Vec<&str> = kept["beside_a_writer"]
        .as_array()
        .expect("added.json holds `beside_a_writer`")
        .iter()
        .filter(|row| row["tools"].as_array().unwrap().contains(&json!(tool)))
        .map(|row| row["member"].as_str().unwrap())
        .collect();
    take_off(&mut reply, &members);
    reply
}

/// Build 7 of 8, step 5: an acknowledgement is recorded as reflow2 records it on a design served for others. Behind
/// the trusted gateway, an approver must be the caller it named; with the caller established and no approver named,
/// the acknowledgement is written and the reply carries reflow2's note; a call the gateway names nobody on, and any
/// call where no gateway is named, is refused as reflow2 refuses it, signed or not, with nothing written. Every reply
/// and refusal is reflow2's, and so is each acknowledgement as stored: its decision, what it governs and its
/// signature, the acting agent's included.
/// What flo2-core says beside a writer where no agent was named (step 7) is taken off first.
#[cfg(feature = "rocksdb")]
#[test]
fn an_acknowledgement_served_for_others_is_recorded_and_refused_as_reflow2_does() {
    let captured: Value = serde_json::from_str(ACKNOWLEDGEMENTS_CAPTURED).unwrap();
    let mut differences = Vec::new();
    let mut compared = 0;
    for design in captured["designs"].as_array().unwrap() {
        let name = design["design"].as_str().unwrap();
        let (dir, root, run_dir) = root_and_run(&format!("ack-{name}"));
        let id = make(&root, name, &run_dir);
        let gateway: Vec<(&str, &str)> = design["gateway"]
            .as_str()
            .map(|g| vec![("REFLOW2_TRUSTED_GATEWAY", g)])
            .unwrap_or_default();
        let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &gateway);
        let (session, _) = Session::open(hosted.port(), &format!("/g/{id}/"));
        session.call(2, "create_nodes", json!({"nodes": design["seed"]}));
        for (n, call) in design["calls"].as_array().unwrap().iter().enumerate() {
            let label = call["label"].as_str().unwrap();
            let mut params = json!({"name": call["tool"], "arguments": call["args"]});
            if !call["meta"].is_null() {
                params["_meta"] = call["meta"].clone();
            }
            let answer = session.ask(10 + n as u64, "tools/call", params);
            let refused = !answer["error"].is_null() || answer["result"]["isError"] == json!(true);
            let (ours, theirs) = match (refused, call.get("reply"), call.get("refused")) {
                (false, Some(theirs), None) => {
                    let tool = call["tool"].as_str().unwrap();
                    let mut ours = without_who_acted(tool, data(&answer));
                    // What flo2-core says of the records a write wrote (interface 10, section 11).
                    ours.as_object_mut().unwrap().remove("records_written");
                    (design_masked(&ours), as_answered_here(theirs))
                }
                (true, None, Some(theirs)) => (json!(refusal(&answer)), as_answered_here(theirs)),
                _ => {
                    differences.push(format!("{name} / {label}: ours {answer}, theirs {call}"));
                    continue;
                }
            };
            if ours != theirs {
                differences.push(format!(
                    "{name} / {label}:\n  ours   {ours}\n  theirs {theirs}"
                ));
            }
            compared += 1;
        }
        drop(hosted);
        std::fs::remove_dir_all(&dir).unwrap();
    }
    assert_eq!(
        compared, 31,
        "every captured call is made: {differences:#?}"
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The first line the program answers to `message` over its input and output.
#[cfg(feature = "rocksdb")]
fn answered(
    input: &mut impl std::io::Write,
    output: &mut impl std::io::BufRead,
    message: &Value,
) -> Value {
    writeln!(input, "{message}").unwrap();
    input.flush().unwrap();
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line:?}"));
    assert_eq!(answer["id"], message["id"], "{answer}");
    answer
}

/// The one folder directly under `root` whose identity file names `id`, as flo2.io finds a design's folder
/// (`designFolderFinder` and `designStoreFiles`), which refuse to guess between two.
#[cfg(feature = "rocksdb")]
fn folders_naming(root: &Path, id: &str) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|dir| id_beside(&dir.join(".reflow2").join("graph")) == id)
        .collect()
}

/// What an export holds, by what names it: each record's properties, and each link.
#[cfg(feature = "rocksdb")]
fn held_in(
    export: &Value,
) -> (
    std::collections::BTreeMap<String, Value>,
    std::collections::BTreeSet<String>,
) {
    let nodes = export["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| {
            (
                format!("{} {}", n["node_type"], n["node_id"]),
                n["properties"].clone(),
            )
        })
        .collect();
    let edges = export["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| format!("{} {} {}", e["from_id"], e["edge_type"], e["to_id"]))
        .collect();
    (nodes, edges)
}

/// flo2.io makes a design beside the engine that serves the rest, and removes one from the trash the same way: the
/// folder of designs is read at each request, so a design made while the program runs is served at its address with no
/// restart, and one whose folder is removed is no such design, and is not made again by being asked for.
#[cfg(feature = "rocksdb")]
#[test]
fn a_design_made_while_the_program_runs_is_served_with_no_restart_and_one_removed_is_no_such_design()
 {
    let (dir, root, run_dir) = root_and_run("made");
    // The flags and the settings flo2.io starts the engine with, on an empty folder.
    let mut hosted = Hosted::start(
        &root,
        &[
            "--registry-max-open",
            "64",
            "--http",
            "127.0.0.1:0",
            "--registry-idle",
            "2s",
        ],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let port = hosted.port();
    let id = make(&root, "solar-still-1a2b3c", &run_dir);
    // The upgrade check of flo2.io: one opening at the address, answered 200 with the line naming the gateway.
    let (session, opened) = Session::open(port, &format!("/g/{id}/"));
    let opening = opened["result"]["instructions"].as_str().unwrap();
    assert!(
        opening.contains("BEHIND A TRUSTED GATEWAY (`flo2.io`)"),
        "{opening}"
    );
    two_people(&session);
    assert_eq!(
        session.call(2, "design_identity", json!({}))["graph_id"],
        id
    );
    let own = root.join("solar-still-1a2b3c");
    assert_eq!(folders_naming(&root, &id), std::slice::from_ref(&own));
    // Removed as the trash is emptied, once nobody uses it.
    hosted.wait_for(
        |l| l == format!("flo2-core: closed design {id} (idle); 0 session(s) ended."),
        "the design closed",
    );
    std::fs::remove_dir_all(&own).unwrap();
    let gone = post(port, &format!("/g/{id}/"), OPENING);
    assert_eq!(gone.status, 404, "{gone:#?}");
    assert!(!own.exists(), "asking for a design makes none");
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A copy of a design made exactly as flo2.io's `copies.ts` makes one: the original exported through the engine that
/// serves it, a new design made, the document given to it by its path without the original's id and hashes, the person
/// looked for, the entry that says where the copy came from written as theirs, and the input closed. The copy keeps
/// its own id, holds every record and link of the original, and is served at its own address with no restart; the
/// original is unchanged, and nothing written to one is seen on the other.
///
/// `copies.ts` calls `add_contributor` when the original does not hold the person. That is not one of the tools kept
/// here, so the person is one the original holds; the read before it, which finds nobody, is held for an unknown id.
#[cfg(feature = "rocksdb")]
#[test]
fn a_copy_made_as_flo2_io_makes_one_is_a_design_of_its_own_with_the_same_records() {
    let (dir, root, run_dir) = root_and_run("copy");
    let original = make(&root, "greenhouse-aaaaaa", &run_dir);
    let hosted = Hosted::start(
        &root,
        &["--http", "127.0.0.1:0"],
        &[("REFLOW2_TRUSTED_GATEWAY", "flo2.io")],
    );
    let port = hosted.port();
    let (on_original, _) = Session::open(port, &format!("/g/{original}/"));
    two_people(&on_original);
    let ann = json!({"reflow2/writes_for": "who:ann"});
    data(&on_original.call_with(
        2,
        "add_requirement",
        json!({"id": "req:stays-dry", "name": "Stays dry",
               "statement": "The beds stay dry in a storm."}),
        ann.clone(),
    ));
    data(&on_original.call_with(
        3,
        "add_capability",
        json!({"id": "cap:sheds-rain", "name": "Sheds rain", "satisfies": "req:stays-dry",
               "description": "The roof sheds rain away from the beds."}),
        ann,
    ));

    // 1. The original, exported through the engine: the document comes back, and names its design.
    let export = on_original.call(4, "export_graph", json!({}));
    assert_eq!(export["graph_id"], original);
    let (nodes, edges) = held_in(&export);
    // What an import must not take: the original's id, and the hashes made over it.
    let mut document = export.as_object().unwrap().clone();
    for key in ["graph_id", "content_hash", "prev_content_hash"] {
        document.remove(key);
    }

    // 2. A new design.
    let copy = make(&root, "my-greenhouse-bbbbbb", &run_dir);
    assert_ne!(copy, original);
    let store = root
        .join("my-greenhouse-bbbbbb")
        .join(".reflow2")
        .join("graph");
    let written = store.with_file_name("copied-from.json");
    std::fs::write(&written, Value::Object(document).to_string()).unwrap();

    // 3. One session on it, each call as the gateway sends it, each answer on one line.
    let mut child = started_as_the_gateway_does(&store, &run_dir);
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let opening: Value = serde_json::from_str(OPENING).unwrap();
    answered(&mut input, &mut output, &opening);
    writeln!(
        input,
        r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
    )
    .unwrap();
    let mut call = |id: u64, name: &str, arguments: Value, meta: Option<Value>| {
        let mut params = json!({"name": name, "arguments": arguments});
        if let Some(meta) = meta {
            params["_meta"] = meta;
        }
        data(&answered(
            &mut input,
            &mut output,
            &json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params}),
        ))
    };
    let imported = call(2, "import_graph", json!({"path": written}), None);
    assert_eq!(imported["nodes_written"], json!(nodes.len()), "{imported}");
    assert_eq!(imported["edges_written"], json!(edges.len()), "{imported}");
    assert!(
        imported["skipped_edges"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "{imported}"
    );
    assert_eq!(
        call(3, "get_node", json!({"id": "who:nobody"}), None)["node"],
        Value::Null
    );
    assert!(call(4, "get_node", json!({"id": "who:bo"}), None)["node"].is_object());
    let entry = format!("chg:copied-from-{original}-20260102t030405678z");
    call(
        5,
        "add_change_event",
        json!({"id": entry, "name": "Copied from \"Greenhouse\"", "change_type": "scope_change",
               "subject": "record", "detected_at": "2026-01-02",
               "summary": format!("Bo made this design as their own copy of \"Greenhouse\" ({original}).")}),
        Some(json!({"reflow2/writes_for": "who:bo"})),
    );
    drop(input);
    assert!(
        child.wait().unwrap().success(),
        "the session ends with 0; it said: {}",
        said_in(&run_dir)
    );
    std::fs::remove_file(&written).unwrap();

    // The copy keeps the id it was made with, and each id is named by one folder.
    assert_eq!(id_beside(&store), copy);
    assert_eq!(folders_naming(&root, &original).len(), 1);
    assert_eq!(folders_naming(&root, &copy).len(), 1);

    // 4. Served at its own address by the engine that was running all along, holding what the original held, and one
    // entry more, by the person who copied it.
    let (on_copy, _) = Session::open(port, &format!("/g/{copy}/"));
    let copied = on_copy.call(2, "export_graph", json!({}));
    assert_eq!(copied["graph_id"], copy);
    let (copied_nodes, copied_edges) = held_in(&copied);
    let mut more = copied_nodes.clone();
    for (name, properties) in &nodes {
        assert_eq!(more.remove(name).as_ref(), Some(properties), "{name}");
    }
    assert_eq!(
        more.keys().collect::<Vec<_>>(),
        [&format!("\"ChangeEvent\" \"{entry}\"")]
    );
    assert!(copied_edges.is_superset(&edges), "{copied_edges:#?}");
    assert_eq!(
        copied_edges.difference(&edges).collect::<Vec<_>>(),
        [&format!("\"{entry}\" \"AUTHORED_BY\" \"who:bo\"")]
    );

    // The original is unchanged, and what is written to the copy is not seen on it.
    on_copy.call(
        3,
        "add_requirement",
        json!({"id": "req:bos-idea", "name": "Bo's idea", "statement": "A rain barrel."}),
    );
    assert_eq!(
        on_original.call(5, "get_node", json!({"id": "req:bos-idea"}))["node"],
        Value::Null
    );
    assert_eq!(
        on_original.call(6, "export_graph", json!({}))["content_hash"],
        export["content_hash"]
    );
    drop(hosted);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// flo2 keeps a copy of a design served by the engine in a file, taken as its `ops/flo2-design-copy` takes it: the
/// design exported over HTTP, imported from the shell into a throwaway store, whose identity file must then name the
/// design's own id, and exported from the shell over the file. The content hash must be the engine's.
#[cfg(feature = "rocksdb")]
#[test]
fn a_design_taken_from_the_engine_through_the_shell_keeps_its_id_and_its_content_hash() {
    let (dir, root, run_dir) = root_and_run("taken");
    let id = make(&root, "greenhouse-cccccc", &run_dir);
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let (session, _) = Session::open(hosted.port(), &format!("/g/{id}/"));
    two_people(&session);
    let export = session.call(2, "export_graph", json!({}));
    drop(hosted);
    let store = dir.join("s").join(".reflow2").join("graph");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    let (taken, kept) = (dir.join("taken.json"), dir.join("kept.json"));
    std::fs::write(&taken, export.to_string()).unwrap();
    std::fs::write(&kept, "{}").unwrap();
    let place = store.to_str().unwrap();
    let env = [("XDG_RUNTIME_DIR", run_dir.to_str().unwrap())];
    let imported = run(
        &["--graph-path", place, "--import", taken.to_str().unwrap()],
        &env,
    );
    assert!(imported.status.success(), "{imported:?}");
    assert_eq!(id_beside(&store), id);
    let args = json!({"path": kept, "overwrite": true}).to_string();
    let exported = run(
        &[
            "--graph-path",
            place,
            "--call",
            "export_graph",
            "--args",
            &args,
        ],
        &env,
    );
    assert!(exported.status.success(), "{exported:?}");
    let receipt: Value = serde_json::from_slice(&exported.stdout).unwrap();
    assert_eq!(receipt["content_hash"], export["content_hash"]);
    assert_eq!(receipt["path"], json!(kept), "{receipt}");
    assert!(receipt["wrote"].is_string(), "{receipt}");
    let back: Value = serde_json::from_str(&std::fs::read_to_string(&kept).unwrap()).unwrap();
    assert_eq!(back["graph_id"], id);
    assert_eq!(back["content_hash"], export["content_hash"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The container's entry (`docker/entry.sh`), run on this machine with the settings and the arguments flo2.io's start
/// command gives the container, and with settings of reflow2's that flo2-core does not read: it starts the program
/// hosted. So a flag the entry passes and the program does not take fails here, where no container runs, and not
/// first in a release (reflow2 published five images that ended at once for that reason).
#[cfg(unix)]
#[test]
fn the_containers_entry_starts_the_program_with_flo2_ios_settings_and_arguments() {
    let dir = folder("entry");
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docker/entry.sh");
    let program = Path::new(env!("CARGO_BIN_EXE_flo2-core"));
    // The program is found on the PATH, as it is in the container.
    let mut path = program.parent().unwrap().as_os_str().to_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let entry_with = |args: &[&str]| {
        let mut command = Command::new("sh");
        command.arg(&entry).args(args).env("PATH", &path);
        for name in [
            "REFLOW2_REGISTRY_ROOT",
            "REFLOW2_GRAPH_PATH",
            "REFLOW2_ALLOW_HOST",
        ] {
            command.env_remove(name);
        }
        command
    };
    let mut hosted = Hosted::started_by(
        entry_with(&["--registry-max-open", "64"]),
        &[
            ("REFLOW2_REGISTRY_ROOT", dir.to_str().unwrap()),
            ("REFLOW2_TRUSTED_GATEWAY", "flo2.io"),
            ("REFLOW2_BIND", "127.0.0.1:0"),
            ("REFLOW2_ALLOW_HOST", "design.example"),
            ("REFLOW2_GRAPH_PATH", "/data/graphs/default/graph"),
            ("REFLOW2_PROFILE", "full"),
            ("REFLOW2_HUB_VIEW_BUDGET_MS", "25000"),
        ],
    );
    assert!(
        hosted
            .lines
            .iter()
            .any(|l| l.contains("the trusted gateway `flo2.io` names the caller")),
        "{:#?}",
        hosted.lines
    );
    let port = hosted.port();
    assert_eq!(send(port, "GET", "/readyz", &[], "").status, 200);
    let allowed = send_as_written(
        port,
        "GET /g/abcdabcdabcdabcd/ HTTP/1.1\r\nHost: design.example\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(allowed.status, 404, "past the host names: {allowed:#?}");
    // The entry becomes the program, so a container's stop reaches it: the process started is the program itself.
    if let Ok(said) = std::fs::read(format!("/proc/{}/cmdline", hosted.child.id())) {
        assert!(said.starts_with(b"flo2-core\0"), "{said:?}");
    }
    hosted.child.kill().unwrap();

    // One design over HTTP is reflow2's way that flo2-core does not have: the entry says so, and starts nothing.
    let refused = entry_with(&[])
        .env("REFLOW2_GRAPH_PATH", "/data/graphs/default/graph")
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(
        said.contains("REFLOW2_GRAPH_PATH") && said.contains("REFLOW2_REGISTRY_ROOT"),
        "{said}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
