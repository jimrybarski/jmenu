//! Command-line entry point: reads the window description, runs the GUI, and
//! prints the result.
//!
//! Exit codes: 0 submitted, 1 cancelled (nothing on stdout), 2 invalid input
//! or unreadable input source, 3 GUI failure.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Arg, Command, value_parser};
use jmenu::schema::Spec;

/// Where the window description comes from.
#[derive(Debug)]
enum InputSource {
    /// A literal JSON string given on the command line.
    Literal(String),
    /// A file containing the JSON.
    File(PathBuf),
    /// Standard input, the default so scripts can pipe JSON in.
    Stdin,
}

/// Parses the command line (exiting with usage help on error). Uses clap's
/// builder API because the derive API needs a crate feature we don't enable.
fn parse_args() -> InputSource {
    let matches = Command::new("jmenu")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Show a form described by JSON; print the user's selections as JSON.")
        .arg(
            Arg::new("input")
                .long("input")
                .value_name("FILE")
                .value_parser(value_parser!(PathBuf))
                .conflicts_with("json")
                .help("Read the window description from this file instead of stdin"),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .value_name("JSON")
                .help("Take the window description from this string instead of stdin"),
        )
        .get_matches();

    if let Some(json) = matches.get_one::<String>("json") {
        InputSource::Literal(json.clone())
    } else if let Some(path) = matches.get_one::<PathBuf>("input") {
        InputSource::File(path.clone())
    } else {
        InputSource::Stdin
    }
}

/// Fetches the raw input text from the source the user selected.
fn read_input(source: &InputSource) -> std::io::Result<String> {
    match source {
        InputSource::Literal(json) => Ok(json.clone()),
        InputSource::File(path) => std::fs::read_to_string(path),
        InputSource::Stdin => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text)?;
            Ok(text)
        }
    }
}

fn main() -> ExitCode {
    let source = parse_args();

    let text = match read_input(&source) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("jmenu: cannot read input: {error}");
            return ExitCode::from(2);
        }
    };
    let spec = match Spec::from_json(&text) {
        Ok(spec) => spec,
        Err(error) => {
            eprintln!("jmenu: {error}");
            return ExitCode::from(2);
        }
    };

    match jmenu::app::run(spec) {
        Ok(Some(output)) => {
            println!("{}", serde_json::Value::Object(output));
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::from(1),
        Err(error) => {
            eprintln!("jmenu: {error}");
            ExitCode::from(3)
        }
    }
}
