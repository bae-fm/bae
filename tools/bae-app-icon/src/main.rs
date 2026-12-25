//! Writes the app's icon from the design system's drawings of the sheep:
//!
//! - `app-icon-gen png <sheep.svg> <sheep-32.svg> <sheep-16.svg> <out-dir> <size>...` writes it at
//!   each size as `<out-dir>/<size>.png`.
//! - `app-icon-gen ico <sheep.svg> <sheep-32.svg> <sheep-16.svg> <out.ico> <size>...` writes one
//!   Windows `.ico` file with each size.

use std::{fs, path::Path, process::ExitCode};

use bae_app_icon::AppIcon;

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("app-icon-gen: {error}");
            ExitCode::FAILURE
        }
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: a build tool that reads and writes the build's files, never a library's"
)]
fn run(arguments: &[String]) -> Result<(), String> {
    let [form, sheep, small_sheep, smallest_sheep, out, sizes @ ..] = arguments else {
        return Err(
            "expected png|ico <sheep.svg> <sheep-32.svg> <sheep-16.svg> <out> <size>...".to_owned()
        );
    };
    let read =
        |path: &str| fs::read_to_string(path).map_err(|error| format!("reading {path}: {error}"));
    let icon = AppIcon::new(&read(sheep)?, &read(small_sheep)?, &read(smallest_sheep)?)?;
    let sizes = sizes
        .iter()
        .map(|size| size.parse().map_err(|error| format!("reading the size {size:?}: {error}")))
        .collect::<Result<Vec<u32>, _>>()?;
    let write = |path: &Path, bytes: Vec<u8>| {
        fs::write(path, bytes).map_err(|error| format!("writing {}: {error}", path.display()))
    };
    match form.as_str() {
        "png" => {
            for size in sizes {
                write(&Path::new(out).join(format!("{size}.png")), icon.png(size)?)?;
            }
            Ok(())
        }
        "ico" => write(Path::new(out), icon.ico(&sizes)?),
        _ => Err(format!("{form:?} is neither png nor ico")),
    }
}
