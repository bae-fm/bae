use super::*;

#[test]
fn an_io_error_at_a_path_names_the_path_and_keeps_its_kind() {
    let error = io_error_at(
        std::path::Path::new("/library/pointer"),
        std::io::Error::from(std::io::ErrorKind::PermissionDenied),
    );
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(error.to_string().starts_with("/library/pointer: "), "{error}");
}

#[test]
fn writing_makes_the_folder_and_an_unchanged_file_keeps_its_timestamp() {
    let folder = crate::test_files::TestFolder::new();
    let path = folder.join("out/deep/file.txt");
    write_if_changed(&path, "one").unwrap();
    assert_eq!(folder.read_text("out/deep/file.txt"), "one");
    let stamp = folder.metadata("out/deep/file.txt").modified().unwrap();

    write_if_changed(&path, "one").unwrap();
    assert_eq!(folder.metadata("out/deep/file.txt").modified().unwrap(), stamp);

    write_if_changed(&path, "two").unwrap();
    assert_eq!(folder.read_text("out/deep/file.txt"), "two");
}

#[test]
fn a_failed_write_names_the_path() {
    let folder = crate::test_files::TestFolder::new();
    folder.write("file", "x");
    let error = write_if_changed(&folder.join("file/inside"), "y").unwrap_err();
    assert!(error.to_string().contains("file"), "{error}");
}
