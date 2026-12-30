//! The plugin (detailed design 13, "The plugin files (R9)", and section 8; [the checks](../../../docs/checks.md),
//! section 2, row 10): it is installed in both formats and gives a working server.
//!
//! Held here: Claude Code's plugin (`.claude-plugin/plugin.json`) and the Agent Plugins plugin (`plugin.json` and
//! `mcp.json`) each name one server, `flo2-core`, started as `flo2-core` with no arguments and found on the PATH,
//! and carry no skills, hooks or commands; the plugin's version is the program's; and the program the check builds,
//! installed by `tools/install.sh` into an empty folder, from the program itself and from a release's files whose
//! sum is checked (packed and summed by `tools/pack-release.sh`, as the release workflow packs them), is started by
//! the plugin's own command line, lists its tools over its input and output, makes nothing in an empty project
//! folder on a read, refuses there the tools reflow2 0.105.0 does not answer in a folder with no design
//! (`get_instructions`, `get_skill` and `describe_schema` among them), and makes `./.flo2/graph` at the first
//! write. A second session, started the same way in the same folder while the first is open, reads back what the
//! first wrote, and the first what the second wrote: two sessions on one design through the installed plugin (build
//! 6 of 8, step 9). Once the first write has made the design, and in a session started where a design is, the agent
//! is shown the tools and the skills: the tool list, the opening instructions and three skill texts
//! (`get_instructions` and `get_skill`), by the program as installed. Started in the plugin's own folder, as the
//! Agent Plugins specification has a client start it, the program keeps the design in the first folder the client
//! offers, and with none offered refuses every call that needs a design and writes nothing (detailed design 13,
//! decided while building it on 2026-12-20).
//!
//! Each format's own validator runs in the check on GitHub (`.github/workflows/check.yml`): Claude Code's
//! `claude plugin validate`, and `tools/check-agent-plugin.py`, which validates the Agent Plugins files against the
//! specification's schemas.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

fn read(path: &str) -> Value {
    let path = root().join(path);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{} is not JSON: {e}", path.display()))
}

/// The one server, as each format names it.
const SERVER: &str = "flo2-core";
const AGENT_PLUGINS_MANIFEST: &str = "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json";
const AGENT_PLUGINS_SERVERS: &str = "https://agent-plugins.org/schemas/1.0.0/mcp.schema.json";

#[test]
fn both_formats_name_one_server_started_as_flo2_core_with_no_arguments_and_nothing_else() {
    let claude = read(".claude-plugin/plugin.json");
    assert_eq!(claude["name"], SERVER);
    assert_eq!(
        claude["mcpServers"],
        json!({SERVER: {"command": SERVER}}),
        "Claude Code's plugin names one server, the program on the PATH, with no arguments"
    );
    for part in [
        "skills",
        "hooks",
        "commands",
        "agents",
        "outputStyles",
        "lspServers",
    ] {
        assert!(
            claude.get(part).is_none(),
            "the plugin carries no {part}: the program serves the skills"
        );
    }

    let manifest = read("plugin.json");
    let servers = read("mcp.json");
    assert_eq!(manifest["$schema"], AGENT_PLUGINS_MANIFEST);
    assert_eq!(servers["$schema"], AGENT_PLUGINS_SERVERS);
    assert_eq!(
        servers["mcpServers"],
        json!({SERVER: {"type": "stdio", "command": SERVER}}),
        "the Agent Plugins file names the same command"
    );

    // The two manifests say the same of the plugin; only Claude Code's holds the server, which the Agent Plugins
    // format keeps in mcp.json.
    let mut said = manifest.as_object().unwrap().clone();
    said.remove("$schema");
    let mut claude_said = claude.as_object().unwrap().clone();
    claude_said.remove("mcpServers");
    assert_eq!(said, claude_said, "both manifests say the same");
    assert_eq!(said["license"], "Apache-2.0");

    // Both formats find skills, hooks and commands by fixed places at the plugin's root as well: none is there.
    // Nor is a `.mcp.json`, which Claude Code would also read as this repository's own servers.
    for place in ["skills", "hooks", "commands", "agents", ".mcp.json"] {
        assert!(
            !root().join(place).exists(),
            "{place} at the repository's root would be read as part of the plugin"
        );
    }
}

