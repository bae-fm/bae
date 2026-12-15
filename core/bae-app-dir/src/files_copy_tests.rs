use super::*;
use bae_util::test_files::TestFolder;

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "file system: the test writes and reads bae's own files under a test folder"
)]
fn bae_s_own_files_copy_into_another_app_directory_and_coven_s_stores_stay() {
    let (source, copy) = (TestFolder::new(), TestFolder::new());
    let source_dir = AppDir::at(source.path()).unwrap();
    std::fs::create_dir_all(source.path().join("libraries/one")).unwrap();
    std::fs::write(source.path().join("libraries/one/settings"), b"settings").unwrap();
    std::fs::write(source.path().join("active-library"), b"one").unwrap();
    std::fs::create_dir_all(source.path().join("stores/one")).unwrap();
    std::fs::write(source.path().join("stores/one/settings"), b"coven's").unwrap();
    let copy_dir = AppDir::at(copy.path()).unwrap();

    copy_dir.add_files(&source_dir.files().unwrap()).unwrap();

    assert_eq!(std::fs::read(copy.path().join("libraries/one/settings")).unwrap(), b"settings");
    assert_eq!(std::fs::read(copy.path().join("active-library")).unwrap(), b"one");
    assert!(!copy.path().join("stores").exists());
    let refused = copy_dir.add_files(&source_dir.files().unwrap()).unwrap_err();
    assert!(
        matches!(refused, AppDirError::Io(error) if error.kind() == std::io::ErrorKind::AlreadyExists)
    );
}
