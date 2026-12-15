//! Command line: argument parsing and one file per command.

mod args;
mod check;
mod design;
mod export;
mod interface;
mod llms;
mod measure;
mod preset;
mod serve;

use anyhow::Result;
use args::{Cli, Command};
use clap::Parser;

/// Parses the process arguments, runs the command and returns the process exit code.
pub fn run() -> Result<i32> {
    match Cli::parse().command {
        Command::Measure {
            config,
            scip,
            workspace,
        } => measure::run(config, scip, workspace),
        Command::Check(args) => Ok(check::run(args)),
        Command::Design(args) => Ok(design::run(*args)),
        Command::Interface {
            brick,
            config,
            json,
            from,
        } => interface::run(&config, &brick, from.as_deref(), json),
        Command::Serve { config, port, bind } => serve::run(config, bind, port),
        Command::Export(args) => export::run(args),
        Command::LlmsTxt => llms::run(),
        Command::Preset { id } => match id {
            None => preset::list(),
            Some(id) => preset::show(&id),
        },
    }
}
