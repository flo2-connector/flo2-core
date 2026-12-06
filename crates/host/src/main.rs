//! `flo2-core`: one design on a person's own machine, over the program's input and output, or one tool from the
//! shell (detailed design 13, file `main.rs`). Build 2 of 8.

mod command;
mod local;
mod making;
mod session;
mod shell;
mod stopping;

use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser as _;
use local::{Making, OwnDesign};

fn main() -> ExitCode {
    let command = command::Command::parse();
    if let Some(why) = command.refused() {
        return failed(&why);
    }
    let (place, named) = command.place();
    let program = match callpath::Program::new(callpath::VERSION) {
        Ok(program) => Arc::new(program),
        Err(why) => return failed(&format!("the tool list could not be made: {why}")),
    };
    let making = match (command.read_only, &command.call, named) {
        (true, _, _) => Making::Never,
        (false, None, true) => Making::AtStart,
        (false, _, _) => Making::AtFirstWrite,
    };
    let own = match OwnDesign::at_start(place.clone(), making, command.read_only) {
        Ok(own) => Arc::new(own),
        Err(why) => return failed(&why),
    };
    if let Some(source) = &command.import {
        return ExitCode::from(
            shell::import(&program, &own, &place, source, command.accept_newer).code(),
        );
    }
    if let Some(tool) = &command.call {
        return ExitCode::from(
            shell::run(
                &program,
                &own,
                tool,
                command.args.as_deref(),
                command.read_only,
            )
            .code(),
        );
    }
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => return failed(&format!("the runtime could not start: {e}")),
    };
    match runtime.block_on(local::serve(program, own, command.read_only)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => failed(&why),
    }
}

fn failed(why: &str) -> ExitCode {
    eprintln!("Error: {why}");
    ExitCode::FAILURE
}
