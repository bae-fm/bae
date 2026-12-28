//! The build step of a crate that writes coven's statements: it runs
//! sqlive-compose's compiler, which checks the crate's `fragment!`, `read!` and
//! `write!` calls against the library's schema, writes the Rust they include,
//! hands the crate's fragments to the crates that spread them, and refuses a
//! call that reads a table of a domain whose homes don't hold the call's file.
//!
//! The schema is every crate's SQL in migration order, on top of coven's
//! readable objects, as a library's migration makes it. A desktop build
//! checks a crate against the desktop's schema, and against the phone's too
//! when a phone's library holds the crate, but for a call that only a desktop
//! build compiles, such as one under `#[cfg(desktop)]`. A phone build checks
//! against the phone's schema alone. The crate ships the compiled reads of the
//! schema of the device its build targets: the phone's for iOS and Android,
//! the desktop's for every other target.

mod domains;
mod fingerprints;
mod workspace_check;

pub use workspace_check::unnamed_sql_columns;

use bae_schema_manifest::{members, migration, workspace_root, ManifestError, Members, Migration};
use fingerprints::Compiled;
use sqlive_compose::compiler::{
    compile_crate, CallKind, CompiledCall, Function, Input, Setup, Views,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The build script of a crate that writes fragments, or only reads them
/// composed from other crates'. It needs `links` in the crate's manifest, so
/// that the crates which depend on it receive its fragments.
pub fn emit() {
    if let Err(message) = run() {
        panic!("{message}");
    }
}

/// The names of the environment variables through which Cargo gives a build
/// script the fragments of the crates it depends on.
fn fragment_manifest_variables() -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(name, _)| name.starts_with("DEP_") && name.ends_with("_SQLIVE_FRAGMENTS"))
        .collect()
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: a build script reads the workspace's schema files and the crate's sources, and writes what the crate includes"
)]
fn read_text(path: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

fn read_file(path: &Path) -> Result<String, ManifestError> {
    read_text(path).map_err(|error| ManifestError::unreadable(path, &error))
}

/// The text of a file, none when it does not exist.
fn read_optional_file(path: &Path) -> Result<Option<String>, ManifestError> {
    ManifestError::optional_text(path, read_text(path))
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: a build script writes what the crate includes"
)]
fn write_file(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("write {}: {error}", path.display()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: a build script makes the folder it writes the generated Rust in"
)]
fn make_folder(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| format!("make {}: {error}", path.display()))
}

/// The file in a build step's output folder that holds the crate's fragments,
/// which the crates that spread them read.
const FRAGMENTS_MANIFEST: &str = "fragments.json";

/// The file in a build step's output folder that lists the crate's reads, which
/// the test of what each read costs runs.
const READS_LIST: &str = "reads.json";

/// The file in a build step's output folder that lists the crate's writes, each
/// of which the test of what a write costs has a save run.
const WRITES_LIST: &str = "writes.json";

fn environment(name: &str) -> Result<PathBuf, String> {
    std::env::var_os(name).map(PathBuf::from).ok_or_else(|| format!("cargo sets {name}"))
}

/// What a crate's build step compiled.
struct Checked {
    output: sqlive_compose::compiler::Output,
    /// The fingerprint pieces to write, by file name.
    fingerprints: Vec<(String, String)>,
    /// The schema files the compile read, relative to the workspace.
    schema_files: Vec<PathBuf>,
}

