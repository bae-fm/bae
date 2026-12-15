//! Moving an output folder into place over an earlier one, and deleting the
//! earlier one's backup.

use super::*;

#[test]
fn replace_output_dir_restores_prior_export_when_staging_rename_fails() {
    let temp = bae_util::test_files::TestFolder::new();
    let final_dir = temp.path().join("album");
    temp.create_folder(&final_dir);
    temp.write(final_dir.join(OUTPUT_MARKER_FILE), b"release-1");
    temp.write(final_dir.join("prior.txt"), b"prior");

    let missing_staging = temp.path().join("missing-staging");
    replace_output_dir(&missing_staging, &final_dir, "album", "release-1")
        .expect_err("missing staging fails");

    assert_eq!(temp.read(final_dir.join("prior.txt")), b"prior");
    assert!(!temp.exists(".album.replace-release-1"));
}

#[test]
fn replace_output_dir_refuses_to_replace_unmarked_directory() {
    let temp = bae_util::test_files::TestFolder::new();
    let final_dir = temp.path().join("album");
    temp.create_folder(&final_dir);
    temp.write(final_dir.join("user-file.txt"), b"user data");

    let staging_dir = temp.path().join("staging");
    temp.create_folder(&staging_dir);
    temp.write(staging_dir.join(OUTPUT_MARKER_FILE), b"release-1");
    temp.write(staging_dir.join("export.txt"), b"export");

    let error = replace_output_dir(&staging_dir, &final_dir, "album", "release-1")
        .expect_err("unmarked existing target must be refused");

    assert!(error.to_string().contains("is not a prior bae output"), "unexpected error: {error}",);
    assert_eq!(temp.read(final_dir.join("user-file.txt")), b"user data",);
    assert!(temp.exists(&staging_dir));
    assert!(!temp.exists(".album.replace-release-1"));
}

#[test]
fn replace_output_dir_replaces_marked_directory() {
    let temp = bae_util::test_files::TestFolder::new();
    let final_dir = temp.path().join("album");
    temp.create_folder(&final_dir);
    temp.write(final_dir.join(OUTPUT_MARKER_FILE), b"release-1");
    temp.write(final_dir.join("prior.txt"), b"prior");

    let staging_dir = temp.path().join("staging");
    temp.create_folder(&staging_dir);
    temp.write(staging_dir.join(OUTPUT_MARKER_FILE), b"release-1");
    temp.write(staging_dir.join("export.txt"), b"export");

    let backup = replace_output_dir(&staging_dir, &final_dir, "album", "release-1")
        .expect("marked prior export can be replaced")
        .expect("the earlier export is set aside as a backup");
    remove_prior_export_backup(&backup).expect("the backup is deleted");

    assert_eq!(temp.read(final_dir.join("export.txt")), b"export",);
    assert!(!temp.exists(final_dir.join("prior.txt")));
    assert!(!temp.exists(".album.replace-release-1"));
}

/// A backup that cannot be fully deleted is reported with its path, and the
/// new export stays in place: nothing is moved back.
#[cfg(unix)]
#[test]
fn an_undeletable_prior_backup_is_reported_and_the_new_export_stays() {
    use std::os::unix::fs::PermissionsExt;

    let temp = bae_util::test_files::TestFolder::new();
    let final_dir = temp.path().join("album");
    let locked = final_dir.join("locked");
    temp.create_folder(&locked);
    temp.write(final_dir.join(OUTPUT_MARKER_FILE), b"release-1");
    temp.write(final_dir.join("a.txt"), b"prior");
    temp.write(locked.join("b.txt"), b"prior");
    temp.set_permissions(&locked, std::fs::Permissions::from_mode(0o500));

    let staging_dir = temp.path().join("staging");
    temp.create_folder(&staging_dir);
    temp.write(staging_dir.join(OUTPUT_MARKER_FILE), b"release-1");
    temp.write(staging_dir.join("export.txt"), b"export");

    let backup = replace_output_dir(&staging_dir, &final_dir, "album", "release-1")
        .expect("the new export is put in place")
        .expect("the earlier export is set aside");
    let error = remove_prior_export_backup(&backup).expect_err("the backup cannot be deleted");

    let backup_locked = backup.join("locked");
    temp.set_permissions(&backup_locked, std::fs::Permissions::from_mode(0o700));
    assert!(error.to_string().contains(&backup.display().to_string()), "{error}");
    assert_eq!(temp.read(final_dir.join("export.txt")), b"export");
    assert!(!temp.exists(final_dir.join("a.txt")), "the earlier export is not moved back");
    assert!(temp.exists(&backup));
}
