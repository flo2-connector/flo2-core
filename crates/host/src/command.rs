//! The command line (detailed design 13, choice R8).
//!
//! Flags keep reflow2 0.105.0's names. Each build adds the flags its way of running reads, and no
//! flag is accepted before the way that reads it exists: build 1 serves one design on a person's own
//! machine, and runs one tool from the shell; build 2 imports a design from the shell; build 6 adds `--hold`, which
//! only the program itself passes, when it starts the holder (choice R7); build 7 adds the hosted way, every design
//! in one folder over HTTP, with reflow2's hosted flags under their names and the two added for the new limits.
//!
//! A flag the chosen way does not read is refused before anything opens, as reflow2 refuses a flag a one-shot mode
//! does not read (`one_shot.rs`, `gate`). Only what the command line says is refused: a value taken from the
//! environment, or a default, is not the caller's word for this run, and is left alone, as in reflow2. So flo2.io,
//! which sets `REFLOW2_TRUSTED_GATEWAY` for every program it starts, makes a design over the input and output as it
//! did.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use clap::parser::ValueSource;
use clap::{CommandFactory as _, FromArgMatches as _, Parser};

/// The default place of a design on a person's own machine (choice R9).
pub const DEFAULT_GRAPH_PATH: &str = "./.flo2/graph";

/// The largest request one HTTP call may carry when nothing sets it: rmcp's own, as in reflow2.
pub const DEFAULT_MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;

/// The smallest limit on a request that is accepted, as in reflow2.
const MIN_REQUEST_BYTES: usize = 64 * 1024;

/// The largest limit on a request that is accepted, as in reflow2.
const MAX_REQUEST_BYTES: usize = 512 * 1024 * 1024;

/// flo2-core: a design server for coding agents.
#[derive(Debug, Parser)]
#[command(name = "flo2-core", version, about)]
pub struct Command {
    /// The design's store. Named on the command line, a store is made there at start when none is
    /// there; on the default place it is made at the first write.
    #[arg(long, value_name = "PATH")]
    pub graph_path: Option<PathBuf>,

    /// Serve the design for reading only: every write is refused.
    #[arg(long)]
    pub read_only: bool,

    /// Run one tool, print its reply as one line of JSON, and end.
    #[arg(long, value_name = "TOOL")]
    pub call: Option<String>,

    /// The tool's arguments for `--call`: JSON, `-` to read them from the input, or `@PATH`.
    #[arg(long, value_name = "JSON", requires = "call")]
    pub args: Option<String>,

    /// Load a design from an exported document and end, instead of serving: a path, or `-` for the input. It runs
    /// the `import_graph` tool, so everything that tool checks and refuses applies.
    #[arg(long, value_name = "FILE")]
    pub import: Option<String>,

    /// With `--import`: load a document written by a later version anyway. The import's report then says what
    /// was written that the document did not state.
    #[arg(long = "accept-newer", requires = "import")]
    pub accept_newer: bool,

    /// Join two people's exports of one design, record by record: git's merge driver, given git's three files, and where
    /// the file is in the project. The result is written over OURS; when both changed one thing, nothing is written, each
    /// is asked, and the run ends with 1. Once in each clone: `git config merge.flo2-core.driver 'flo2-core
    /// --merge-driver %O %A %B %P'`, with `design.json merge=flo2-core` in .gitattributes.
    #[arg(long = "merge-driver", value_names = ["BASE", "OURS", "THEIRS", "PATH"], num_args = 3..=4)]
    pub merge_driver: Vec<String>,

    /// With `--merge-driver`: which side one conflict takes, by the id it was asked under. Repeatable.
    #[arg(long, value_name = "ID=base|ours|theirs", requires = "merge_driver")]
    pub decide: Vec<String>,

    /// Set this repository up for an agent: `claude-code`, or `vscode-terminal`, VS Code's where MCP is blocked, which
    /// reaches the design with `--call`. Run it at the top of the repository. It writes slash commands, hooks and how the
    /// design is reached, for the team to commit; run again after an update, it refreshes them. A file somebody edited is
    /// left alone.
    #[arg(long = "set-up", value_name = "WAY", value_parser = crate::setting_up::WAYS)]
    pub set_up: Option<String>,

    /// Remove from this repository what `--set-up` wrote, but for the files somebody edited.
    #[arg(long = "take-out", value_name = "WAY", value_parser = crate::setting_up::WAYS)]
    pub take_out: Option<String>,

    /// With `--set-up` or `--take-out`: say what would be done to each file, and write nothing.
    #[arg(long)]
    pub preview: bool,

