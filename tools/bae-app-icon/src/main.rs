//! `app-icon-gen <sheep.svg> <small-sheep.svg> <out-dir> <size>...` writes the app's icon at each
//! size as `<out-dir>/<size>.png`.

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
    let [sheep, small_sheep, out_dir, sizes @ ..] = arguments else {
        return Err("expected <sheep.svg> <small-sheep.svg> <out-dir> <size>...".to_owned());
    };
    let read =
        |path: &str| fs::read_to_string(path).map_err(|error| format!("reading {path}: {error}"));
    let icon = AppIcon::new(&read(sheep)?, &read(small_sheep)?)?;
    for size in sizes {
        let pixels = size.parse().map_err(|error| format!("reading the size {size:?}: {error}"))?;
        let out = Path::new(out_dir).join(format!("{size}.png"));
        fs::write(&out, icon.png(pixels)?)
            .map_err(|error| format!("writing {}: {error}", out.display()))?;
    }
    Ok(())
}
