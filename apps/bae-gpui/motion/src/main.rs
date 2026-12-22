#[cfg(feature = "recorder")]
mod recorder;

#[cfg(feature = "recorder")]
fn main() -> std::process::ExitCode {
    recorder::main()
}

#[cfg(not(feature = "recorder"))]
fn main() -> std::process::ExitCode {
    use std::io::Write;

    if writeln!(std::io::stderr().lock(), "Run the recorder with --config=gpui_motion").is_err() {
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::from(2)
}