    /// Answer an agent's hook, whose event is on the input. The file `--set-up` writes runs it; a person never needs to.
    #[arg(long, hide = true, value_name = "AGENT", value_parser = ["vscode", crate::setting_up::CLAUDE])]
    pub hook: Option<String>,

    /// Hold the design at `--graph-path` for every session of this account on this machine. The program starts
    /// it itself; a person never needs to.
    #[arg(long, hide = true, requires = "graph_path")]
    pub hold: bool,

    /// Serve EVERY design under this folder over HTTP, each addressed as `/g/<graph_id>/`. Needs `--http`.
    #[arg(long, value_name = "DIR")]
    pub registry_root: Option<PathBuf>,

    /// The address to listen on, with `--registry-root`: `HOST:PORT`, bound as given, as reflow2 binds it. Bind a
    /// loopback address (`127.0.0.1:<port>`) unless something other than the gateway is meant to reach it. Port 0
    /// takes one the system hands out; the line the program prints once it listens names it.
    #[arg(long, value_name = "ADDR")]
    pub http: Option<String>,

    /// A host name or `host:port` this server may be reached at, beside the loopback names. Repeatable.
    #[arg(long = "http-allow-host", value_name = "HOST")]
    pub http_allow_host: Vec<String>,

    /// The gateway in front of this server, which authenticates every caller and names them on each call. With
    /// none named, a hosted server serves reads and proposals, and nobody can sign or settle.
    #[arg(
        long = "http-trusted-gateway",
        value_name = "NAME",
        env = "REFLOW2_TRUSTED_GATEWAY"
    )]
    pub http_trusted_gateway: Option<String>,

    /// The largest request one HTTP call may carry: a whole number of bytes, or one followed by KiB, MiB or GiB.
    /// Default 4 MiB; accepted from 64KiB to 512MiB.
    #[arg(
        long = "http-max-request-bytes",
        value_name = "SIZE",
        env = "REFLOW2_HTTP_MAX_REQUEST_BYTES",
        default_value = "4MiB",
        value_parser = parse_size
    )]
    pub http_max_request_bytes: usize,

    /// How many designs this server may hold open at once (default 64, choice R5).
    #[arg(long, value_name = "N", default_value_t = 64)]
    pub registry_max_open: usize,

    /// Close a design nobody has used for this long (default 15m; `0` never closes one for idleness). A number
    /// with `s`, `m` or `h`; a bare number is minutes.
    #[arg(long, value_name = "DURATION", default_value = "15m", value_parser = parse_idle)]
    pub registry_idle: Duration,

    /// How long a stopping server lets requests in progress finish (default 5s). A number with `s` or `m`; a bare
    /// number is seconds, and `0` does not wait.
    #[arg(long = "shutdown-grace", value_name = "DURATION", default_value = "5s", value_parser = parse_grace)]
    pub shutdown_grace: Duration,

    /// Where the signal SIGUSR1 puts a copy of every design in the folder, while the designs go on being served:
    /// `DIR/<UTC time>/<design folder>/graph`, with `result.json` beside the copies naming each design and any that
    /// could not be copied. The folder is `<UTC time>.partial` until it is whole. It may not be inside the folder of
    /// designs. On the same mount as the designs a copy is hard links and takes almost no room. No copy is ever
    /// deleted by this program. A copy is opened by flo2-core, not by reflow2. Without DIR the signal is logged and
    /// changes nothing.
    #[arg(
        long = "checkpoint-dir",
        value_name = "DIR",
        env = "REFLOW2_CHECKPOINT_DIR"
    )]
    pub checkpoint_dir: Option<PathBuf>,

    /// Memory, in MB, that every design store this process opens shares (default 128; at least 8 is used).
    #[arg(long, value_name = "MB", default_value_t = 128)]
    pub store_memory: usize,

    /// How many requests a hosted server answers at once (default 128, choice R5). A request past it waits up to
    /// 5 seconds for room, then is told to wait.
    #[arg(long = "calls-at-once", value_name = "N", default_value = "128", value_parser = parse_calls_at_once)]
    pub calls_at_once: usize,

    /// How long one hosted call may run before its stop signal is raised (default 300s, choice R5). A number with
    /// `s`, `m` or `h`; a bare number is seconds.
    #[arg(long = "call-time", value_name = "DURATION", default_value = "300s", value_parser = parse_call_time)]
    pub call_time: Duration,

    /// How long an answer is kept once it has been sent, so that a client whose connection broke can ask for it
    /// again (default 60s; `0` keeps none). A number with `s`, `m` or `h`; a bare number is seconds. An
    /// answer kept takes about three times its length in memory, so many exports of a large design in one minute can
    /// take more than a small container has. Behind a gateway that asks for no answer again, `0` is right.
    #[arg(long = "replies-kept", value_name = "DURATION", default_value = "60s", value_parser = parse_replies_kept)]
    pub replies_kept: Duration,

    /// The flags the command line gave, by their names in clap: what the caller asked of this run.
    #[arg(skip)]
    given: BTreeSet<String>,
}

