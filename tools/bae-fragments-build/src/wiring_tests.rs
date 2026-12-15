//! Each crate that holds a fragment or a read runs the build step, with the
//! `links` key that hands its fragments on, and no other crate runs it.

use super::{read_file, read_optional_file};
use std::path::{Path, PathBuf};

/// Every crate bae-app-base's `schema.toml` lists, with its folder.
fn schema_crates(root: &Path) -> Vec<(String, PathBuf)> {
    let members = bae_schema_manifest::members(&|path| read_file(&root.join(path))).unwrap();
    members
        .crates
        .iter()
        .map(|name| (name.clone(), root.join(members.folders.of(name).unwrap())))
        .collect()
}

/// The workspace's folder, above the folder of the crate that cargo and Bazel
/// name in CARGO_MANIFEST_DIR when they run the test, Bazel relative to the
/// test's runfiles, where the test starts.
fn workspace_root() -> PathBuf {
    let crate_folder = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("cargo and Bazel set CARGO_MANIFEST_DIR for the tests they run");
    let crate_folder = std::env::current_dir().unwrap().join(crate_folder);
    bae_schema_manifest::workspace_root(&crate_folder, &read_optional_file).unwrap()
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: a test lists the folders of a crate's sources"
)]
fn rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// Whether the crate in `folder` writes a `fragment!` or `read!` call.
fn holds_a_call(folder: &Path) -> bool {
    let mut files = Vec::new();
    rust_files(&folder.join("src"), &mut files);
    files.iter().any(|file| {
        let text = read_file(file).unwrap();
        text.contains("coven::fragment!(") || text.contains("coven::read!(")
    })
}

#[test]
fn each_crate_that_holds_a_call_runs_the_step_and_no_other_crate_does() {
    let root = workspace_root();
    let mut stepped = 0;
    for (name, folder) in schema_crates(&root) {
        let build = read_file(&folder.join("build.rs")).unwrap();
        let manifest = read_file(&folder.join("Cargo.toml")).unwrap();
        let links = format!("links = \"{}_sql\"", name.replace('-', "_"));
        let wiring = [
            build.contains("bae_fragments_build::emit();"),
            manifest.contains(&links),
            manifest.contains("bae-fragments-build = { workspace = true }"),
        ];
        let holds = holds_a_call(&folder);
        stepped += usize::from(holds);
        assert_eq!(
            wiring, [holds; 3],
            "{name}: its build script, `links` key and build dependency go with a call"
        );
    }
    assert!(stepped > 0, "no crate holds a fragment or a read");
}
