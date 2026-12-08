//! Fails on each column that a fragment of the bae workspace in the working
//! folder declares for SQL alone and no statement of any crate names, naming
//! the fragment's call. `--help` says so and runs nothing.

use std::process::ExitCode;

const USAGE: &str = "usage: sql-only-columns [--help], in the workspace's top folder";

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        None => {}
        Some("--help") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some(_) => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("sql-only-columns: the working folder: {error}");
            return ExitCode::FAILURE;
        }
    };
    match bae_fragments_build::unnamed_sql_columns(&root) {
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