/// The way a command line asks the program to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// One design on a person's own machine, over the program's input and output, through the holder.
    OwnMachine,
    /// The holder of one design, which the program starts itself (choice R7).
    Hold,
    /// One tool from the shell.
    Call,
    /// An import from the shell.
    Import,
    /// Two exports joined for git.
    MergeDriver,
    /// A repository set up for an agent, or that taken out.
    SetUp,
    /// The answer to an agent's hook.
    Hook,
    /// Every design in one folder over HTTP.
    Hosted,
}

impl Way {
    /// How the way is written in a refusal.
    fn named(self) -> &'static str {
        match self {
            Way::OwnMachine => "serving a design on this machine over the input and output",
            Way::Hold => "--hold",
            Way::Call => "--call",
            Way::Import => "--import",
            Way::MergeDriver => "--merge-driver",
            Way::SetUp => "a set-up",
            Way::Hook => "--hook",
            Way::Hosted => "--registry-root",
        }
    }

    /// The other flags this way reads, by their names in clap. Everything else given on the command line is refused.
    fn reads(self) -> &'static [&'static str] {
        match self {
            Way::OwnMachine => &["graph_path", "read_only"],
            Way::Hold => &["graph_path"],
            Way::Call => &["graph_path", "read_only", "args"],
            Way::Import => &["graph_path", "accept_newer"],
            Way::MergeDriver => &["decide"],
            Way::SetUp => &["set_up", "take_out", "preview"],
            Way::Hook => &["graph_path"],
            Way::Hosted => &[
                "registry_root",
                "http",
                "http_allow_host",
                "http_trusted_gateway",
                "http_max_request_bytes",
                "registry_max_open",
                "registry_idle",
                "shutdown_grace",
                "checkpoint_dir",
                "store_memory",
                "calls_at_once",
                "call_time",
                "replies_kept",
                "read_only",
            ],
        }
    }

    /// The flag that names the way itself.
    fn own(self) -> Option<&'static str> {
        match self {
            Way::OwnMachine | Way::Hosted | Way::SetUp => None,
            Way::Hook => Some("hook"),
            Way::Hold => Some("hold"),
            Way::Call => Some("call"),
            Way::Import => Some("import"),
            Way::MergeDriver => Some("merge_driver"),
        }
    }
}

/// The flags only the hosted way reads.
const HOSTED_ONLY: &[&str] = &[
    "registry_root",
    "http",
    "http_allow_host",
    "http_trusted_gateway",
    "http_max_request_bytes",
    "registry_max_open",
    "registry_idle",
    "shutdown_grace",
    "checkpoint_dir",
    "store_memory",
    "calls_at_once",
    "call_time",
    "replies_kept",
];

impl Command {
    /// The program's own command line, read as [`Command::read_from`] reads one; a line that cannot be read ends the
    /// program with clap's words and 2, as `parse` does.
    pub fn read() -> Self {
        Self::read_from(std::env::args_os()).unwrap_or_else(|e| e.exit())
    }

    /// A command line, with the flags it gave remembered, so a flag the chosen way does not read can be refused.
    pub fn read_from<I, T>(line: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let matches = Self::command().try_get_matches_from(line)?;
        let mut command = Self::from_arg_matches(&matches)?;
        command.given = Self::command()
            .get_arguments()
            .map(|arg| arg.get_id().as_str())
            .filter(|id| matches.value_source(id) == Some(ValueSource::CommandLine))
            .map(str::to_string)
            .collect();
        Ok(command)
    }

    /// The way the command line asks for.
    pub fn way(&self) -> Way {
        if self.hold {
            Way::Hold
        } else if self.set_up.is_some() || self.take_out.is_some() {
            Way::SetUp
        } else if self.hook.is_some() {
            Way::Hook
        } else if !self.merge_driver.is_empty() {
            Way::MergeDriver
        } else if self.import.is_some() {
            Way::Import
        } else if self.call.is_some() {
            Way::Call
        } else if self.registry_root.is_some() || self.http.is_some() {
            Way::Hosted
        } else {
            Way::OwnMachine
        }
    }