/// Compile the crate `crate_name` against the library's schema for each kind of
/// device that this build checks, and refuse a call that reads another domain's
/// table. A desktop build checks both kinds that the crate is built for, and a
/// phone build the phone's.
/// The output is that of the device the build targets: a desktop's when
/// `desktop_build`, else a phone's.
/// `crate_folder` is the crate's folder from the workspace's root.
/// `manifests` are the fragments of the crates it depends on. `workspace`
/// reads a file by its path in the workspace, and `source_reader` one of the
/// crate's by its path in the crate's folder.
fn check_crate(
    crate_name: &str,
    crate_folder: &Path,
    desktop_build: bool,
    workspace: &dyn Fn(&Path) -> Result<String, ManifestError>,
    source_reader: &dyn Fn(&str) -> std::io::Result<String>,
    manifests: &[String],
) -> Result<Checked, String> {
    let policy_text =
        workspace(Path::new("owner-construction-check.toml")).map_err(|error| error.to_string())?;
    let domains = domains::Domains::from_policy(&policy_text)?;
    let members = members(workspace).map_err(|error| error.to_string())?;

    let mut desktop_output = None;
    let mut phone_output = None;
    let mut schema_files: Vec<PathBuf> = Vec::new();
    let mut failures = Vec::new();
    for desktop in [true, false] {
        // A phone build doesn't depend on the desktop-only crates, so it has
        // none of the fragments that desktop builds' calls spread.
        let checked = if desktop { desktop_build } else { members.on_phone(crate_name) };
        if !checked {
            continue;
        }
        let migration = migration(workspace, desktop).map_err(|error| error.to_string())?;
        schema_files.extend(migration.files.iter().cloned());
        let setup = setup_of(&migration);
        let kept = setup.clone();
        let compiled = compile_crate(Input {
            crate_name: crate_name.to_owned(),
            macros_crate: "coven".to_owned(),
            source_reader,
            manifests: manifests.to_vec(),
            setup,
            views: views_of(&members, crate_name),
            // The desktop schema checks the calls that desktop builds
            // compile, and the phone schema those that phone builds do.
            cfgs: BTreeMap::from([("desktop".to_owned(), desktop)]),
            // A read of a crate's fixtures is no read of the app.
            test_features: vec!["test-utils".to_owned()],
        });
        let label = if desktop { "desktop" } else { "phone" };
        match compiled {
            Ok(output) => {
                let compiled = Compiled { output, migration, setup: kept };
                if desktop {
                    desktop_output = Some(compiled);
                } else {
                    phone_output = Some(compiled);
                }
            }
            Err(errors) => {
                failures.extend(errors.iter().map(|error| format!("{label} schema: {error}")));
            }
        }
    }
    if !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    let device = shipped(crate_name, desktop_build, desktop_output, phone_output)?;
    let fingerprints = fingerprints::files(crate_name, &device)?;
    let output = device.output;
    let foreign = foreign_reads(crate_folder, &domains, &output.calls);
    if !foreign.is_empty() {
        return Err(foreign.join("\n"));
    }
    Ok(Checked { output, fingerprints, schema_files })
}

/// Whether a library's schema holds the views of `crate_name`'s fragments
/// that read no value from outside (spec/bae.md, Appendix A): only when
/// bae-app-base's `schema.toml` lists a part of the crate, as for a domain's
/// crate. The fragments of a crate it lists no part of, as an interface's,
/// are WITH entries of the statements that spread them.
fn views_of(members: &Members, crate_name: &str) -> Views {
    if members.lists(crate_name) {
        Views::InSchema
    } else {
        Views::Absent
    }
}

/// The output of the device a build targets: the phone's compile for a phone
/// target, the desktop's for every other. A crate that no phone holds has no
/// phone compile, so a build of it for a phone target fails.
fn shipped<T>(
    crate_name: &str,
    desktop_target: bool,
    desktop: Option<T>,
    phone: Option<T>,
) -> Result<T, String> {
    if desktop_target {
        desktop.ok_or_else(|| format!("{crate_name} compiled for no desktop schema"))
    } else {
        phone.ok_or_else(|| {
            format!("{crate_name} is built for a phone target, but no phone's library holds it")
        })
    }
}