#[test]
fn the_plugins_version_is_the_programs() {
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(read(".claude-plugin/plugin.json")["version"], version);
    assert_eq!(read("plugin.json")["version"], version);
    let said = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .arg("--version")
        .output()
        .expect("the program starts");
    assert!(said.status.success());
    assert_eq!(
        String::from_utf8_lossy(&said.stdout).trim(),
        format!("flo2-core {version}")
    );
}

#[cfg(feature = "rocksdb")]
mod installed {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::path::{Path, PathBuf};
    use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

    use serde_json::{Value, json};

    use super::{SERVER, read, root};

    /// The folders of the test, removed when it ends. Short names: the holder's socket path is at most 103 bytes.
    struct Folders(PathBuf);

    impl Folders {
        fn new(test: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("fpl-{}-{test}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            Folders(folder)
        }

        fn empty(&self, name: &str) -> PathBuf {
            let folder = self.0.join(name);
            std::fs::create_dir_all(&folder).unwrap();
            assert_eq!(entries(&folder), 0);
            folder
        }
    }

    impl Drop for Folders {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn entries(folder: &Path) -> usize {
        std::fs::read_dir(folder).unwrap().count()
    }

    /// `tools/install.sh`, run by `sh`, with the program put in `bin`.
    fn install(from: &Path, bin: &Path) -> Output {
        Command::new("sh")
            .arg(root().join("tools").join("install.sh"))
            .arg("--from")
            .arg(from)
            .env("FLO2_CORE_BIN_DIR", bin)
            .output()
            .expect("sh runs the install script")
    }

    fn said(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    /// The release's name for this machine's program, as the install script names it.
    fn machine() -> &'static str {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => "linux-x86_64",
            ("linux", "aarch64") => "linux-arm64",
            ("macos", "x86_64") => "macos-x86_64",
            ("macos", "aarch64") => "macos-arm64",
            other => panic!("no release is named for {other:?}"),
        }
    }

    /// `tools/pack-release.sh`, the script the release workflow packs and sums with (`.github/workflows/release.yml`),
    /// run by `sh`.
    fn pack_release() -> Command {
        let mut command = Command::new("sh");
        command.arg(root().join("tools").join("pack-release.sh"));
        command
    }

    /// A release's files for this machine, made from the program the check built as the release workflow makes them:
    /// its archive, under the name the install script fetches, and checksums.txt, which names the archive's true
    /// sum. The program must say the version the workspace gives it, as a release's must say its tag's. The archive
    /// is packed at gzip's fastest level: the program built for the tests is over 500 MB.
    fn release(folder: &Path) {
        let packed = pack_release()
            .arg("archive")
            .arg(env!("CARGO_BIN_EXE_flo2-core"))
            .arg(folder)
            .args(["--machine", machine()])
            .args(["--version", env!("CARGO_PKG_VERSION")])
            .arg("--fast")
            .output()
            .expect("sh runs the packing script");
        assert!(packed.status.success(), "{}", said(&packed));
        assert!(
            folder.join(asset()).is_file(),
            "the archive has the name the install script fetches: {}",
            said(&packed)
        );
        let summed = pack_release()
            .arg("sums")
            .arg(folder)
            .output()
            .expect("sh runs the packing script");
        assert!(summed.status.success(), "{}", said(&summed));
        let sums = std::fs::read_to_string(folder.join("checksums.txt")).unwrap();
        let line = format!("  {}\n", asset());
        assert!(
            sums.len() == 64 + line.len()
                && sums.ends_with(&line)
                && sums[..64].bytes().all(|b| b.is_ascii_hexdigit()),
            "one line: the archive's sha256, two spaces, its name: {sums}"
        );
    }

    /// A release's files whose archive, packed as the release workflow packs it, does not have the sum
    /// checksums.txt names for it.
    fn damaged_release(folder: &Path) {
        release(folder);
        let sum = "0".repeat(64);
        std::fs::write(
            folder.join("checksums.txt"),
            format!("{sum}  {}\n", asset()),
        )
        .unwrap();
    }

    fn asset() -> String {
        format!("flo2-core-{}.tar.gz", machine())
    }

    struct Session {
        child: Child,
        input: ChildStdin,
        output: BufReader<ChildStdout>,
        next: u64,
    }

    impl Session {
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

        fn call(&mut self, tool: &str, args: Value) -> Value {
            self.ask("tools/call", json!({"name": tool, "arguments": args}))
        }

