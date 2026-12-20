//! `flo2-core`: one design on a person's own machine, over the program's input and output, through the holder that
//! shares it with every session on the machine; or one tool from the shell (detailed design 13, file `main.rs`).
//! Started in its own plugin's folder, it keeps the design in the client's first folder instead (`roots.rs`).

mod command;
mod holder;
mod local;
mod making;
mod roots;
mod session;
mod shell;
mod stopping;

use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser as _;
use local::Making;

fn main() -> ExitCode {
    let command = command::Command::parse();
    if let Some(why) = command.refused() {
        return failed(&why);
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

fn failed(why: &str) -> ExitCode {
    eprintln!("Error: {why}");
    ExitCode::FAILURE
}
