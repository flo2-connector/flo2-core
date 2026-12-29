//! `tools/install.sh` when a download stalls (detailed design 13, "The plugin files (R9)", the install script).
//!
//! Reported from use as F-005 (2026-12-29): the script said it was fetching the program, and then nothing for over
//! five minutes, with no byte received. The cause: its one `curl` had no limit on a transfer that stalls and was never
//! asked again, so any stall was waited for without end. So the class is held here: a server that takes the
//! connection and says nothing, one that stops half way, one that stalls the first time only, and a file that is not
//! there, which is said at once and not asked for again.
//!
//! The script runs as it is. A `curl` put before the machine's on the PATH sends its requests to a server in this
//! test, over the same `curl`, and the release holds a stand-in for the program, a script that says a version. That
//! an install gives a working server is `the_plugin.rs`.

#![cfg(unix)]

use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// What the server does with a request for the program's archive.
#[derive(Clone, Copy, PartialEq)]
enum Server {
    Answers,
    SaysNothing,
    StopsHalfWay,
    StallsOnce,
    HasNoSuchFile,
}

/// How long a server here stalls: longer than any run of the script is given.
const STALL: Duration = Duration::from_secs(90);
/// How long a run is given. The script's own limit is set to 2 seconds, and it asks three times.
const GIVEN: Duration = Duration::from_secs(45);

fn run(command: &mut Command) -> String {
    let output = command.output().expect("the command runs");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn answer(mut to: TcpStream, server: Server, archive: &[u8], sums: &[u8], asked: &AtomicUsize) {
    let mut request = [0u8; 4096];
    let n = to.read(&mut request).unwrap_or(0);
    let for_sums = String::from_utf8_lossy(&request[..n]).contains("checksums.txt");
    let body = if for_sums { sums } else { archive };
    let mut sent = body.len();
    if !for_sums {
        let first = asked.fetch_add(1, Ordering::SeqCst) == 0;
        match server {
            Server::SaysNothing => return std::thread::sleep(STALL),
            Server::StopsHalfWay => sent /= 2,
            Server::StallsOnce if first => sent = 0,
            Server::HasNoSuchFile => {
                let _ = to.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
                return;
            }
            Server::Answers | Server::StallsOnce => {}
        }
    }
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = to.write_all(head.as_bytes());
    let _ = to.write_all(&body[..sent]);
    if sent < body.len() {
        std::thread::sleep(STALL);
    }
}

struct Ran {
    /// `None` when it was still running at the end of the time it was given.
    ended: Option<bool>,
    said: String,
    asked: usize,
    installed: bool,
}

/// The script, run with `server` in the place of GitHub.
fn install_from(name: &str, server: Server) -> Ran {
    let folder: PathBuf = std::env::temp_dir().join(format!("fin-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let program = |path: &Path, text: &str| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    program(
        &folder.join("release/flo2-core"),
        "#!/bin/sh\necho 'flo2-core 9.9.9'\n",
    );
    run(Command::new("tar")
        .args(["-czf", "a.tar.gz", "flo2-core"])
        .current_dir(folder.join("release")));
    let archive = std::fs::read(folder.join("release/a.tar.gz")).unwrap();
    let sum = run(Command::new("sh")
        .args([
            "-c",
            "(sha256sum a.tar.gz || shasum -a 256 a.tar.gz) 2> /dev/null",
        ])
        .current_dir(folder.join("release")));
    let sum = sum.split_whitespace().next().unwrap().to_string();
    let sums: String = ["linux-x86_64", "linux-arm64", "macos-x86_64", "macos-arm64"]
        .iter()
        .map(|machine| format!("{sum}  flo2-core-{machine}.tar.gz\n"))
        .collect();

    let listening = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listening.local_addr().unwrap().port();
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    std::thread::spawn(move || {
        let files = Arc::new((archive, sums));
        for to in listening.incoming().flatten() {
            let (files, counted) = (Arc::clone(&files), Arc::clone(&counted));
            std::thread::spawn(move || {
                answer(to, server, &files.0, files.1.as_bytes(), &counted);
            });
        }
    });
    let curl = run(Command::new("sh").args(["-c", "command -v curl"]));
    program(
        &folder.join("first/curl"),
        &format!(
            "#!/bin/sh\nfor a in \"$@\"; do\n  shift\n  case \"$a\" in https://*) a=\"http://127.0.0.1:{port}/${{a##*/}}\" ;; \
             esac\n  set -- \"$@\" \"$a\"\ndone\nexec {} --noproxy '*' \"$@\"\n",
            curl.trim()
        ),
    );
    let said = folder.join("said.txt");
    let output = std::fs::File::create(&said).unwrap();
    let mut child = Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/install.sh"))
        .env(
            "PATH",
            format!(
                "{}:{}",
                folder.join("first").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("FLO2_CORE_BIN_DIR", folder.join("bin"))
        .env("FLO2_CORE_VERSION", "v9.9.9")
        .env("FLO2_CORE_STALL", "2")
        .stdin(Stdio::null())
        .stdout(output.try_clone().unwrap())
        .stderr(output)
        .process_group(0)
        .spawn()
        .expect("sh runs the install script");
    let until = Instant::now() + GIVEN;
    let ended = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status.success());
        }
        if Instant::now() >= until {
            // The script and the curl it started, which are a process group of their own.
            let _ = Command::new("kill")
                .args(["-9", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let ran = Ran {
        ended,
        said: std::fs::read_to_string(&said).unwrap(),
        asked: asked.load(Ordering::SeqCst),
        installed: folder.join("bin/flo2-core").is_file(),
    };
    let _ = std::fs::remove_dir_all(&folder);
    ran
}

#[test]
fn a_server_that_answers_is_asked_once_and_the_program_is_installed() {
    let ran = install_from("answers", Server::Answers);
    assert_eq!(ran.ended, Some(true), "{}", ran.said);
    assert!(ran.installed && ran.asked == 1, "{}", ran.said);
}

#[test]
fn a_download_that_stalls_is_given_up_asked_for_again_and_then_refused_in_words() {
    let stalls = [
        ("silent", Server::SaysNothing),
        ("halfway", Server::StopsHalfWay),
    ];
    let runs = stalls.map(|(name, server)| std::thread::spawn(move || install_from(name, server)));
    for run in runs {
        let ran = run.join().unwrap();
        assert_eq!(ran.ended, Some(false), "it ends by itself: {}", ran.said);
        assert_eq!(ran.asked, 3, "{}", ran.said);
        assert!(ran.said.contains("trying again"), "{}", ran.said);
        assert!(ran.said.contains("nothing was installed"), "{}", ran.said);
        assert!(!ran.installed);
    }
}

#[test]
fn a_download_that_stalls_once_is_installed_by_the_second_try() {
    let ran = install_from("once", Server::StallsOnce);
    assert_eq!(ran.ended, Some(true), "{}", ran.said);
    assert!(ran.installed && ran.asked == 2, "{}", ran.said);
    assert!(ran.said.contains("trying again"), "{}", ran.said);
}

#[test]
fn a_file_that_is_not_there_is_said_at_once_and_not_asked_for_again() {
    let ran = install_from("none", Server::HasNoSuchFile);
    assert_eq!(ran.ended, Some(false), "{}", ran.said);
    assert_eq!(ran.asked, 1, "{}", ran.said);
    assert!(ran.said.contains("nothing was installed"), "{}", ran.said);
}