        /// Send one message and wait for nothing.
        fn send(&mut self, message: &Value) {
            writeln!(self.input, "{message}").unwrap();
            self.input.flush().unwrap();
        }

        /// The next message the program sends.
        fn next_message(&mut self) -> Value {
            let mut line = String::new();
            assert!(
                self.output.read_line(&mut line).unwrap() > 0,
                "the program ended before it said anything"
            );
            serde_json::from_str(&line).expect("one JSON message per line")
        }

        /// The session opened as a client with `capabilities` opens it.
        fn open(&mut self, capabilities: Value) -> Value {
            let opened = self.ask(
                "initialize",
                json!({
                    "protocolVersion": "2025-06-18",
                    "capabilities": capabilities,
                    "clientInfo": {"name": "the-plugin-test", "version": "1"}
                }),
            );
            self.send(
                &json!({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}}),
            );
            opened
        }

        /// The text of a reply marked as an error, or `None`.
        fn refused(reply: &Value) -> Option<String> {
            (reply["result"]["isError"] == true).then(|| {
                reply["result"]["content"][0]["text"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            })
        }

        /// The agent is shown the tools and the skills: the tool list holds the tools a design is written and read
        /// with, and `get_instructions` and `get_skill` each answer with their text (build 6 of 8, step 9).
        fn shows_the_tools_and_the_skills(&mut self) {
            let listed = self.ask("tools/list", json!({}));
            let names: Vec<&str> = listed["result"]["tools"]
                .as_array()
                .expect("the tools are listed")
                .iter()
                .map(|t| t["name"].as_str().unwrap())
                .collect();
            for tool in [
                "add_requirement",
                "get_node",
                "get_instructions",
                "get_skill",
            ] {
                assert!(names.contains(&tool), "{tool} is listed: {names:?}");
            }
            let instructions = self.call("get_instructions", json!({}));
            assert!(
                Self::refused(&instructions).is_none() && instructions.get("error").is_none(),
                "{instructions}"
            );
            assert!(
                instructions["result"]["structuredContent"]["instructions"]
                    .as_str()
                    .is_some_and(|b| !b.is_empty()),
                "the opening instructions are given: {instructions}"
            );
            for skill in ["genesis", "where-does-it-go", "build-gate"] {
                let read = self.call("get_skill", json!({"name": skill}));
                assert!(
                    Self::refused(&read).is_none() && read.get("error").is_none(),
                    "{skill}: {read}"
                );
                let reply = &read["result"]["structuredContent"];
                assert_eq!(reply["name"], skill, "{read}");
                assert!(
                    reply["body"].as_str().is_some_and(|b| !b.is_empty()),
                    "{skill}'s text is given: {read}"
                );
            }
        }

        fn stop(self) {
            let Session {
                mut child, input, ..
            } = self;
            drop(input);
            let status = child.wait().unwrap();
            assert!(status.success(), "the program ended with {status}");
        }
    }

