use super::*;
use std::collections::BTreeMap;

fn reader(files: &[(&str, &str)]) -> impl Fn(&Path) -> Result<Option<String>, ManifestError> {
    let files: BTreeMap<PathBuf, String> =
        files.iter().map(|(path, text)| (PathBuf::from(path), (*text).to_owned())).collect();
    move |path| Ok(files.get(path).cloned())
}

#[test]
fn a_crate_in_a_nested_folder_finds_the_root_above_the_folders_between() {
    let read = reader(&[
        ("Cargo.toml", "[workspace]\nmembers = []\n"),
        ("core/bae-a/Cargo.toml", "[package]\nname = \"bae-a\"\n"),
    ]);
    let root = workspace_root(Path::new("/repo/core/bae-a"), &|path| {
        path.strip_prefix("/repo").map_or(Ok(None), &read)
    });
    assert_eq!(root.unwrap(), Path::new("/repo"));
}

#[test]
fn a_manifest_without_a_workspace_table_is_not_the_root() {
    let read = reader(&[
        ("Cargo.toml", "[workspace.dependencies]\nserde = \"1\"\n"),
        ("core/Cargo.toml", "[package]\nname = \"not-the-root\"\n"),
    ]);
    let root = workspace_root(Path::new("core/bae-a"), &read);
    assert_eq!(root.unwrap(), Path::new(""));
}

#[test]
fn a_relative_crate_folder_in_the_root_finds_the_empty_path() {
    let read = reader(&[("Cargo.toml", "[workspace]\n")]);
    assert_eq!(workspace_root(Path::new("bae-a"), &read).unwrap(), Path::new(""));
}

#[test]
fn no_root_above_the_crate_is_refused_by_the_folder() {
    let read = reader(&[]);
    let error = workspace_root(Path::new("core/bae-a"), &read).unwrap_err().to_string();
    assert!(error.contains("core/bae-a"), "{error}");
}

#[test]
fn a_manifest_that_cannot_be_read_is_an_error_not_a_missing_file() {
    let read = |_: &Path| Err(ManifestError("permission denied".to_owned()));
    let error = workspace_root(Path::new("core/bae-a"), &read).unwrap_err().to_string();
    assert!(error.contains("permission denied"), "{error}");
}

#[test]
fn a_path_dependency_gives_its_crates_folder_and_a_version_dependency_gives_none() {
    let folders = CrateFolders::from_root_manifest(
        "[workspace.dependencies]\nserde = \"1\"\nbae-a = { path = \"core/bae-a\" }\n\
         coven = { git = \"https://example.com/coven\" }\n",
    )
    .unwrap();
    assert_eq!(folders.of("bae-a").unwrap(), Path::new("core/bae-a"));
    assert!(folders.of("serde").is_err());
    assert!(folders.of("coven").is_err());
}
