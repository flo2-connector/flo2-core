//! `flo2-core`: one design on a person's own machine, over the program's input and output, through the holder that
//! shares it with every session on the machine; one tool from the shell; or, hosted, every design in one folder over
//! HTTP (detailed design 13, file `main.rs`). Started in its own plugin's folder, it keeps the design in the client's
//! first folder instead (`roots.rs`).
//!
//! What it asks of the modules below is one trait (`below.rs`), answered here, where the program starts, with the real
//! ones (`as_it_runs.rs`); every way of running is written over the trait.

#[cfg(test)]
mod alone;
mod as_it_runs;
mod backup;
mod below;
mod command;
mod designs;
mod door;
mod export_files;
mod exports;
mod files;
mod folder;
mod holder;
mod hook;
mod local;
mod making;
mod merging;
mod probes;
mod roots;
mod session;
mod setting_up;
mod shell;
mod stopping;
mod threads;

use std::process::ExitCode;

use as_it_runs::AsItRuns;
use below::Below;
use local::Making;

fn main() -> ExitCode {
    run(&command::Command::read(), AsItRuns::new)
}

/// Run the program as `command` says, over the modules below that `below` makes once a way to run is known.
fn run<B: Below>(
    command: &command::Command,
    below: impl FnOnce() -> Result<B, String>,
) -> ExitCode {
    if let Some(why) = command.refused() {
        return failed(&why);
    }
    if command.way() == command::Way::MergeDriver {
        let below = match below() {
            Ok(below) => below,
            Err(why) => return failed(&format!("the tool list could not be made: {why}")),
        };
        let merging = merging::Merging {
            files: &command.merge_driver,
            decided: &command.decide,
        };
        return ExitCode::from(merging::run(&below, merging).code());
    }
    if matches!(command.way(), command::Way::SetUp | command::Way::Hook) {
        return match below() {
            Ok(below) => beside_an_agent(command, &below),
            Err(why) => failed(&format!("the tool list could not be made: {why}")),
        };
    }
    if command.way() == command::Way::Hosted {
        return hosted(command, below);
    }
    let (place, named) = command.place();
    // Started on the default place in its own plugin's folder, the program keeps no design there (`roots.rs`).
    let plugin_folder = if named { None } else { roots::plugin_folder() };
    if let Some(plugin) = &plugin_folder
        && (command.call.is_some() || command.import.is_some())
    {
        return failed(&roots::shell_refused(plugin));
    }
    let below = match below() {
        Ok(below) => below,
        Err(why) => return failed(&format!("the tool list could not be made: {why}")),
    };
    let making = match (command.read_only, &command.call, named) {
        (true, _, _) => Making::Never,
        (false, None, true) => Making::AtStart,
        (false, _, _) => Making::AtFirstWrite,
    };
    let design = shell::Design {
        place: &place,
        making,
        read_only: command.read_only,
    };
    if let Some(source) = &command.import {
        return ExitCode::from(shell::import(&below, design, source, command.accept_newer).code());
    }
    if let Some(tool) = &command.call {
        return ExitCode::from(shell::run(&below, design, tool, command.args.as_deref()).code());
    }
    let runtime = match threads::runtime(None) {
        Ok(runtime) => runtime,
        Err(e) => return failed(&format!("the runtime could not start: {e}")),
    };
    let ended = if command.hold {
        runtime.block_on(holder::hold(below, place))
    } else if let Some(plugin) = plugin_folder {
        runtime.block_on(roots::session(below, plugin, command.read_only))
    } else {
        runtime.block_on(local::through_the_holder(
            &place,
            command.read_only,
            making == Making::AtStart,
        ))
    };
    // The input is read on a thread of its own that a closed session leaves waiting: it is not waited for.
    ended_with(runtime, ended)
}

/// A repository set up for an agent, or what the agent is told by its hook.
fn beside_an_agent<B: Below>(command: &command::Command, below: &B) -> ExitCode {
    if let Some(hook) = &command.hook {
        let agent = setting_up::Agent::of(hook);
        let event = std::io::read_to_string(std::io::stdin()).unwrap_or_default();
        println!("{}", hook::answer(below, agent, &command.place().0, &event));
        return ExitCode::SUCCESS;
    }
    let asked = if command.take_out.is_some() {
        setting_up::Asked::TakeOut
    } else {
        setting_up::Asked::SetUp
    };
    let way = command.set_up.as_ref().or(command.take_out.as_ref());
    let agent = setting_up::Agent::of(way.map_or("", String::as_str));
    let top = std::path::Path::new(".");
    let done = match setting_up::run(below, agent, top, asked, command.preview) {
        Ok(done) => done,
        Err(why) => return failed(&why),
    };
    if command.preview {
        println!("Nothing was written. This is what would be done:");
    }
    for line in &done.lines {
        println!("  {line}");
    }
    if done.lines.is_empty() {
        println!("  nothing to do");
    }
    if done.same > 0 {
        println!("{} file(s) are as they should be.", done.same);
    }
    if !done.left.is_empty() {
        println!("Left alone, for they are somebody's:");
        for line in &done.left {
            println!("  {line}");
        }
    }
    if asked == setting_up::Asked::SetUp {
        println!("\n{}", setting_up::what_is_yours(agent));
    }
    ExitCode::SUCCESS
}

/// Hosted: the memory every store shares is set before anything can open one, then the program listens until it is
/// told to stop (`door.rs`).
fn hosted<B: Below>(
    command: &command::Command,
    below: impl FnOnce() -> Result<B, String>,
) -> ExitCode {
    let below = match below() {
        Ok(below) => below,
        Err(why) => return failed(&format!("the tool list could not be made: {why}")),
    };
    // reflow2 takes at least 8 MB, whatever is asked.
    let memory = command.store_memory.max(8).saturating_mul(1024 * 1024);
    if let Err(why) = below.set_memory_limit(memory) {
        return failed(&format!(
            "the memory every store shares could not be set: {why}"
        ));
    }
    let (Some(root), Some(http)) = (&command.registry_root, &command.http) else {
        return failed(
            "--registry-root and --http are both needed to serve the designs of a folder over HTTP",
        );
    };
    let runtime = match threads::runtime(Some(door::blocking_threads(command.calls_at_once))) {
        Ok(runtime) => runtime,
        Err(e) => return failed(&format!("the runtime could not start: {e}")),
    };
    let ended = runtime.block_on(door::serve(
        door::Hosted {
            root,
            http,
            allow_hosts: &command.http_allow_host,
            caller: session::CallerRule::hosted(command.http_trusted_gateway.as_deref()),
            max_request_bytes: command.http_max_request_bytes,
            read_only: command.read_only,
            max_open: command.registry_max_open,
            idle: command.registry_idle,
            calls_at_once: command.calls_at_once,
            call_time: command.call_time,
            replies_kept: command.replies_kept,
            grace: command.shutdown_grace,
            checkpoint_dir: command.checkpoint_dir.as_deref(),
        },
        below,
    ));
    ended_with(runtime, ended)
}

/// The program's end once its runtime has run: no thread is waited for, and since one may still be in a store, the
/// program does not return from `main` (`stopping.rs`, `end_now`).
fn ended_with(runtime: tokio::runtime::Runtime, ended: Result<(), String>) -> ! {
    runtime.shutdown_background();
    let code = match ended {
        Ok(()) => 0,
        Err(why) => {
            let _ = failed(&why);
            1
        }
    };
    stopping::end_now(code)
}

fn failed(why: &str) -> ExitCode {
    eprintln!("Error: {why}");
    ExitCode::FAILURE
}