    /// reflow2's refusal of flags that ask one run for two things, or for opposite things, or that the way the run
    /// asks for does not read; `None` when the command line asks for one thing the program does.
    pub fn refused(&self) -> Option<String> {
        if self.hold && (self.call.is_some() || self.import.is_some() || self.read_only) {
            return Some(
                "--hold is how the program starts the holder of a design, which serves each session as it was \
                 started, and takes no --call, --import or --read-only. Nothing was opened and nothing was written."
                    .to_string(),
            );
        }
        if self.import.is_some() && self.call.is_some() {
            return Some(
                "--call and --import are each a mode of their own, and one run does one thing: pass one of \
                 them. Nothing was opened and nothing was written."
                    .to_string(),
            );
        }
        if self.set_up.is_some() && self.take_out.is_some() {
            return Some(
                "--set-up writes the files and --take-out removes them: pass one of them. Nothing was written.".to_string(),
            );
        }
        let way = self.way();
        // Said before the flags `--registry-root` does not read, since it was not given.
        if way == Way::Hosted && self.registry_root.is_none() {
            return Some(
                "--http serves every design under one folder here, each addressed as /g/<graph_id>/, so it needs \
                 --registry-root <DIR> to name the folder. flo2-core does not serve one design over HTTP: on a \
                 person's own machine it serves the design over the input and output, through the holder that \
                 shares it with every session. Nothing was opened and nothing was written."
                    .to_string(),
            );
        }
        if let Some(why) = self.not_read_by(way) {
            return Some(why);
        }
        if way != Way::Hosted {
            return None;
        }
        if self.http.is_none() {
            // reflow2's words (`main.rs`, the registry branch).
            return Some(
                "--registry-root serves SEVERAL designs and each is addressed as /g/<graph_id>/, so it needs \
                 --http to put them on. Add --http 127.0.0.1:<port>, or drop --registry-root to serve the single \
                 design at --graph-path over stdio."
                    .to_string(),
            );
        }
        None
    }

    /// reflow2's refusal of the flags given that `way` does not read, each with why (`one_shot.rs`, `gate`).
    fn not_read_by(&self, way: Way) -> Option<String> {
        let unread: Vec<String> = Self::command()
            .get_arguments()
            .map(|arg| arg.get_id().as_str().to_string())
            .filter(|id| self.given.contains(id))
            .filter(|id| way.own() != Some(id.as_str()) && !way.reads().contains(&id.as_str()))
            .collect();
        if unread.is_empty() {
            return None;
        }
        let names: Vec<String> = unread.iter().map(|id| long(id)).collect();
        let mut why = format!(
            "{} does not read {}, so this command was REFUSED rather than run with {} silently ignored. Nothing \
             was opened and nothing was written.",
            way.named(),
            names.join(", "),
            if names.len() == 1 { "it" } else { "them" }
        );
        for id in &unread {
            why.push_str(&format!(
                "\n  {} is not honoured by {}: {}",
                long(id),
                way.named(),
                why_not(id, way)
            ));
        }
        Some(why)
    }

    /// The design's place, and whether the command line named it.
    pub fn place(&self) -> (PathBuf, bool) {
        match &self.graph_path {
            Some(path) => (path.clone(), true),
            None => (PathBuf::from(DEFAULT_GRAPH_PATH), false),
        }
    }
}

/// A flag as a person types it, from its name in clap.
fn long(id: &str) -> String {
    Command::command()
        .get_arguments()
        .find(|arg| arg.get_id().as_str() == id)
        .and_then(|arg| arg.get_long())
        .map_or_else(|| id.to_string(), |l| format!("--{l}"))
}

/// Why the flag `id` means nothing to `way`, in a sentence that says what would work instead.
fn why_not(id: &str, way: Way) -> &'static str {
    match (id, way) {
        ("read_only", Way::Import) => {
            "--import writes the design, and --read-only refuses every write; the two ask for opposite things."
        }
        ("preview", _) => {
            "it says what --set-up or --take-out would do, and neither was asked for."
        }
        ("graph_path", Way::Hosted) => {
            "--registry-root serves every design under its folder, each found by the identity file beside its \
             store, so a place naming one design means nothing here."
        }
        ("store_memory", Way::OwnMachine | Way::Call | Way::Import) => {
            "on this machine a design is held by its holder, which every session shares, so one run cannot set \
             the memory its store uses; it is read when serving the designs of a folder over HTTP, with \
             --registry-root."
        }
        (id, Way::OwnMachine) if HOSTED_ONLY.contains(&id) => {
            "it is read only when serving the designs of a folder over HTTP, with --registry-root and --http."
        }
        _ => "this mode does not read it, so it would change nothing.",
    }
}

