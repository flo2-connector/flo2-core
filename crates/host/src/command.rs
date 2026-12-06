//! The command line (detailed design 13, choice R8).
//!
//! Flags keep reflow2 0.105.0's names. Each build adds the flags its way of running reads, and no
//! flag is accepted before the way that reads it exists: build 1 serves one design on a person's own
//! machine, and runs one tool from the shell; build 2 imports a design from the shell.

use std::path::PathBuf;

use clap::Parser;

/// The default place of a design on a person's own machine (choice R9).
pub const DEFAULT_GRAPH_PATH: &str = "./.flo2/graph";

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
}

impl Command {
    /// reflow2's refusal of flags that ask one run for two things, or for opposite things; `None` when the
    /// command line asks for one.
    pub fn refused(&self) -> Option<String> {
        self.import.as_ref()?;
        if self.call.is_some() {
            return Some(
                "--call and --import are each a mode of their own, and one run does one thing: pass one of \
                 them. Nothing was opened and nothing was written."
                    .to_string(),
            );
        }
        self.read_only.then(|| {
            "--import does not read --read-only, so this command was REFUSED rather than run with it \
             silently ignored. Nothing was opened and nothing was written.\n  --read-only is not honoured by \
             --import: --import writes the design, and --read-only refuses every write; the two ask for \
             opposite things."
                .to_string()
        })
    }

    /// The design's place, and whether the command line named it.
    pub fn place(&self) -> (PathBuf, bool) {
        match &self.graph_path {
            Some(path) => (path.clone(), true),
            None => (PathBuf::from(DEFAULT_GRAPH_PATH), false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let both = Command::parse_from(["flo2-core", "--import", "a.json", "--call", "get_node"]);
        assert_eq!(
            both.refused().unwrap(),
            "--call and --import are each a mode of their own, and one run does one thing: pass one of them. \
             Nothing was opened and nothing was written."
        );
        let read_only = Command::parse_from(["flo2-core", "--import", "-", "--read-only"]);
        assert!(
            read_only
                .refused()
                .unwrap()
                .starts_with("--import does not read --read-only")
        );
        assert!(
            Command::parse_from(["flo2-core", "--import", "a.json", "--accept-newer"])
                .refused()
                .is_none()
        );
        assert!(Command::try_parse_from(["flo2-core", "--accept-newer"]).is_err());
    }

    #[test]
    fn a_flag_no_way_of_running_reads_yet_is_refused() {
        assert!(Command::try_parse_from(["flo2-core", "--http", "127.0.0.1:1"]).is_err());
    }
}
