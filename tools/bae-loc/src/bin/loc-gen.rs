//! `loc-gen` — validate the master catalog, emit native resource files, and
//! print the shipping locale set.
//!
//!   loc-gen check   [--catalog &lt;path&gt;]
//!   loc-gen emit    --target {apple|android|rust} --out-dir &lt;dir&gt; [--catalog &lt;path&gt;]
//!                   [--xcstrings &lt;path&gt; ...] (Rust target)
//!   loc-gen locales
//!
//! `locales` writes `bae_loc::TARGET_LOCALES`, one per line, so the Python
//! catalog gates (`scripts/check_localizable_strings.py`,
//! `scripts/loc-english-skeleton.py`) read the set from the crate that declares
//! it instead of keeping a copy.
//!
//! `--catalog` defaults to `bae-bridge/loc/catalog.toml` (relative to the
//! working directory, i.e. the repo root the build scripts run from).

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use bae_loc::{check, emit, rust_catalog, Catalog, TARGET_LOCALES};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("loc-gen: {e}");
            ExitCode::FAILURE
        }
    }
}

struct Args {
    subcommand: String,
    catalog: PathBuf,
    target: Option<String>,
    out_dir: Option<PathBuf>,
    xcstrings: Vec<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut subcommand = None;
    let mut catalog = PathBuf::from("bae-bridge/loc/catalog.toml");
    let mut target = None;
    let mut out_dir = None;
    let mut xcstrings = Vec::new();

    let mut i = 0;
    while i < raw.len() {
        match raw[i].as_str() {
            "check" | "emit" | "locales" => subcommand = Some(raw[i].clone()),
            "--catalog" => catalog = PathBuf::from(value(&raw, &mut i)?),
            "--target" => target = Some(value(&raw, &mut i)?.to_string()),
            "--xcstrings" => xcstrings.push(PathBuf::from(value(&raw, &mut i)?)),
            "--out-dir" => out_dir = Some(PathBuf::from(value(&raw, &mut i)?)),
            other => return Err(format!("unexpected argument `{other}`")),
        }
        i += 1;
    }
    let subcommand = subcommand.ok_or("expected a subcommand: `check`, `emit` or `locales`")?;
    if !xcstrings.is_empty() && (subcommand != "emit" || target.as_deref() != Some("rust")) {
        return Err("--xcstrings requires emit --target rust".to_string());
    }
    Ok(Args { subcommand, catalog, target, out_dir, xcstrings })
}

fn value<'a>(raw: &'a [String], i: &mut usize) -> Result<&'a str, String> {
    *i += 1;
    raw.get(*i).map(String::as_str).ok_or_else(|| format!("`{}` needs a value", raw[*i - 1]))
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: a dev tool that reads and writes the repo's files, never a library's"
)]
fn run() -> Result<(), String> {
    let args = parse_args()?;

    // The locale set is a compile-time constant; printing it must not depend on
    // a catalog that parses, or the gates that read it can't run on a catalog
    // they exist to diagnose.
    if args.subcommand == "locales" {
        for locale in TARGET_LOCALES {
            println!("{locale}");
        }
        return Ok(());
    }

    let src = fs::read_to_string(&args.catalog)
        .map_err(|e| format!("reading {}: {e}", args.catalog.display()))?;
    let catalog =
        Catalog::from_toml(&src).map_err(|e| format!("parsing {}: {e}", args.catalog.display()))?;
    if args.subcommand == "emit" && args.target.as_deref() == Some("rust") {
        return emit_target(&args, &catalog);
    }

    // Check and the native emitters share the catalog validation. The Rust
    // compiler validates its inputs before writing its output.
    if let Err(errs) = check::validate(&catalog) {
        return Err(format!("{} catalog problem(s):\n  - {}", errs.len(), errs.join("\n  - ")));
    }

    match args.subcommand.as_str() {
        "check" => {
            // The Apple and Android emitters fill gaps with English so
            // translators can work through a new locale catalog by catalog.
            // Check requires the finished translations.
            if let Err(errs) = check::locale_coverage(&catalog) {
                return Err(format!(
                    "{} locale coverage problem(s):\n  - {}",
                    errs.len(),
                    errs.join("\n  - ")
                ));
            }
            println!(
                "loc-gen: {} messages, {} locales, catalog ok",
                catalog.messages.len(),
                TARGET_LOCALES.len()
            );
            Ok(())
        }
        "emit" => emit_target(&args, &catalog),
        other => Err(format!("unknown subcommand `{other}`")),
    }
}

/// Wrap a multi-locale file in the file list that emit_target writes.
fn single_file(path: impl Into<PathBuf>, contents: String) -> Vec<(PathBuf, String)> {
    vec![(path.into(), contents)]
}

fn emit_target(args: &Args, catalog: &Catalog) -> Result<(), String> {
    let target = args.target.as_deref().ok_or("emit needs --target")?;
    let out_dir = args.out_dir.as_ref().ok_or("emit needs --out-dir")?;

    // Android emits a directory per shipping locale.
    let files: Vec<(PathBuf, String)> = match target {
        "apple" => single_file("Core.xcstrings", emit::apple_xcstrings(catalog)?),
        "android" => emit::android_resource_files(catalog)
            .into_iter()
            .map(|(rel, contents)| (PathBuf::from(rel), contents))
            .collect(),
        "rust" => single_file("strings.rs", emit_rust(args, catalog)?),
        other => return Err(format!("unknown --target `{other}` (apple|android|rust)")),
    };

    for (relative, contents) in &files {
        let path = out_dir.join(relative);
        bae_gen::write_if_changed(&path, contents).map_err(|error| error.to_string())?;
        println!("loc-gen: wrote {}", path.display());
    }
    Ok(())
}

#[expect(
    clippy::disallowed_methods,
    reason = "the localization tool reads the String Catalog inputs to the build"
)]
fn emit_rust(args: &Args, catalog: &Catalog) -> Result<String, String> {
    let sources = args
        .xcstrings
        .iter()
        .map(|path| {
            fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let tables = args
        .xcstrings
        .iter()
        .map(PathBuf::as_path)
        .zip(sources.iter().map(String::as_str))
        .collect::<Vec<_>>();
    rust_catalog::rust_module(&args.catalog, catalog, &tables)
}
