//! Fails on each column that a fragment declares for SQL alone and no
//! statement of any crate names, naming the fragment's call. Its arguments are
//! the output folders of the build step of every crate that runs it. `--help`
//! says so and runs nothing.

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: sql-only-columns [--help] <build step output folder>...";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.iter().any(|argument| argument == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if arguments.is_empty() || arguments.iter().any(|argument| argument.starts_with('-')) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let folders: Vec<PathBuf> = arguments.into_iter().map(PathBuf::from).collect();
    match bae_fragments_build::unnamed_sql_columns(&folders) {
        Ok(unnamed) if unnamed.is_empty() => ExitCode::SUCCESS,
        Ok(unnamed) => {
            for line in unnamed {
                eprintln!("{line}");
            }
            ExitCode::FAILURE
        }
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}
