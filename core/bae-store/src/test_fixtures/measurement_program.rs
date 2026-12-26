//! What a crate's measurement program does with its argument. Such a program is
//! the crate's `measure` target (`bazel/rust_test.bzl`), which
//! `scripts/perf.sh run` starts once for each measurement, so that what a
//! measurement reads of its process is its own.

/// Run the measurement of `measurements` that the program's one argument names,
/// or, with `--list`, print their names, one a line.
pub fn run(measurements: &[(&str, fn())]) {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [argument] = &arguments[..] else {
        panic!("give the name of one measurement, or --list: {arguments:?}");
    };
    if argument == "--list" {
        for (name, _) in measurements {
            println!("{name}");
        }
        return;
    }
    let (_, measure) = measurements
        .iter()
        .find(|(name, _)| name == argument)
        .unwrap_or_else(|| panic!("no measurement is named {argument}; --list names them"));
    measure();
}
