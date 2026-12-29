//! The holder (detailed design 13, choice R7, and section 8, "The holder"): two sessions on one machine share one
//! design through the holder the program starts itself.
//!
//! Each test runs the program as a coding agent's client runs it, over its input and output, with a runtime folder
//! of its own (`XDG_RUNTIME_DIR`), so the holders it starts, their sockets and their logs are its own, and with the
//! holder's idle time shortened (`FLO2_CORE_HOLDER_IDLE`), so no holder outlives its test by a minute.
//!
//! Held here: two sessions both read and write one design, and the store is free once the last has gone; the
//! holder's folder and socket are this account's alone, and a folder that is not is refused (a second account to
//! knock with is not at hand where the tests run, so what keeps one out is held: the rights, and the holder's check
//! of who connects, which is read in its source); the holder stops after its idle time, and not while a session is
//! on it; programs started at once make one holder; a call from the shell on a held design goes through it, and ends
//! only once the store is free; a relative path names a file in the folder of the program the caller started; what a session says with
//! `working_on`, and its count, are its own; `mint_seat` is served beside the holder, and says a seat it mints
//! cannot be followed. The last test times a start and a call through the holder.

#![cfg(feature = "rocksdb")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::{
    DirBuilderExt as _, FileTypeExt as _, MetadataExt as _, PermissionsExt as _,
};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The folders of one test: where its designs and working folders are, and its runtime folder.
struct Folders {
    root: PathBuf,
    run: PathBuf,
}

impl Folders {
    /// Short names: a socket's path may be at most 103 bytes long.
    fn new(n: u32) -> Self {
        let root = std::env::temp_dir().join(format!("fch-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let run = root.join("r");
        std::fs::create_dir_all(&run).unwrap();
        Folders { root, run }
    }

    /// A design's place, named on the command line, as flo2.io and a plugin with `--graph-path` name one.
    fn place(&self, name: &str) -> PathBuf {
        self.root.join(name).join(".flo2").join("graph")
    }

    /// This account's folder in the runtime folder, as the holder makes it.
    fn ours(&self) -> PathBuf {
        self.run
            .join(format!("flo2-core-{}", this_account(&self.root)))
    }

    /// The program, in `folder`, with this test's runtime folder and the holder's idle time `idle`, in seconds.
    fn program(&self, folder: &Path, idle: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_flo2-core"));
        command
            .current_dir(folder)
            .env("XDG_RUNTIME_DIR", &self.run)
            .env("FLO2_CORE_HOLDER_IDLE", idle);
        command
    }

    /// The one socket and the one log in this account's folder.
    fn socket_and_log(&self) -> (PathBuf, PathBuf) {
        let found = |extension: &str| -> Vec<PathBuf> {
            std::fs::read_dir(self.ours())
                .map(|entries| {
                    entries
                        .filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| p.extension().is_some_and(|x| x == extension))
                        .collect()
                })
                .unwrap_or_default()
        };
        let (sockets, logs) = (found("sock"), found("log"));
        assert_eq!(logs.len(), 1, "one log: {logs:?}");
        let socket = logs[0].with_extension("sock");
        assert!(
            sockets.iter().all(|s| *s == socket),
            "one socket: {sockets:?}"
        );
        (socket, logs[0].clone())
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// This account's number: the owner of a file it has just made.
fn this_account(folder: &Path) -> u32 {
    std::fs::metadata(folder).unwrap().uid()
}

/// A session over the program's input and output.
struct Session {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
}

impl Session {
    fn start(mut command: Command) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the program starts");
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let mut session = Session {
            child,
            input,
            output,
            next: 1,
        };
        let opened = session.ask(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "the-holder-test", "version": "1"}}),
        );
        assert_eq!(opened["result"]["serverInfo"]["name"], "flo2-core");
        let line = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(session.input, "{line}").unwrap();
        session
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.input, "{line}").unwrap();
        self.input.flush().unwrap();
        loop {
            let mut reply = String::new();
            assert!(
                self.output.read_line(&mut reply).unwrap() > 0,
                "the program ended before it answered"
            );
            let reply: Value = serde_json::from_str(&reply).expect("one JSON message per line");
            if reply["id"] == json!(id) {
                return reply;
            }
        }
    }

    /// A call's data; the reply must not be refused.
    fn call(&mut self, tool: &str, args: Value) -> Value {
        let reply = self.ask("tools/call", json!({"name": tool, "arguments": args}));
        assert!(
            reply["error"].is_null() && reply["result"]["isError"] != json!(true),
            "{tool} was refused: {reply}"
        );
        reply["result"]["structuredContent"].clone()
    }

    /// Close the input, as a client does when it ends, and wait for the program to end.
    fn stop(self) {
        let Session {
            mut child, input, ..
        } = self;
        drop(input);
        let status = child.wait().unwrap();
        assert!(status.success(), "the program ended with {status}");
    }
}