    /// The program started as the plugin's own command line says (`mcp.json`), found on the PATH with `bin` before the
    /// rest, in `folder`, with the settings `env`.
    fn start(bin: &Path, folder: &Path, run: &Path, env: &[(&str, &Path)]) -> Session {
        let servers = read("mcp.json");
        let server = &servers["mcpServers"][SERVER];
        let command = server["command"].as_str().unwrap();
        let args: Vec<&str> = server["args"]
            .as_array()
            .map(|a| a.iter().map(|v| v.as_str().unwrap()).collect())
            .unwrap_or_default();
        assert_eq!(
            read(".claude-plugin/plugin.json")["mcpServers"][SERVER]["command"],
            command
        );
        let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .unwrap();
        let mut started = Command::new(command);
        started
            .args(&args)
            .current_dir(folder)
            .env("PATH", path)
            .env("XDG_RUNTIME_DIR", run)
            .env("FLO2_CORE_HOLDER_IDLE", "1")
            .env_remove("PLUGIN_ROOT")
            .env_remove("CLAUDE_PLUGIN_ROOT");
        for (name, value) in env {
            started.env(name, value);
        }
        let mut child = started
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the installed program is found on the PATH and starts");
        Session {
            input: child.stdin.take().unwrap(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            next: 1,
        }
    }

    #[test]
    fn an_install_gives_a_working_server_that_makes_nothing_until_the_first_write() {
        let folders = Folders::new("i");

        // From the program the check built, into an empty folder.
        let bin = folders.empty("b");
        let installed = install(Path::new(env!("CARGO_BIN_EXE_flo2-core")), &bin);
        assert!(installed.status.success(), "{}", said(&installed));
        assert!(
            said(&installed).contains("installed: "),
            "{}",
            said(&installed)
        );
        assert_eq!(entries(&bin), 1, "the one program, and nothing beside it");

        // From a release's files, as a download is installed: the sum is checked.
        let files = folders.empty("r");
        release(&files);
        let from_files = folders.empty("b2");
        let installed = install(&files, &from_files);
        assert!(installed.status.success(), "{}", said(&installed));
        assert!(
            said(&installed).contains("their sum checked"),
            "{}",
            said(&installed)
        );
        assert_eq!(
            std::fs::read(from_files.join("flo2-core")).unwrap(),
            std::fs::read(env!("CARGO_BIN_EXE_flo2-core")).unwrap(),
            "the program installed is the one the archive holds"
        );

        // A sum that differs installs nothing.
        let damaged = folders.empty("d");
        damaged_release(&damaged);
        let refused_into = folders.0.join("b3");
        let refused = install(&damaged, &refused_into);
        assert!(!refused.status.success(), "{}", said(&refused));
        assert!(
            said(&refused).contains("nothing was installed"),
            "{}",
            said(&refused)
        );
        assert!(!refused_into.exists(), "nothing was installed");

        // Started by the plugin's own command line, found on the PATH, in an empty project folder, as Claude Code
        // starts it: in the folder its session works in, with the plugin's root named in its own setting. That the
        // root is named changes nothing here: the program was not started in it (`roots.rs`).
        let project = folders.empty("p");
        let run = folders.empty("x");
        let plugin = folders.empty("pl");
        let mut session = start(&bin, &project, &run, &[("CLAUDE_PLUGIN_ROOT", &plugin)]);
        let opened = session.open(json!({}));
        assert_eq!(opened["result"]["serverInfo"]["name"], SERVER, "{opened}");
        assert_eq!(
            opened["result"]["serverInfo"]["version"],
            env!("CARGO_PKG_VERSION")
        );

        let listed = session.ask("tools/list", json!({}));
        let names: Vec<&str> = listed["result"]["tools"]
            .as_array()
            .expect("the tools are listed")
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        for tool in ["add_requirement", "get_node", "scan_nodes", "search_design"] {
            assert!(names.contains(&tool), "{tool} is listed: {names:?}");
        }

        // Reads in the empty project folder make no store, and nothing else there.
        for (tool, args) in [
            ("get_node", json!({"id": "req:read-before-any-write"})),
            ("scan_nodes", json!({})),
            ("search_design", json!({"query": "anything"})),
        ] {
            let read = session.call(tool, args);
            assert!(
                read.get("result").is_some() || read.get("error").is_some(),
                "{tool} answered: {read}"
            );
            assert_eq!(
                entries(&project),
                0,
                "{tool} made nothing in the project folder"
            );
        }

        // How to work with a design is read before there is one, or nobody could read the skill that starts it. Until
        // 2026-12-30 these were refused, as reflow2 does only where its own `reflow2_start_design` is the way out
        // (detailed design 13, choice R2). Nothing is made in the project folder.
        for (tool, args, holds) in [
            ("get_instructions", json!({}), "The one rule"),
            ("get_skill", json!({"name": "genesis"}), "name: genesis"),
            (
                "find_tools",
                json!({"query": "add a requirement"}),
                "add_requirement",
            ),
            (
                "describe_schema",
                json!({"tool": "add_requirement"}),
                "statement",
            ),
        ] {
            let read = session.call(tool, args);
            let said = read["result"]["structuredContent"].to_string();
            assert!(said.contains(holds), "{tool}: {read}");
            assert_eq!(
                entries(&project),
                0,
                "{tool} made nothing in the project folder"
            );
        }

        // A read of the design itself is refused, saying there is none yet and that the first write makes one.
        for (tool, args) in [
            ("loop_status", json!({})),
            ("search_design", json!({"query": "gate"})),
        ] {
            assert!(names.contains(&tool), "{tool} is listed: {names:?}");
            let read = session.call(tool, args);
            assert_eq!(read["result"]["isError"], true, "{tool}: {read}");
            let said = read["result"]["content"][0]["text"]
                .as_str()
                .unwrap_or_default();
            assert!(
                said.starts_with("There is no design at ")
                    && said.ends_with(
                        " yet, and the first write makes one at that place. Nothing was read."
                    ),
                "{tool}: {said}"
            );
            assert_eq!(
                entries(&project),
                0,
                "{tool} made nothing in the project folder"
            );
        }

        // The first write makes the design at ./.flo2/graph.
        let added = session.call(
            "add_requirement",
            json!({
                "id": "req:the-plugin-makes-its-design-at-the-first-write",
                "name": "The plugin makes its design at the first write",
                "statement": "A design is made in the project folder at the first write, and not before."
            }),
        );
        assert_eq!(
            added["result"]["structuredContent"]["node_id"],
            "req:the-plugin-makes-its-design-at-the-first-write",
            "{added}"
        );
        assert!(
            project.join(".flo2").join("graph").exists(),
            "the first write made ./.flo2/graph"
        );
        // Now the design is there, the agent is shown the tools and the skills.
        session.shows_the_tools_and_the_skills();

        // A second session, started the same way in the same folder while the first is open, shares the design
        // through the holder (choice R7): it reads back what the first wrote, and the first reads what it writes.
        let mut second = start(&bin, &project, &run, &[]);
        second.open(json!({}));
        // A session started where a design is: the tools and the skills, from its first call.
        second.shows_the_tools_and_the_skills();
        let read = second.call(
            "get_node",
            json!({"id": "req:the-plugin-makes-its-design-at-the-first-write"}),
        );
        assert_eq!(
            read["result"]["structuredContent"]["node"]["properties"]["statement"],
            "A design is made in the project folder at the first write, and not before.",
            "{read}"
        );
        let added = second.call(
            "add_requirement",
            json!({
                "id": "req:a-second-session-shares-the-design",
                "name": "A second session shares the design",
                "statement": "A second session in the same folder reads and writes the one design."
            }),
        );
        assert_eq!(
            added["result"]["structuredContent"]["node_id"],
            "req:a-second-session-shares-the-design",
            "{added}"
        );
        let read = session.call(
            "get_node",
            json!({"id": "req:a-second-session-shares-the-design"}),
        );
        assert_eq!(
            read["result"]["structuredContent"]["node"]["properties"]["statement"],
            "A second session in the same folder reads and writes the one design.",
            "{read}"
        );
        assert_eq!(
            entries(&plugin),
            0,
            "nothing was written in the plugin's folder"
        );
        second.stop();
        session.stop();
    }

    /// The plugin's own files, as a client that installed it holds them.
    fn plugin_folder(folder: &Path) {
        for file in ["plugin.json", "mcp.json"] {
            std::fs::copy(root().join(file), folder.join(file)).unwrap();
        }
    }

    #[test]
    fn started_in_its_plugin_folder_the_design_is_kept_in_the_clients_first_folder() {
        let folders = Folders::new("r");
        let bin = folders.empty("b");
        let installed = install(Path::new(env!("CARGO_BIN_EXE_flo2-core")), &bin);
        assert!(installed.status.success(), "{}", said(&installed));
        let plugin = folders.empty("pl");
        plugin_folder(&plugin);
        let project = folders.empty("p");
        let run = folders.empty("x");
        let address = format!(
            "file://{}",
            std::fs::canonicalize(&project).unwrap().display()
        );

        // Started in the plugin's root, as the Agent Plugins specification has a client start it, by a client that
        // offers its folders: the program asks for them once the session is open, and keeps the design in the first.
        let mut session = start(&bin, &plugin, &run, &[("PLUGIN_ROOT", &plugin)]);
        let opened = session.ask(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {"roots": {"listChanged": true}},
                "clientInfo": {"name": "the-plugin-test", "version": "1"}
            }),
        );
        assert_eq!(opened["result"]["serverInfo"]["name"], SERVER, "{opened}");
        session.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        // Asked while the ask waits: answered once the design's place is known.
        let listing = json!({"jsonrpc": "2.0", "id": 900, "method": "tools/list", "params": {}});
        session.send(&listing);
        let asked = session.next_message();
        assert_eq!(asked["method"], "roots/list", "{asked}");
        session.send(&json!({
            "jsonrpc": "2.0",
            "id": asked["id"],
            "result": {"roots": [{"uri": address, "name": "the project"}, {"uri": "file:///"}]}
        }));
        let listed = session.next_message();
        assert_eq!(listed["id"], 900, "{listed}");
        assert!(
            listed["result"]["tools"]
                .as_array()
                .is_some_and(|t| !t.is_empty()),
            "{listed}"
        );
        let added = session.call(
            "add_requirement",
            json!({
                "id": "req:the-design-is-kept-in-the-clients-folder",
                "name": "The design is kept in the client's folder",
                "statement": "Started in its plugin's folder, the design is kept in the client's first folder."
            }),
        );
        assert_eq!(
            added["result"]["structuredContent"]["node_id"],
            "req:the-design-is-kept-in-the-clients-folder",
            "{added}"
        );
        assert!(
            project.join(".flo2").join("graph").exists(),
            "the design is in the project folder"
        );
        session.shows_the_tools_and_the_skills();
        assert_eq!(
            entries(&plugin),
            2,
            "the plugin's folder holds its two files and nothing else"
        );

