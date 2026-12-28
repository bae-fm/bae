//! Which kind of copy bae runs as, and what a copy that bae cannot replace
//! does about a new version.

use std::{fs, io, sync::mpsc};

use bae_gpui_work_budgets::update_failure_details;
use gpui::TestAppContext;
use semver::Version;

use super::{appimage, asking, distribution, heard, no_reports, test_key, Reports, INSTALLED};
use crate::{
    diagnostics,
    instance::Edition,
    updates::{
        app_updates::RunningCopy,
        installation::{private_dir, Installation, Location},
        LocatedCopy, ReleaseBuild, ReleaseCopy, UpdateError, UpdateSupport,
    },
};

#[gpui::test]
fn a_copy_bae_cannot_replace_opens_its_release_page_and_names_the_download(
    cx: &mut TestAppContext,
) {
    let copy = ReleaseCopy { edition: Edition::Baeium, os: "linux", cpu: "aarch64" };
    let app = asking(move |open_page| RunningCopy::release_page(copy, None, open_page), cx);
    app.request(cx);
    cx.run_until_parked();
    assert_eq!(*app.opened.borrow(), ["https://github.com/bae-fm/bae/releases?q=linux-v"]);
    assert_eq!(
        heard(&mut app.notice(cx)),
        (
            "Download the new version".to_owned(),
            Some("Choose the baeium download for Linux, arm64.".to_owned()),
        )
    );
}

#[test]
fn a_release_bae_cannot_replace_opens_the_release_page() {
    let build = ReleaseBuild { edition: Edition::Bae, version: Some("0.9"), public_key: None };
    assert!(matches!(
        detected(LocatedCopy::locate_on(Some(build), "linux", "x86_64")),
        UpdateSupport::ReleasePage { check_failure: None, .. }
    ));
    let keyed = ReleaseBuild { public_key: Some("fixture"), ..build };
    assert!(matches!(
        detected(LocatedCopy::locate_on(Some(keyed), "linux", "riscv64")),
        UpdateSupport::ReleasePage { check_failure: None, .. }
    ));
    let copy = ReleaseCopy { edition: Edition::Bae, os: "windows", cpu: "x86_64" };
    assert!(matches!(
        UpdateSupport::installed_at(copy, Ok(Location::Manual), &no_reports()),
        UpdateSupport::ReleasePage { check_failure: None, .. }
    ));
    assert!(matches!(
        detected(LocatedCopy::locate_on(None, "linux", "x86_64")),
        UpdateSupport::Off
    ));
}

/// The kind of a copy that reports no bug.
fn detected(located: LocatedCopy) -> UpdateSupport {
    UpdateSupport::detect(located, &no_reports())
}

#[test]
fn a_failed_installation_check_reports_a_bug_unless_the_update_folder_does_not_open() {
    let (sender, reported) = mpsc::channel();
    let reporter = diagnostics::Reporter::new(Some(Box::new(Reports(sender))));
    let copy = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    let unusable = UpdateError::Folder(io::ErrorKind::PermissionDenied.into());
    UpdateSupport::installed_at(copy, Err(unusable), &reporter);
    let uncreated = UpdateError::FolderCreation(io::ErrorKind::StorageFull.into());
    UpdateSupport::installed_at(copy, Err(uncreated), &reporter);
    assert_eq!(reported.try_iter().count(), 0);
    let broken = UpdateError::Configuration("The release version is missing".into());
    UpdateSupport::installed_at(copy, Err(broken), &reporter);
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Configure release updates"]);
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn an_installation_with_no_update_helper_is_reported() {
    let root = tempfile::tempdir().unwrap();
    let (exe, locator) = appimage(root.path(), distribution());
    fs::remove_file(&locator.UpdateExePath).unwrap();
    let located = Installation::from_locator(
        distribution(),
        Version::parse(INSTALLED).unwrap(),
        test_key().verifying_key(),
        &exe.canonicalize().unwrap(),
        locator,
        |_| panic!("an installation with no helper has no folder for updates"),
    );
    let (sender, reported) = mpsc::channel();
    let reporter = diagnostics::Reporter::new(Some(Box::new(Reports(sender))));
    let copy = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    UpdateSupport::installed_at(copy, located, &reporter);
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Configure release updates"]);
}

/// Check that a copy whose installation check failed with `failed` says `said` on its release
/// page notice, whose *Details* opens the causes.
fn check_release_page_notice(failed: UpdateError, said: &str, cx: &mut TestAppContext) {
    let copy = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    let UpdateSupport::ReleasePage { copy, check_failure } =
        UpdateSupport::installed_at(copy, Err(failed), &no_reports())
    else {
        panic!("a copy that fails its checks is one that bae cannot replace");
    };
    let app =
        asking(move |open_page| RunningCopy::release_page(copy, check_failure, open_page), cx);
    app.request(cx);
    cx.run_until_parked();
    let mut notice = app.notice(cx);
    let words = format!("Choose the bae download for Linux, x64.\n{said}");
    assert_eq!(heard(&mut notice).1, Some(words));
    app.press(&mut notice, "update-details", update_failure_details());
    assert!(notice.debug_bounds("update-details").is_none(), "the causes show");
}

#[gpui::test]
fn a_release_page_notice_says_why_bae_cannot_update_the_copy(cx: &mut TestAppContext) {
    let failed = UpdateError::Folder(io::ErrorKind::PermissionDenied.into());
    let said = "bae cannot use its update folder. Delete the folder .bae-updates in your home \
                folder, then open bae again.";
    check_release_page_notice(failed, said, cx);
}

#[gpui::test]
fn a_release_page_notice_says_bae_cannot_create_its_update_folder(cx: &mut TestAppContext) {
    let failed = UpdateError::FolderCreation(io::ErrorKind::StorageFull.into());
    let said = "bae cannot create its update folder. Make sure the disk has free space and you \
                can write to your home folder, then open bae again.";
    check_release_page_notice(failed, said, cx);
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn an_update_folder_that_cannot_be_made_is_told_from_one_that_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let unmade = private_dir(&root.path().join("missing").join("folder"));
    assert!(matches!(unmade, Err(UpdateError::FolderCreation(_))), "{unmade:?}");
    let file = root.path().join("file");
    fs::write(&file, "").unwrap();
    let refused = private_dir(&file);
    assert!(matches!(refused, Err(UpdateError::Folder(_))), "{refused:?}");
}

#[test]
fn each_system_release_page_has_its_own_tag() {
    let linux = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    let windows = ReleaseCopy { os: "windows", ..linux };
    assert_eq!(
        windows.release_page().as_str(),
        "https://github.com/bae-fm/bae/releases?q=windows-v"
    );
    assert_eq!(linux.release_page().as_str(), "https://github.com/bae-fm/bae/releases?q=linux-v");
}
