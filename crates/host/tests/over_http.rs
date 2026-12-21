//! The hosted way over HTTP, as build 7 of 8, step 1, builds it (detailed design 13, section 3, "The ways of
//! starting"; section 8). The program is started as flo2.io's gateway starts reflow2 in its tests
//! (`services/edge-gateway/test/fixtures/ports.ts`): `--http 127.0.0.1:0` with `--registry-root`, the port read back
//! from the line it prints once it listens. It listens on the address the operator names, bound as given, as
//! reflow2 binds it, and answers a request with the refusal of step 1, which names the step that finds designs.
//!
//! No store is opened, so the file runs with either feature set.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// The environment settings reflow2 reads, removed from every program a test starts unless the test sets them.
const SETTINGS: [&str; 2] = ["REFLOW2_TRUSTED_GATEWAY", "REFLOW2_HTTP_MAX_REQUEST_BYTES"];

fn folder(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("flo2-core-over-http-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A program started hosted, stopped when dropped.
struct Hosted {
    child: Child,
    /// What it printed up to and with the line that says where it listens.
    lines: Vec<String>,
    /// The address that line names.
    address: String,
}

impl Hosted {
    /// Start the program on `root` with `args` and the settings `env`, and wait up to 30 seconds for the line that
    /// says where it listens, as the gateway's fixture waits.
    fn start(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
        command.arg("--registry-root").arg(root).args(args);
        for name in SETTINGS {
            command.env_remove(name);
        }
        command.envs(env.iter().copied());
        // Held by the guard from the start, so a test that fails while waiting still stops the program.
        let mut hosted = Self {
            child: command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .expect("the program starts"),
            lines: Vec::new(),
            address: String::new(),
        };
        let stderr = hosted.child.stderr.take().unwrap();
        let (said, heard) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { return };
                if said.send(line).is_err() {
                    return;
                }
            }
        });
        loop {
            let line = heard
                .recv_timeout(Duration::from_secs(30))
                .unwrap_or_else(|_| {
                    panic!(
                        "no line said where it listens; it printed: {:#?}",
                        hosted.lines
                    )
                });
            let address = listening_at(&line);
            hosted.lines.push(line);
            if let Some(address) = address {
                // The rest is read and dropped, so a full pipe never holds the program up.
                std::thread::spawn(move || while heard.recv().is_ok() {});
                hosted.address = address;
                return hosted;
            }
        }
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

/// A POST of `body` to `path` on the program at 127.0.0.1:`port`, with the headers a protocol client sends; the
/// status and everything that came back, the connection closed after it.
fn post(port: u16, path: &str, body: &str) -> (u16, String) {
    let address = format!("127.0.0.1:{port}");
    let mut stream = TcpStream::connect(&address).expect("the port takes a connection");
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nAccept: application/json, \
         text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut got = Vec::new();
    // A read that times out keeps what came before it.
    let _ = stream.read_to_end(&mut got);
    let text = String::from_utf8_lossy(&got).into_owned();
    let status = text
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, text)
}

const OPENING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"over-http-test","version":"0"}}}"#;

fn run(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
    command.args(args);
    for name in SETTINGS {
        command.env_remove(name);
    }
    command.envs(env.iter().copied());
    command.stdin(Stdio::null()).output().unwrap()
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
    // The caller rule is said first, as reflow2 says it, from the setting flo2.io sets.
    assert!(
        hosted.lines[0].starts_with(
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
fn a_request_over_http_gets_the_step_1_answer() {
    let root = folder("answer");
    let hosted = Hosted::start(&root, &["--http", "127.0.0.1:0"], &[]);
    let (status, said) = post(hosted.port(), "/g/0123456789abcdef/", OPENING);
    assert_eq!(status, 200, "{said}");
    for words in [
        "\"error\"",
        "This server does not serve designs over HTTP yet.",
        "finding the design that the address /g/0123456789abcdef/ names, in the folder --registry-root names, \
         comes with its second.",
        "Nothing was read and nothing was written.",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(
        std::fs::read_dir(&root).unwrap().count(),
        0,
        "nothing was written into the folder"
    );
    // The program goes on answering.
    let (again, said) = post(hosted.port(), "/g/another/", OPENING);
    assert_eq!(again, 200, "{said}");
    assert!(said.contains("the address /g/another/ names"), "{said}");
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
        loopback.lines[0].starts_with("flo2-core: WARNING — served for others"),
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
    let (status, said) = post(named.port(), "/g/0123456789abcdef/", OPENING);
    assert_eq!(status, 200, "{said}");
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
    // flo2.io sets both for every program it starts. From the environment they are not the caller's word.
    let from_settings = run(
        &read,
        &[
            ("REFLOW2_TRUSTED_GATEWAY", "flo2.io"),
            ("REFLOW2_HTTP_MAX_REQUEST_BYTES", "16MiB"),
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
