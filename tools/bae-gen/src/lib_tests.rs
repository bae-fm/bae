use super::*;

#[expect(
    clippy::disallowed_methods,
    reason = "file system: this test checks a dev tool's write of files in a temporary folder, never a library's; bae-gen sits above bae-util, so it cannot use TestFolder"
)]
#[test]
fn writing_makes_the_folder_and_an_unchanged_file_keeps_its_timestamp() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("out/deep/file.txt");
    write_if_changed(&path, "one").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "one");
    let stamp = std::fs::metadata(&path).unwrap().modified().unwrap();

    write_if_changed(&path, "one").unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), stamp);

    write_if_changed(&path, "two").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "two");
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: this test checks a dev tool's write of files in a temporary folder, never a library's; bae-gen sits above bae-util, so it cannot use TestFolder"
)]
#[test]
fn a_failed_write_names_the_path() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("file");
    std::fs::write(&file, "x").unwrap();
    let error = write_if_changed(&file.join("inside"), "y").unwrap_err();
    assert!(error.to_string().contains("file"), "{error}");
}