/// Requirements with words of their own, so that none is refused as a near duplicate of another.
const APART: [(&str, &str, &str); 8] = [
    (
        "req:a-door-locks",
        "A door locks",
        "The front door locks when it is pulled shut.",
    ),
    (
        "req:rain-is-measured",
        "Rain is measured",
        "The gauge reports rainfall in millimetres each hour.",
    ),
    (
        "req:bread-rises",
        "Bread rises",
        "The dough doubles in volume within ninety minutes.",
    ),
    (
        "req:a-bell-rings",
        "A bell rings",
        "The bell sounds at noon on every weekday.",
    ),
    (
        "req:the-lamp-dims",
        "The lamp dims",
        "The lamp lowers its light after sunset.",
    ),
    (
        "req:seeds-sprout",
        "Seeds sprout",
        "Planted seeds show green shoots within a week.",
    ),
    (
        "req:the-kettle-whistles",
        "The kettle whistles",
        "The kettle whistles once the water boils.",
    ),
    (
        "req:tyres-hold-air",
        "Tyres hold air",
        "A tyre keeps its pressure for a month.",
    ),
];

/// The arguments that add requirement `n` of `APART`.
fn requirement(n: usize) -> Value {
    let (id, name, statement) = APART[n];
    json!({"id": id, "name": name, "statement": statement})
}

/// Requirement `n`'s id and statement.
fn said(n: usize) -> (&'static str, &'static str) {
    (APART[n].0, APART[n].2)
}

fn statement(session: &mut Session, id: &str) -> Value {
    session.call("get_node", json!({"id": id}))["node"]["properties"]["statement"].clone()
}