/// `--registry-idle`: a number with `s`, `m` or `h` (a bare number is minutes); `0` is never. reflow2's
/// `parse_idle`, with its words.
fn parse_idle(raw: &str) -> Result<Duration, String> {
    let raw = raw.trim();
    let (digits, unit) = match raw.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => raw.split_at(i),
        None => (raw, "m"),
    };
    let n: u64 = digits
        .parse()
        .map_err(|_| format!("'{raw}' is not a duration: use a number with s, m or h, e.g. 15m"))?;
    let secs = match unit {
        "s" => n,
        "m" => n.saturating_mul(60),
        "h" => n.saturating_mul(3600),
        other => {
            return Err(format!(
                "'{other}' is not a unit here: use s, m or h, e.g. 15m (or 0 to never close)"
            ));
        }
    };
    Ok(Duration::from_secs(secs))
}

/// A number read as seconds when it is digits alone, as `parse_idle` reads it otherwise.
fn seconds_unless_said(raw: &str) -> Result<Duration, String> {
    let raw = raw.trim();
    if !raw.is_empty() && raw.chars().all(|c| c.is_ascii_digit()) {
        parse_idle(&format!("{raw}s"))
    } else {
        parse_idle(raw)
    }
}

/// `--shutdown-grace`: a number with `s` or `m` (a bare number is seconds). reflow2's `parse_grace`, with its words.
fn parse_grace(raw: &str) -> Result<Duration, String> {
    seconds_unless_said(raw).map_err(|_| {
        format!(
            "'{}' is not a grace period: use a number with s or m, e.g. 5s (0 does not wait)",
            raw.trim()
        )
    })
}

/// `--call-time`: a number with `s`, `m` or `h` (a bare number is seconds), and not 0: the call's time bounds how
/// long a call holds its design and its view (detailed design 13, "The stop signal, and a call's time").
fn parse_call_time(raw: &str) -> Result<Duration, String> {
    match seconds_unless_said(raw) {
        Ok(time) if !time.is_zero() => Ok(time),
        _ => Err(format!(
            "'{}' is not a call's time: use a number of at least 1 with s, m or h, e.g. 300s (a bare number is \
             seconds). A call's time bounds how long a call holds its design, so 0, which would be no bound, is \
             refused",
            raw.trim()
        )),
    }
}

/// `--replies-kept`: a number with `s`, `m` or `h` (a bare number is seconds); 0 keeps none.
fn parse_replies_kept(raw: &str) -> Result<Duration, String> {
    seconds_unless_said(raw).map_err(|_| {
        format!(
            "'{}' is not a time to keep an answer for: use a number with s, m or h, e.g. 60s (0 keeps none)",
            raw.trim()
        )
    })
}

/// `--calls-at-once`: a whole number of at least 1.
fn parse_calls_at_once(raw: &str) -> Result<usize, String> {
    match raw.trim().parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err(format!(
            "'{}' is not a number of calls: use a whole number of at least 1, e.g. 128. A request past it waits up \
             to 5 seconds for room",
            raw.trim()
        )),
    }
}