fn run() -> Result<(), String> {
    println!("cargo::rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo::rerun-if-env-changed=CARGO_CFG_BAE_PHONE");
    let crate_name = std::env::var("CARGO_PKG_NAME").map_err(|error| error.to_string())?;
    let crate_dir = environment("CARGO_MANIFEST_DIR")?;
    let out_dir = environment("OUT_DIR")?;
    let root =
        workspace_root(&crate_dir, &read_optional_file).map_err(|error| error.to_string())?;
    let crate_folder =
        crate_dir.strip_prefix(&root).map_err(|error| format!("the crate's folder: {error}"))?;

    let mut manifests = Vec::new();
    for (_, path) in fragment_manifest_variables() {
        println!("cargo::rerun-if-changed={path}");
        manifests.push(read_file(Path::new(&path)).map_err(|error| error.to_string())?);
    }
    let Checked { output, fingerprints, schema_files } = check_crate(
        &crate_name,
        crate_folder,
        bae_desktop_cfg::is_desktop_build(),
        &|path| read_file(&root.join(path)),
        // The compiler tells a missing file from another failure by the error's kind.
        &|path| read_text(&crate_dir.join(path)),
        &manifests,
    )?;

    let generated = out_dir.join("sqlive_compose");
    make_folder(&generated)?;
    for (name, text) in &output.files {
        write_file(&generated.join(name), text)?;
    }
    write_file(&out_dir.join(bae_schema_manifest::VIEW_PART_SQL_FILE), &output.view_part.sql)?;
    let pieces = out_dir.join("fingerprints");
    make_folder(&pieces)?;
    for (name, text) in &fingerprints {
        write_file(&pieces.join(name), text)?;
    }
    let manifest = out_dir.join(FRAGMENTS_MANIFEST);
    write_file(&manifest, &output.manifest)?;
    let reads = serde_json::to_string(&output.reads)
        .map_err(|error| format!("write the crate's reads as JSON: {error}"))?;
    write_file(&out_dir.join(READS_LIST), &reads)?;
    let writes = serde_json::to_string(&output.writes)
        .map_err(|error| format!("write the crate's writes as JSON: {error}"))?;
    write_file(&out_dir.join(WRITES_LIST), &writes)?;
    for path in &output.read {
        println!("cargo::rerun-if-changed={}", crate_dir.join(path).display());
    }
    for path in schema_files.iter().collect::<std::collections::BTreeSet<_>>() {
        println!("cargo::rerun-if-changed={}", root.join(path).display());
    }
    println!("cargo::rerun-if-changed={}", root.join("owner-construction-check.toml").display());
    for warning in &output.warnings {
        println!("cargo::warning={warning}");
    }
    println!("cargo::metadata=sqlive_fragments={}", manifest.display());
    Ok(())
}

/// The setup the compiler runs: coven's with the migration's host tables,
/// then the migration's SQL with the functions and collations it names.
fn setup_of(migration: &Migration) -> Setup {
    let mut setup = coven_setup(migration);
    setup.sql.extend(migration.sql.iter().cloned());
    setup.functions.extend(migration.functions.iter().map(|function| Function {
        name: function.name.clone(),
        arguments: i32::from(function.arguments),
        deterministic: true,
    }));
    setup.collations.extend(migration.collations.iter().cloned());
    setup
}

/// coven's share of the setup the compiler runs: coven's objects and the
/// migration's host tables, which every store makes beside them.
pub(crate) fn coven_setup(migration: &Migration) -> Setup {
    let host_tables: Vec<&str> = migration.host_tables.iter().map(String::as_str).collect();
    coven_schema::compiler_setup(&host_tables)
}

/// The path of `file`, a file of the crate whose folder is `crate_folder`, from
/// the workspace's root, as the policy writes it: with `/` between its parts.
fn in_workspace(crate_folder: &Path, file: &str) -> String {
    let mut parts: Vec<_> =
        crate_folder.components().map(|part| part.as_os_str().to_string_lossy()).collect();
    parts.push(file.into());
    parts.join("/")
}

/// Each call of the crate that reads a table of a domain whose homes don't hold
/// the call's file, as a line of text.
fn foreign_reads(
    crate_folder: &Path,
    domains: &domains::Domains,
    calls: &[CompiledCall],
) -> Vec<String> {
    let mut lines = Vec::new();
    for call in calls {
        let macro_name = match call.kind {
            CallKind::Fragment => "fragment",
            CallKind::Read => "read",
            CallKind::Write => "write",
        };
        let file = in_workspace(crate_folder, &call.location.file);
        for read in domains.foreign_reads(&file, call.reads.iter().cloned()) {
            lines.push(format!(
                "{file}:{}: {macro_name}! {} reads {}, a table of the domain {:?}, whose homes \
                 don't hold this file; read it through a fragment of that domain",
                call.location.line, call.name, read.table, read.domain
            ));
        }
    }
    lines
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "wiring_tests.rs"]
mod wiring_tests;