/// Wait up to `seconds` for `done`.
fn within(seconds: u64, mut done: impl FnMut() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < until {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    done()
}

/// The store at `place` can be opened by another process: no one holds it.
fn free(place: &Path) -> bool {
    match store::Store::open(
        &store::Place::Folder(place.to_path_buf()),
        &callpath::key_spaces(),
        store::OpenMode::OpenExisting,
    ) {
        Ok(store) => {
            store.close().unwrap();
            true
        }
        Err(_) => false,
    }
}

/// The holders running for `place`, read from each process's command line (Linux).
fn holders_of(place: &Path) -> usize {
    let real = std::fs::canonicalize(place).unwrap_or_else(|_| place.to_path_buf());
    let wanted = real.to_string_lossy().into_owned();
    std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(|e| e.ok())
        .filter_map(|e| std::fs::read(e.path().join("cmdline")).ok())
        .map(|raw| {
            raw.split(|b| *b == 0)
                .map(|a| String::from_utf8_lossy(a).into_owned())
                .collect::<Vec<_>>()
        })
        .filter(|args| args.iter().any(|a| a == "--hold") && args.contains(&wanted))
        .count()
}

fn shell(command: &mut Command) -> Output {
    command
        .stdin(Stdio::null())
        .output()
        .expect("the program ran")
}

#[test]
fn two_sessions_on_one_design_both_read_and_write_and_the_store_is_free_when_both_have_gone() {
    let folders = Folders::new(1);
    let place = folders.place("design");
    let start = || {
        let mut command = folders.program(&folders.root, "5");
        command.arg("--graph-path").arg(&place);
        Session::start(command)
    };
    let mut first = start();
    let mut second = start();
    first.call("add_requirement", requirement(0));
    assert_eq!(statement(&mut second, said(0).0), said(0).1);
    second.call("add_requirement", requirement(1));
    assert_eq!(statement(&mut first, said(1).0), said(1).1);
    assert!(
        !free(&place),
        "the holder holds the store while a session is on it"
    );
    first.stop();
    assert_eq!(statement(&mut second, said(0).0), said(0).1);
    second.stop();
    let gone = Instant::now();
    // The program ended only once the holder had let the store go: another process may open it at once, while the
    // holder stays for its idle time.
    assert!(
        free(&place),
        "the store is free once the last session has gone"
    );
    let (socket, log) = folders.socket_and_log();
    assert!(
        socket.exists(),
        "the holder stays for its idle time; {:.2} s after the last session, its log says:\n{}",
        gone.elapsed().as_secs_f64(),
        std::fs::read_to_string(&log).unwrap_or_default()
    );
    // A session started in that time joins the same holder, which opens the store again.
    let mut third = start();
    assert_eq!(statement(&mut third, said(1).0), said(1).1);
    third.stop();
    assert_eq!(holders_of(&place), 1, "one holder served all three");
}

#[test]
fn the_holders_folder_and_socket_are_this_accounts_alone_and_a_folder_that_is_not_is_refused() {
    let folders = Folders::new(2);
    let place = folders.place("design");
    let mut command = folders.program(&folders.root, "1");
    command.arg("--graph-path").arg(&place);
    let session = Session::start(command);
    let ours = std::fs::symlink_metadata(folders.ours()).unwrap();
    assert!(ours.is_dir());
    assert_eq!(ours.uid(), this_account(&folders.root));
    assert_eq!(
        ours.mode() & 0o777,
        0o700,
        "only this account may open the folder"
    );
    let (socket, log) = folders.socket_and_log();
    let socket_found = std::fs::symlink_metadata(&socket).unwrap();
    assert!(socket_found.file_type().is_socket());
    assert_eq!(
        socket_found.mode() & 0o777,
        0o600,
        "only this account may open the socket"
    );
    assert_eq!(std::fs::metadata(&log).unwrap().mode() & 0o777, 0o600);
    session.stop();

    // A folder another account could open is never used: the program ends, saying why, and nothing is made.
    let open_to_others = Folders::new(3);
    std::fs::DirBuilder::new()
        .mode(0o755)
        .create(open_to_others.ours())
        .unwrap();
    std::fs::set_permissions(
        open_to_others.ours(),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    let elsewhere = open_to_others.place("design");
    let mut command = open_to_others.program(&open_to_others.root, "1");
    let ended = command
        .arg("--graph-path")
        .arg(&elsewhere)
        .stdin(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(ended.status.code(), Some(1));
    let words = String::from_utf8_lossy(&ended.stderr);
    assert!(
        words.contains("cannot be used: other accounts may open it (its rights are 755)"),
        "{words}"
    );
    assert!(!elsewhere.exists(), "nothing was made");
    assert_eq!(std::fs::read_dir(open_to_others.ours()).unwrap().count(), 0);
}

#[test]
fn the_holder_stops_after_its_idle_time_and_not_while_a_session_is_on_it() {
    let folders = Folders::new(4);
    let place = folders.place("design");
    let mut command = folders.program(&folders.root, "1");
    command.arg("--graph-path").arg(&place);
    let mut session = Session::start(command);
    session.call("add_requirement", requirement(0));
    // Longer than the idle time, with a session on it: still served.
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(statement(&mut session, said(0).0), said(0).1);
    let (socket, log) = folders.socket_and_log();
    session.stop();
    let left = Instant::now();
    assert!(socket.exists());
    assert!(
        within(10, || !socket.exists() && holders_of(&place) == 0),
        "the holder stopped after its idle time"
    );
    let stopped_after = left.elapsed().as_secs_f64();
    assert!(
        stopped_after >= 0.9,
        "not before its idle time: {stopped_after:.2} s"
    );
    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(logged.contains("no session for 1 seconds"), "{logged}");
    assert!(
        logged.trim_end().ends_with("the holder stopped"),
        "{logged}"
    );
}

#[test]
fn programs_started_at_once_make_one_holder_and_share_one_design() {
    let folders = Folders::new(5);
    let place = folders.place("design");
    const AT_ONCE: usize = 4;
    let sessions: Vec<Session> = std::thread::scope(|scope| {
        let started: Vec<_> = (0..AT_ONCE)
            .map(|_| {
                scope.spawn(|| {
                    let mut command = folders.program(&folders.root, "1");
                    command.arg("--graph-path").arg(&place);
                    Session::start(command)
                })
            })
            .collect();
        started.into_iter().map(|s| s.join().unwrap()).collect()
    });
    let mut sessions = sessions;
    // A holder that lost the lock ends at once; the one that took it stays.
    assert!(
        within(5, || holders_of(&place) == 1),
        "one holder for {AT_ONCE} programs: {}",
        holders_of(&place)
    );
    for (n, session) in sessions.iter_mut().enumerate() {
        session.call("add_requirement", requirement(n));
    }
    for session in &mut sessions {
        for n in 0..AT_ONCE {
            assert_eq!(statement(session, said(n).0), said(n).1);
        }
    }
    for session in sessions {
        session.stop();
    }
}

/// A call from the shell through a holder with no session on it ends only once the store is free, as a session's
/// program does, so a script that makes a call and then copies, moves or removes the design's folder never meets the
/// store being closed. Until 2026-12-22 the call ended as soon as its answer had come: the store was still locked
/// after 300 calls of 300, and in 9 of them a store file was written while the folder was being removed. Several
/// calls, a write and a read each time, so a store that closes quickly is not passed over.
#[test]
fn a_call_from_the_shell_through_a_holder_ends_only_once_the_store_is_free() {
    let folders = Folders::new(11);
    let place = folders.place("called");
    let place_text = place.to_str().unwrap();
    let mut session = Session::start({
        let mut command = folders.program(&folders.root, "10");
        command.args(["--graph-path", place_text]);
        command
    });
    session.call("add_requirement", requirement(0));
    session.stop();
    assert!(free(&place), "a session's program ends with the store free");
    let id = said(0).0;
    for n in 1..6 {
        for (tool, args) in [
            ("add_requirement", requirement(n)),
            ("get_node", json!({ "id": id })),
        ] {
            assert_eq!(holders_of(&place), 1, "the holder is there to be called");
            let answered = shell(folders.program(&folders.root, "10").args([
                "--graph-path",
                place_text,
                "--call",
                tool,
                "--args",
                &args.to_string(),
            ]));
            assert!(answered.status.success(), "{answered:?}");
            assert!(
                free(&place),
                "the store is free when `{tool}` {n} has ended"
            );
        }
    }
}

#[test]
fn a_call_from_the_shell_on_a_held_design_goes_through_the_holder_and_paths_are_the_callers() {
    let folders = Folders::new(6);
    let place = folders.place("design");
    let (here, there) = (folders.root.join("here"), folders.root.join("there"));
    std::fs::create_dir_all(&here).unwrap();
    std::fs::create_dir_all(&there).unwrap();
    let mut command = folders.program(&here, "1");
    command.arg("--graph-path").arg(&place);
    let mut session = Session::start(command);
    session.call("add_requirement", requirement(0));

    // The holder holds the store, so a shell that opened it itself would be refused: these go through the holder.
    let read = shell(
        folders
            .program(&there, "1")
            .arg("--graph-path")
            .arg(&place)
            .arg("--call")
            .arg("get_node")
            .arg("--args")
            .arg(json!({"id": said(0).0}).to_string()),
    );
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    let printed: Value = serde_json::from_slice(&read.stdout).unwrap();
    assert_eq!(printed["node"]["properties"]["statement"], said(0).1);
    let wrote = shell(
        folders
            .program(&there, "1")
            .arg("--graph-path")
            .arg(&place)
            .arg("--call")
            .arg("add_requirement")
            .arg("--args")
            .arg(requirement(1).to_string()),
    );
    assert_eq!(wrote.status.code(), Some(0), "{wrote:?}");
    assert_eq!(statement(&mut session, said(1).0), said(1).1);
    // Served for reading only, as the shell was started, though the holder writes for others.
    let refused = shell(
        folders
            .program(&there, "1")
            .arg("--graph-path")
            .arg(&place)
            .arg("--read-only")
            .arg("--call")
            .arg("add_requirement")
            .arg("--args")
            .arg(requirement(2).to_string()),
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let missing = session.ask(
        "tools/call",
        json!({"name": "get_node", "arguments": {"id": said(2).0}}),
    );
    assert!(
        missing["result"]["structuredContent"]["node"]["properties"]["statement"].is_null(),
        "nothing was written: {missing}"
    );

    // A relative path names a file in the folder of the program the caller started, not the holder's.
    let exported = shell(
        folders
            .program(&there, "1")
            .arg("--graph-path")
            .arg(&place)
            .arg("--call")
            .arg("export_graph")
            .arg("--args")
            .arg(r#"{"path": "from-the-shell.json"}"#),
    );
    assert_eq!(exported.status.code(), Some(0), "{exported:?}");
    assert!(there.join("from-the-shell.json").is_file());
    let receipt = session.call("export_graph", json!({"path": "from-the-session.json"}));
    assert!(here.join("from-the-session.json").is_file());
    assert_eq!(
        Path::new(receipt["path"].as_str().unwrap()),
        std::fs::canonicalize(here.join("from-the-session.json")).unwrap()
    );
    let imported = session.call(
        "import_graph",
        json!({"path": "from-the-session.json", "merge": true}),
    );
    assert!(imported.get("nodes_written").is_some(), "{imported}");
    session.stop();

    // With no holder running, the shell opens the design itself, as before.
    assert!(within(10, || holders_of(&place) == 0));
    let alone = shell(
        folders
            .program(&there, "1")
            .arg("--graph-path")
            .arg(&place)
            .arg("--call")
            .arg("get_node")
            .arg("--args")
            .arg(json!({"id": said(1).0}).to_string()),
    );
    assert_eq!(alone.status.code(), Some(0), "{alone:?}");
    assert_eq!(
        holders_of(&place),
        0,
        "a call from the shell starts no holder"
    );
}

/// Calls from the shell started at once on `place`, one for each of `calls`, with no holder: each one's output.
fn at_once(folders: &Folders, place: &Path, calls: &[(&str, Value)]) -> Vec<Output> {
    let started: Vec<Child> = calls
        .iter()
        .map(|(tool, args)| {
            folders
                .program(&folders.root, "1")
                .arg("--graph-path")
                .arg(place)
                .args(["--call", tool, "--args", &args.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("the program starts")
        })
        .collect();
    started
        .into_iter()
        .map(|child| child.wait_with_output().expect("the program ran"))
        .collect()
}

/// Reported from use as F-001 (2026-12-29): with no holder running, a call from the shell opened the store itself and
/// was refused at once when another call had it, 20 of 25 in five rounds of five. The cause: of the three ways this
/// program opens a store on a person's own machine, only the holder's waited for one held for a moment. So all three
/// are held here: calls on a design that is there, first writes that all find none, and a call beside a process that
/// lets the store go a while later.
#[test]
fn calls_from_the_shell_at_once_with_no_holder_wait_their_turn_and_each_is_answered() {
    let folders = Folders::new(12);
    // First writes at once: one makes the design, and the others write into it.
    for round in 0..3 {
        let place = folders.place(&format!("made-{round}"));
        let writes: Vec<_> = (0..5)
            .map(|n| ("add_requirement", requirement(n)))
            .collect();
        for answered in at_once(&folders, &place, &writes) {
            assert!(answered.status.success(), "{answered:?}");
        }
        // Then reads and writes at once on the design that is there; every first write is found.
        let mut calls: Vec<_> = (0..5)
            .map(|n| ("get_node", json!({"id": said(n).0})))
            .collect();
        calls.extend((5..8).map(|n| ("add_requirement", requirement(n))));
        let answers = at_once(&folders, &place, &calls);
        for (n, answered) in answers.iter().enumerate() {
            assert!(answered.status.success(), "{answered:?}");
            if n < 5 {
                let printed: Value = serde_json::from_slice(&answered.stdout).unwrap();
                assert_eq!(printed["node"]["properties"]["statement"], said(n).1);
            }
        }
        assert_eq!(
            holders_of(&place),
            0,
            "a call from the shell starts no holder"
        );
        assert!(free(&place), "the store is free when the calls have ended");
    }

    // A process that is no holder has the store, and lets it go after a second: the call waits for it.
    let place = folders.place("made-0");
    let held = store::Store::open(
        &store::Place::Folder(place.clone()),
        &callpath::key_spaces(),
        store::OpenMode::OpenExisting,
    )
    .unwrap();
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        held.close().unwrap();
    });
    let asked = Instant::now();
    let answered = at_once(&folders, &place, &[("get_node", json!({"id": said(7).0}))]);
    letting_go.join().unwrap();
    assert!(answered[0].status.success(), "{:?}", answered[0]);
    assert!(
        asked.elapsed() >= Duration::from_millis(900),
        "the store was held while the call asked, so the call waited: {:?}",
        asked.elapsed()
    );
}

/// A program stopped between making the store and the design's first record leaves a store with nothing in it. A read
/// says there is no design yet, and the next write makes it there. Until 2026-12-29 every call was refused for good:
/// "the store holds no design's identity".
#[test]
fn a_design_whose_maker_was_stopped_before_its_first_record_is_made_by_the_next_write() {
    let folders = Folders::new(14);
    let place = folders.place("stopped");
    store::Store::open(
        &store::Place::Folder(place.clone()),
        &callpath::key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap()
    .close()
    .unwrap();
    let call = |tool: &str, args: Value| {
        shell(
            folders
                .program(&folders.root, "1")
                .arg("--graph-path")
                .arg(&place)
                .args(["--call", tool, "--args", &args.to_string()]),
        )
    };
    let read = call("get_node", json!({"id": said(0).0}));
    let told = format!(
        "{}{}",
        String::from_utf8_lossy(&read.stdout),
        String::from_utf8_lossy(&read.stderr)
    );
    assert!(told.contains("There is no design at"), "{told}");
    let written = call("add_requirement", requirement(0));
    assert!(
        written.status.success(),
        "{}",
        String::from_utf8_lossy(&written.stderr)
    );
    let read = call("get_node", json!({"id": said(0).0}));
    assert!(String::from_utf8_lossy(&read.stdout).contains(said(0).1));
}

/// A requirement tied to nothing: a write that touches no increment.
fn outside(n: usize) -> Value {
    requirement(n + 1)
}

#[test]
fn what_a_session_says_with_working_on_and_its_count_are_its_own() {
    let folders = Folders::new(7);
    let place = folders.place("design");
    let start = || {
        let mut command = folders.program(&folders.root, "1");
        command.arg("--graph-path").arg(&place);
        Session::start(command)
    };
    let mut first = start();
    first.call(
        "plan_epoch",
        json!({"id": "epoch:open", "name": "The open increment", "epoch_type": "milestone", "sequence": 5}),
    );
    first.call("add_requirement", requirement(0));
    first.call(
        "create_edge",
        json!({"edge_type": "SCHEDULED_FOR", "from_id": said(0).0, "to_id": "epoch:open"}),
    );
    first.call(
        "plan_epoch",
        json!({"id": "epoch:other", "name": "The other", "epoch_type": "milestone", "sequence": 50}),
    );
    let mut second = start();
    let write = |session: &mut Session, n: usize, working_on: Option<&str>| {
        let mut args = outside(n);
        if let Some(id) = working_on {
            args["working_on"] = json!(id);
        }
        session.call("add_requirement", args)["increment"].clone()
    };
    let its = write(&mut first, 0, Some("epoch:other"));
    assert_eq!(
        (its["epoch_id"].as_str(), its["by"].as_str()),
        (Some("epoch:other"), Some("session")),
        "{its}"
    );
    // The second session never said it: its writes are counted against the increment the design works out.
    let theirs = write(&mut second, 1, None);
    assert_eq!(
        (theirs["epoch_id"].as_str(), theirs["by"].as_str()),
        (Some("epoch:open"), Some("worked_out")),
        "{theirs}"
    );
    // The first keeps what it said.
    let kept = write(&mut first, 2, None);
    assert_eq!(
        (kept["epoch_id"].as_str(), kept["by"].as_str()),
        (Some("epoch:other"), Some("session")),
        "{kept}"
    );
    // The count is each session's: the first's third write outside the increments is asked, the second's second
    // is not.
    assert!(
        write(&mut first, 3, None).get("ask").is_some(),
        "the first is asked"
    );
    assert!(
        write(&mut second, 4, None).get("ask").is_none(),
        "the second is not"
    );
    first.stop();
    second.stop();
    // A session started again starts from the increment the design works out.
    let mut again = start();
    let fresh = write(&mut again, 5, None);
    assert_eq!(fresh["by"], "worked_out", "{fresh}");
    again.stop();
}

#[test]
fn files_the_holder_keeps_that_are_removed_while_it_runs_are_made_again_and_new_sessions_join_the_same_design()
 {
    let folders = Folders::new(9);
    let place = folders.place("design");
    let start = || {
        let mut command = folders.program(&folders.root, "5");
        command.arg("--graph-path").arg(&place);
        Session::start(command)
    };
    let mut first = start();
    first.call("add_requirement", requirement(0));
    let (socket, log) = folders.socket_and_log();

    // The socket removed while a session is on the holder: a program started next joins it within its wait.
    std::fs::remove_file(&socket).unwrap();
    let removed = Instant::now();
    let mut second = start();
    let joined_after = removed.elapsed();
    assert!(
        joined_after < Duration::from_secs(30),
        "joined after {joined_after:?}"
    );
    assert_eq!(statement(&mut second, said(0).0), said(0).1);
    second.call("add_requirement", requirement(1));
    assert_eq!(statement(&mut first, said(1).0), said(1).1);
    assert!(
        within(5, || holders_of(&place) == 1),
        "one holder serves both"
    );
    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(
        logged.contains("this holder's socket at") && logged.contains("it was made again"),
        "{logged}"
    );

    // The whole folder removed, socket and log, as a cleaner of the temporary folder removes it.
    std::fs::remove_dir_all(folders.ours()).unwrap();
    let mut third = start();
    assert_eq!(statement(&mut third, said(1).0), said(1).1);
    assert_eq!(statement(&mut first, said(0).0), said(0).1);
    assert!(
        within(5, || holders_of(&place) == 1),
        "one holder serves all three"
    );
    let rights = std::fs::metadata(folders.ours())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(
        rights, 0o700,
        "the folder is made again for this account alone"
    );
    for made in [&socket, &log] {
        let rights = std::fs::metadata(made).unwrap().permissions().mode() & 0o777;
        assert_eq!(rights, 0o600, "{} is this account's alone", made.display());
    }
    assert!(
        within(5, || std::fs::read_to_string(&log)
            .is_ok_and(|text| text.contains("this holder's log at"))),
        "the holder says in its log made again that it made it again"
    );
    first.stop();
    second.stop();
    third.stop();
    assert!(
        free(&place),
        "the store is free once the last session has gone"
    );
}

/// A seat's parts: the machine, the process, and eight hexadecimal characters.
fn parts(seat: &Value) -> (String, String, String) {
    let seat = seat.as_str().expect("a seat");
    let parts: Vec<&str> = seat.rsplitn(3, ':').collect();
    assert_eq!(parts.len(), 3, "{seat}");
    assert!(
        parts[0].len() == 8 && parts[0].chars().all(|c| c.is_ascii_hexdigit()),
        "{seat}"
    );
    assert!(parts[1].parse::<u32>().is_ok(), "{seat}");
    (parts[2].into(), parts[1].into(), parts[0].into())
}

/// `mint_seat` is served beside the holder (detailed design 13, choice R7): each session on one design gets a seat of
/// its own from the one process that serves them all, and reads that nothing ties it to the connection, so a claim
/// carrying it cannot be followed. A call from the shell that opened the design itself serves only that call, and
/// reads that it can (reflow2's `serving_many_sessions`).
#[test]
fn mint_seat_is_served_beside_the_holder_and_reads_its_liveness_from_the_shared_session() {
    let folders = Folders::new(10);
    let place = folders.place("design");
    let start = || {
        let mut command = folders.program(&folders.root, "1");
        command.arg("--graph-path").arg(&place);
        Session::start(command)
    };
    let (mut first, mut second) = (start(), start());
    let one = first.call("mint_seat", json!({}));
    let two = second.call("mint_seat", json!({}));
    let again = first.call("mint_seat", json!({}));
    let (machine, process, _) = parts(&one["seat"]);
    assert_eq!(
        (machine.clone(), process.clone()),
        {
            let (m, p, _) = parts(&two["seat"]);
            (m, p)
        },
        "one process serves both sessions"
    );
    assert_ne!(
        process,
        first.child.id().to_string(),
        "the holder, not the session's program, serves the call"
    );
    let seats: std::collections::BTreeSet<&str> = [&one, &two, &again]
        .iter()
        .map(|reply| reply["seat"].as_str().unwrap())
        .collect();
    assert_eq!(seats.len(), 3, "every mint is a seat of its own");
    for reply in [&one, &two] {
        let liveness = reply["liveness_of_this_seat"].as_str().unwrap();
        assert!(
            liveness.starts_with("UNOBSERVABLE for this seat"),
            "{liveness}"
        );
        assert!(
            reply["carry_it"]
                .as_str()
                .unwrap()
                .starts_with("Pass this as `seat`")
        );
    }
    first.stop();
    second.stop();

    // With no holder running, the shell opens the design itself and serves this one call.
    assert!(within(10, || holders_of(&place) == 0));
    let alone = shell(
        folders
            .program(&folders.root, "1")
            .arg("--graph-path")
            .arg(&place)
            .arg("--call")
            .arg("mint_seat"),
    );
    assert_eq!(alone.status.code(), Some(0), "{alone:?}");
    let printed: Value = serde_json::from_slice(&alone.stdout).unwrap();
    let (alone_machine, _, _) = parts(&printed["seat"]);
    assert_eq!(alone_machine, machine);
    assert!(
        printed["liveness_of_this_seat"]
            .as_str()
            .unwrap()
            .starts_with("Tracked. This process serves exactly this session"),
        "{printed}"
    );
}

#[test]
fn a_start_and_a_call_through_the_holder_are_timed() {
    let folders = Folders::new(8);
    let place = folders.place("design");
    let start = || {
        let started = Instant::now();
        let mut command = folders.program(&folders.root, "5");
        command.arg("--graph-path").arg(&place);
        let session = Session::start(command);
        (started.elapsed().as_secs_f64(), session)
    };
    let (first_start, mut first) = start();
    println!("TIME start, no holder running, design made at start: {first_start:.3} s");
    let nodes: Vec<Value> = (0..1000)
        .map(|n| {
            json!({"node_type": "Requirement", "node_id": format!("req:r{n:04}"),
                   "properties": {"name": format!("Record {n}"), "statement": format!("Record {n} holds.")}})
        })
        .collect();
    first.call(
        "import_graph",
        json!({"document": {"graph_id": "0123456789abcdef", "nodes": nodes, "edges": []}}),
    );
    let (joining, second) = start();
    println!("TIME start, joining a holder with the design open: {joining:.3} s");
    second.stop();
    first.stop();
    let (opening, mut third) = start();
    println!("TIME start, joining a holder that let the design go: {opening:.3} s");
    let mut through = Vec::new();
    for n in 0..200 {
        let sent = Instant::now();
        statement(&mut third, &format!("req:r{:04}", (n * 7) % 1000));
        through.push(sent.elapsed().as_secs_f64() * 1000.0);
    }
    third.stop();
    let median = |times: &mut Vec<f64>| {
        times.sort_by(f64::total_cmp);
        (times[times.len() / 2], times[times.len() * 95 / 100])
    };
    let (m, p95) = median(&mut through);
    println!("TIME get_node through the holder: median {m:.3} ms, 95th {p95:.3} ms");

    // The same call with the design opened in this process, as a program serving it itself does: what the holder
    // adds is the difference.
    assert!(within(10, || free(&place)));
    let program = callpath::Program::new(callpath::VERSION).unwrap();
    let opened = store::Store::open(
        &store::Place::Folder(place.clone()),
        &callpath::key_spaces(),
        store::OpenMode::OpenExisting,
    )
    .unwrap();
    let design =
        callpath::put_together(&store::Place::Folder(place.clone()), opened, None).unwrap();
    let connection = callpath::session::Connection {
        way: callpath::session::WayOfRunning::OwnMachine,
        allows: callpath::session::Allows {
            open_files: true,
            reach_out: true,
            read_only: false,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        program_stale: Some(false),
        through_shell: false,
        working_folder: None,
        design_folder: None,
        export_note: None,
        serves_many: false,
        machine: "this-machine".into(),
    };
    let counts = callpath::session::Counts::default();
    let facts = callpath::session::CallFacts::nobody_named();
    let mut direct = Vec::new();
    for n in 0..200 {
        let sent = Instant::now();
        let args = json!({"id": format!("req:r{:04}", (n * 7) % 1000)});
        let ready = match program.prepare(
            "get_node",
            args.as_object().cloned(),
            &connection,
            &facts,
            &counts,
        ) {
            callpath::Stage::Ready(ready) => ready,
            callpath::Stage::Answered(_) => panic!("get_node was answered before it ran"),
        };
        let answered = program.run(&design, ready, &facts).unwrap();
        assert_ne!(answered.is_error, Some(true));
        direct.push(sent.elapsed().as_secs_f64() * 1000.0);
    }
    let (m, p95) = median(&mut direct);
    println!(
        "TIME get_node in the process that opened the design: median {m:.3} ms, 95th {p95:.3} ms"
    );
    design.take_apart().unwrap().close().unwrap();
}
