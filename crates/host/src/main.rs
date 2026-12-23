//! `flo2-core`: one design on a person's own machine, over the program's input and output, through the holder that
//! shares it with every session on the machine; one tool from the shell; or, hosted, every design in one folder over
//! HTTP (detailed design 13, file `main.rs`). Started in its own plugin's folder, it keeps the design in the client's
//! first folder instead (`roots.rs`).

mod backup;
mod command;
mod designs;
mod door;
mod export_files;
mod exports;
mod files;
mod folder;
mod holder;
mod local;
mod making;
mod probes;
mod roots;
mod session;
mod shell;
mod stopping;

use std::process::ExitCode;
use std::sync::Arc;

use local::Making;

fn main() -> ExitCode {
    let command = command::Command::read();
    if let Some(why) = command.refused() {
        return failed(&why);
    }
    if command.way() == command::Way::Hosted {
        return hosted(&command);
    }
    let (place, named) = command.place();
    // Started on the default place in its own plugin's folder, the program keeps no design there (`roots.rs`).
    let plugin_folder = if named { None } else { roots::plugin_folder() };
    if let Some(plugin) = &plugin_folder
        && (command.call.is_some() || command.import.is_some())
    {
        return failed(&roots::shell_refused(plugin));
    }
    let program = match callpath::Program::new(callpath::VERSION) {
        Ok(program) => Arc::new(program),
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
        return ExitCode::from(
            shell::import(&program, design, source, command.accept_newer).code(),
        );
    }
    if let Some(tool) = &command.call {
        return ExitCode::from(shell::run(&program, design, tool, command.args.as_deref()).code());
    }
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => return failed(&format!("the runtime could not start: {e}")),
    };
    let ended = if command.hold {
        runtime.block_on(holder::hold(program, place))
    } else if let Some(plugin) = plugin_folder {
        runtime.block_on(roots::session(program, plugin, command.read_only))
    } else {
        runtime.block_on(local::through_the_holder(
            &place,
            command.read_only,
            making == Making::AtStart,
        ))
    };
    // The input is read on a thread of its own that a closed session leaves waiting: it is not waited for.
    runtime.shutdown_background();
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => failed(&why),
    }
}

/// Hosted: the memory every store shares is set before anything can open one, then the program listens until it is
/// told to stop (`door.rs`).
fn hosted(command: &command::Command) -> ExitCode {
    // reflow2 takes at least 8 MB, whatever is asked.
    let memory = command.store_memory.max(8).saturating_mul(1024 * 1024);
    if let Err(why) = store::set_memory_limit(memory) {
        return failed(&format!(
            "the memory every store shares could not be set: {why}"
        ));
    }
    let (Some(root), Some(http)) = (&command.registry_root, &command.http) else {
        return failed(
            "--registry-root and --http are both needed to serve the designs of a folder over HTTP",
        );
    };
    let program = match callpath::Program::new(callpath::VERSION) {
        Ok(program) => Arc::new(program),
        Err(why) => return failed(&format!("the tool list could not be made: {why}")),
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .max_blocking_threads(door::blocking_threads(command.calls_at_once))
        .build()
    {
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
        program,
    ));
    runtime.shutdown_background();
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => failed(&why),
    }
}

fn failed(why: &str) -> ExitCode {
    eprintln!("Error: {why}");
    ExitCode::FAILURE
}