/// `--http-max-request-bytes`: a whole number of bytes, or one followed by `KiB`, `MiB` or `GiB` (case-insensitive,
/// a space allowed), from 64KiB to 512MiB. reflow2's `request_size::parse`, with its words.
fn parse_size(text: &str) -> Result<usize, String> {
    let t = text.trim();
    let split = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    let (digits, unit) = t.split_at(split);
    let unit = unit.trim().to_ascii_lowercase();
    let not_a_size = || {
        format!(
            "{text:?} is not a size: write a whole number of bytes, or one followed by KiB, MiB or GiB (for example \
             16MiB)"
        )
    };
    let scale: usize = match unit.as_str() {
        "" | "b" => 1,
        "kib" => 1024,
        "mib" => 1024 * 1024,
        "gib" => 1024 * 1024 * 1024,
        _ => return Err(not_a_size()),
    };
    // An empty number is not a size. All digits and too long for a usize is one, only too large.
    if digits.is_empty() {
        return Err(not_a_size());
    }
    let n: usize = digits.parse().unwrap_or(usize::MAX);
    let bytes = n.saturating_mul(scale);
    if !(MIN_REQUEST_BYTES..=MAX_REQUEST_BYTES).contains(&bytes) {
        return Err(format!(
            "{text:?} is {bytes} bytes, outside what this server accepts: from {MIN_REQUEST_BYTES} to \
             {MAX_REQUEST_BYTES} (64KiB to 512MiB). A request is held whole in memory for the length of the call, \
             so the bound keeps one call from taking the machine"
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &[&str]) -> Command {
        let mut all = vec!["flo2-core"];
        all.extend_from_slice(line);
        Command::read_from(all).unwrap()
    }

    /// clap's words for a line it cannot read.
    fn not_read(line: &[&str]) -> String {
        let mut all = vec!["flo2-core"];
        all.extend_from_slice(line);
        Command::read_from(all).unwrap_err().to_string()
    }

    #[test]
    fn the_default_place_is_the_plugins() {
        let command = Command::parse_from(["flo2-core"]);
        assert_eq!(command.place(), (PathBuf::from("./.flo2/graph"), false));
    }

    #[test]
    fn args_without_call_is_refused() {
        assert!(Command::try_parse_from(["flo2-core", "--args", "{}"]).is_err());
    }

    #[test]
    fn import_runs_alone_and_writes() {
        let both = read(&["--import", "a.json", "--call", "get_node"]);
        assert_eq!(
            both.refused().unwrap(),
            "--call and --import are each a mode of their own, and one run does one thing: pass one of them. \
             Nothing was opened and nothing was written."
        );
        let read_only = read(&["--import", "-", "--read-only"]);
        assert_eq!(
            read_only.refused().unwrap(),
            "--import does not read --read-only, so this command was REFUSED rather than run with it silently \
             ignored. Nothing was opened and nothing was written.\n  --read-only is not honoured by --import: \
             --import writes the design, and --read-only refuses every write; the two ask for opposite things."
        );
        assert!(
            read(&["--import", "a.json", "--accept-newer"])
                .refused()
                .is_none()
        );
        assert!(Command::try_parse_from(["flo2-core", "--accept-newer"]).is_err());
    }

    #[test]
    fn the_holder_is_started_on_a_named_place_and_alone() {
        assert!(Command::try_parse_from(["flo2-core", "--hold"]).is_err());
        assert!(read(&["--graph-path", "g", "--hold"]).refused().is_none());
        for other in [
            &["--call", "get_node"][..],
            &["--import", "a.json"],
            &["--read-only"],
        ] {
            let mut line = vec!["--graph-path", "g", "--hold"];
            line.extend_from_slice(other);
            assert!(
                read(&line)
                    .refused()
                    .unwrap()
                    .starts_with("--hold is how the program starts the holder")
            );
        }
        assert!(
            read(&["--graph-path", "g", "--hold", "--http", "127.0.0.1:0"])
                .refused()
                .unwrap()
                .starts_with("--hold does not read --http, so this command was REFUSED")
        );
    }

    #[test]
    fn the_hosted_flags_are_read_under_reflow2s_names_with_its_defaults() {
        let hosted = read(&["--registry-root", "designs", "--http", "127.0.0.1:0"]);
        assert_eq!(hosted.way(), Way::Hosted);
        assert_eq!(hosted.refused(), None);
        assert_eq!(hosted.http_max_request_bytes, 4 * 1024 * 1024);
        assert_eq!(hosted.registry_idle, Duration::from_secs(15 * 60));
        assert_eq!(hosted.shutdown_grace, Duration::from_secs(5));
        assert_eq!(hosted.checkpoint_dir, None);
        assert_eq!(hosted.store_memory, 128);
        assert!(hosted.http_allow_host.is_empty());
        // Choice R5's starting numbers: reflow2 holds 8 designs unless set, and flo2.io sets 64.
        assert_eq!(hosted.registry_max_open, 64);
        assert_eq!(hosted.calls_at_once, 128);
        assert_eq!(hosted.call_time, Duration::from_secs(300));
        assert_eq!(hosted.replies_kept, Duration::from_secs(60));

        let set = read(&[
            "--registry-root",
            "designs",
            "--http",
            "0.0.0.0:8080",
            "--http-allow-host",
            "flo2.io",
            "--http-allow-host",
            "engine:8080",
            "--http-trusted-gateway",
            "flo2.io",
            "--http-max-request-bytes",
            "16MiB",
            "--registry-max-open",
            "2",
            "--registry-idle",
            "0",
            "--shutdown-grace",
            "0",
            "--checkpoint-dir",
            "copies",
            "--store-memory",
            "256",
            "--calls-at-once",
            "1",
            "--call-time",
            "2m",
            "--replies-kept",
            "0",
            "--read-only",
        ]);
        assert_eq!(set.refused(), None);
        assert_eq!(set.http.as_deref(), Some("0.0.0.0:8080"));
        assert_eq!(set.http_allow_host, ["flo2.io", "engine:8080"]);
        assert_eq!(set.http_trusted_gateway.as_deref(), Some("flo2.io"));
        assert_eq!(set.http_max_request_bytes, 16 * 1024 * 1024);
        assert_eq!(set.registry_max_open, 2);
        assert_eq!(set.registry_idle, Duration::ZERO);
        assert_eq!(set.shutdown_grace, Duration::ZERO);
        assert_eq!(set.checkpoint_dir, Some(PathBuf::from("copies")));
        assert_eq!(set.store_memory, 256);
        assert_eq!(set.calls_at_once, 1);
        assert_eq!(set.call_time, Duration::from_secs(120));
        assert_eq!(set.replies_kept, Duration::ZERO);
        assert!(set.read_only);
    }

    #[test]
    fn each_duration_and_size_is_read_as_reflow2_reads_it() {
        assert_eq!(parse_idle("15m"), Ok(Duration::from_secs(900)));
        assert_eq!(parse_idle("15"), Ok(Duration::from_secs(900)));
        assert_eq!(parse_idle("30s"), Ok(Duration::from_secs(30)));
        assert_eq!(parse_idle("2h"), Ok(Duration::from_secs(7200)));
        assert_eq!(parse_idle("0"), Ok(Duration::ZERO));
        assert_eq!(
            parse_idle("15x"),
            Err(
                "'x' is not a unit here: use s, m or h, e.g. 15m (or 0 to never close)".to_string()
            )
        );
        assert_eq!(
            parse_idle("m"),
            Err("'m' is not a duration: use a number with s, m or h, e.g. 15m".to_string())
        );

        assert_eq!(parse_grace("5"), Ok(Duration::from_secs(5)));
        assert_eq!(parse_grace("1m"), Ok(Duration::from_secs(60)));
        assert_eq!(parse_grace("0"), Ok(Duration::ZERO));
        assert_eq!(
            parse_grace("soon"),
            Err(
                "'soon' is not a grace period: use a number with s or m, e.g. 5s (0 does not wait)"
                    .to_string()
            )
        );

        assert_eq!(parse_size("4MiB"), Ok(4 * 1024 * 1024));
        assert_eq!(parse_size("16 mib"), Ok(16 * 1024 * 1024));
        assert_eq!(parse_size("65536"), Ok(65536));
        assert_eq!(parse_size("64KiB"), Ok(65536));
        assert_eq!(parse_size("512MiB"), Ok(512 * 1024 * 1024));
        let not_a_size = |text: &str| {
            format!(
                "{text:?} is not a size: write a whole number of bytes, or one followed by KiB, MiB or GiB (for \
                 example 16MiB)"
            )
        };
        assert_eq!(parse_size("4MB"), Err(not_a_size("4MB")));
        assert_eq!(parse_size("MiB"), Err(not_a_size("MiB")));
        assert_eq!(
            parse_size("1KiB"),
            Err(
                "\"1KiB\" is 1024 bytes, outside what this server accepts: from 65536 to 536870912 (64KiB to \
                 512MiB). A request is held whole in memory for the length of the call, so the bound keeps one call \
                 from taking the machine"
                    .to_string()
            )
        );
        assert!(
            parse_size("1GiB")
                .unwrap_err()
                .starts_with("\"1GiB\" is 1073741824 bytes, outside")
        );
        assert!(
            parse_size("99999999999999999999999")
                .unwrap_err()
                .contains("outside what this server accepts")
        );
    }

    #[test]
    fn the_two_added_limits_refuse_no_bound() {
        assert_eq!(parse_call_time("300"), Ok(Duration::from_secs(300)));
        assert_eq!(parse_call_time("5m"), Ok(Duration::from_secs(300)));
        for bad in ["0", "0s", "soon", ""] {
            assert!(
                parse_call_time(bad)
                    .unwrap_err()
                    .contains("is not a call's time"),
                "{bad}"
            );
        }
        assert_eq!(parse_calls_at_once("128"), Ok(128));
        for bad in ["0", "-1", "many"] {
            assert!(
                parse_calls_at_once(bad)
                    .unwrap_err()
                    .contains("is not a number of calls"),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_bad_value_is_refused_naming_the_flag() {
        for (line, words) in [
            (&["--registry-idle", "15x"][..], "'x' is not a unit here"),
            (
                &["--shutdown-grace", "soon"],
                "'soon' is not a grace period",
            ),
            (
                &["--http-max-request-bytes", "1KiB"],
                "outside what this server accepts",
            ),
            (&["--registry-max-open", "eight"], "--registry-max-open <N>"),
            (&["--store-memory", "many"], "--store-memory <MB>"),
            (&["--calls-at-once", "0"], "'0' is not a number of calls"),
            (&["--call-time", "0"], "'0' is not a call's time"),
            (
                &["--replies-kept", "soon"],
                "'soon' is not a time to keep an answer for",
            ),
        ] {
            let said = not_read(line);
            assert!(said.contains(words), "{line:?}: {said}");
            assert!(said.contains(line[0]), "{line:?} names the flag: {said}");
        }
    }

    #[test]
    fn the_hosted_way_needs_both_a_folder_and_an_address() {
        assert_eq!(
            read(&["--registry-root", "designs"]).refused().unwrap(),
            "--registry-root serves SEVERAL designs and each is addressed as /g/<graph_id>/, so it needs --http \
             to put them on. Add --http 127.0.0.1:<port>, or drop --registry-root to serve the single design at \
             --graph-path over stdio."
        );
        assert!(
            read(&["--http", "127.0.0.1:0"])
                .refused()
                .unwrap()
                .starts_with("--http serves every design under one folder here")
        );
        // With a place naming one design too, the answer is still about the folder, not about a flag nobody gave.
        assert!(
            read(&["--http", "127.0.0.1:0", "--graph-path", "g"])
                .refused()
                .unwrap()
                .starts_with("--http serves every design under one folder here")
        );
        assert!(
            read(&["--registry-root", "d", "--http", "0", "--graph-path", "g"])
                .refused()
                .unwrap()
                .starts_with(
                    "--registry-root does not read --graph-path, so this command was REFUSED"
                )
        );
    }

    #[test]
    fn a_hosted_flag_is_refused_by_every_other_way_when_the_command_line_gives_it() {
        let own = read(&["--registry-idle", "1m", "--calls-at-once", "4"]);
        assert_eq!(
            own.refused().unwrap(),
            "serving a design on this machine over the input and output does not read --registry-idle, \
             --calls-at-once, so this command was REFUSED rather than run with them silently ignored. Nothing was \
             opened and nothing was written.\n  --registry-idle is not honoured by serving a design on this \
             machine over the input and output: it is read only when serving the designs of a folder over HTTP, \
             with --registry-root and --http.\n  --calls-at-once is not honoured by serving a design on this \
             machine over the input and output: it is read only when serving the designs of a folder over HTTP, \
             with --registry-root and --http."
        );
        assert_eq!(
            read(&["--call", "get_node", "--http", "127.0.0.1:0"])
                .refused()
                .unwrap(),
            "--call does not read --http, so this command was REFUSED rather than run with it silently ignored. \
             Nothing was opened and nothing was written.\n  --http is not honoured by --call: this mode does not \
             read it, so it would change nothing."
        );
        assert!(
            read(&["--import", "a.json", "--store-memory", "64"])
                .refused()
                .unwrap()
                .contains(
                    "--store-memory is not honoured by --import: on this machine a design is held by its holder"
                )
        );
        // As every hosted flag, on a person's own machine and from the shell.
        for (line, way) in [
            (&["--checkpoint-dir", "c"][..], "serving a design on this"),
            (&["--call", "get_node", "--checkpoint-dir", "c"], "--call"),
            (&["--import", "a.json", "--checkpoint-dir", "c"], "--import"),
        ] {
            let said = read(line).refused().unwrap();
            assert!(
                said.starts_with(way) && said.contains("does not read --checkpoint-dir"),
                "{said}"
            );
        }
        // A default is not given: the ways that read none of the hosted flags take a line that names none.
        assert!(read(&["--graph-path", "g"]).refused().is_none());
        assert!(read(&["--call", "get_node"]).refused().is_none());
    }

    #[test]
    fn the_settings_reflow2_reads_from_the_environment_are_named_on_their_flags() {
        // flo2.io sets the gateway for every program it starts. That a value taken from there is not refused by
        // the other ways is held over the program itself (`crates/host/tests/over_http.rs`).
        let command = Command::command();
        let env_of = |id: &str| {
            command
                .get_arguments()
                .find(|arg| arg.get_id() == id)
                .and_then(|arg| arg.get_env())
                .map(|e| e.to_string_lossy().into_owned())
        };
        assert_eq!(
            env_of("http_trusted_gateway").as_deref(),
            Some("REFLOW2_TRUSTED_GATEWAY")
        );
        assert_eq!(
            env_of("http_max_request_bytes").as_deref(),
            Some("REFLOW2_HTTP_MAX_REQUEST_BYTES")
        );
        assert_eq!(
            env_of("checkpoint_dir").as_deref(),
            Some("REFLOW2_CHECKPOINT_DIR")
        );
    }
}