        // A second session started the same way shares the design through the holder of that place.
        let mut second = start(&bin, &plugin, &run, &[("PLUGIN_ROOT", &plugin)]);
        second.ask(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {"roots": {}},
                "clientInfo": {"name": "the-plugin-test", "version": "1"}
            }),
        );
        second.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        let asked = second.next_message();
        assert_eq!(asked["method"], "roots/list", "{asked}");
        second.send(
            &json!({"jsonrpc": "2.0", "id": asked["id"], "result": {"roots": [{"uri": address}]}}),
        );
        second.shows_the_tools_and_the_skills();
        let read = second.call(
            "get_node",
            json!({"id": "req:the-design-is-kept-in-the-clients-folder"}),
        );
        assert_eq!(
            read["result"]["structuredContent"]["node"]["properties"]["statement"],
            "Started in its plugin's folder, the design is kept in the client's first folder.",
            "{read}"
        );
        second.stop();
        session.stop();

        // A client that offers no folder: the session opens and lists its tools, and every call that needs a design
        // is refused, saying why; nothing is written anywhere.
        let elsewhere = folders.empty("q");
        let mut session = start(&bin, &plugin, &run, &[("PLUGIN_ROOT", &plugin)]);
        let opened = session.open(json!({}));
        assert_eq!(opened["result"]["serverInfo"]["name"], SERVER, "{opened}");
        let listed = session.ask("tools/list", json!({}));
        assert!(
            listed["result"]["tools"]
                .as_array()
                .is_some_and(|t| !t.is_empty()),
            "{listed}"
        );
        for (tool, args) in [
            (
                "get_node",
                json!({"id": "req:the-design-is-kept-in-the-clients-folder"}),
            ),
            (
                "add_requirement",
                json!({"id": "req:x", "name": "X", "statement": "Never written."}),
            ),
        ] {
            let reply = session.call(tool, args);
            let refused =
                Session::refused(&reply).unwrap_or_else(|| panic!("{tool} is refused: {reply}"));
            assert!(
                refused.starts_with("flo2-core was started in its plugin's own folder, ")
                    && refused
                        .contains("this client offers none: its `initialize` names no `roots`")
                    && refused.contains("Nothing was read and nothing was written."),
                "{tool}: {refused}"
            );
        }
        session.stop();
        assert_eq!(
            entries(&plugin),
            2,
            "nothing was written in the plugin's folder"
        );
        assert_eq!(entries(&elsewhere), 0);

        // A call from the shell there has no client to ask, and is refused.
        let path = std::env::join_paths([bin.clone()]).unwrap();
        let shell = Command::new("flo2-core")
            .args(["--call", "add_requirement", "--args"])
            .arg(r#"{"id": "req:y", "name": "Y", "statement": "Never written."}"#)
            .current_dir(&plugin)
            .env("PATH", path)
            .env("XDG_RUNTIME_DIR", &run)
            .env("PLUGIN_ROOT", &plugin)
            .output()
            .expect("the installed program starts");
        assert_eq!(shell.status.code(), Some(1), "{}", said(&shell));
        assert!(
            said(&shell)
                .contains("A call from the shell has no client to ask for the project's folder"),
            "{}",
            said(&shell)
        );
        assert_eq!(
            entries(&plugin),
            2,
            "nothing was written in the plugin's folder"
        );
    }
}
