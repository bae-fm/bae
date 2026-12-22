use std::os::unix::ffi::{OsStrExt, OsStringExt};

use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};
use bae_gpui_services::{
    file_panels::{linux::local_path, FilePanel, FilePanelError, FilePanelSession, FilePanels},
    import_folder_entry::{choose, selected_folder},
};
use gpui::{Context, IntoElement, Render, Window};

#[expect(clippy::disallowed_methods, reason = "the picker reads paths outside the library store")]
fn picker_folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn desktop_picker_result_cancel() {
    assert_eq!(selected_folder(FilePanel::directory(None).read_selection(Ok(None))), None);
}

#[test]
fn desktop_picker_result_portal_failure() {
    let error = FilePanelError::Portal("Connection closed".into());
    assert_eq!(
        selected_folder(FilePanel::directory(None).read_selection(Err(error))),
        Some(Err(FilePanelError::Portal("Connection closed".into()))),
    );
}

fn import_uri(uri: &str) -> Option<Result<Vec<u8>, FilePanelError>> {
    selected_folder(FilePanel::directory(None).read_selection(local_path(uri).map(Some)))
}

#[test]
fn desktop_picker_result_rejects_remote_file_host() {
    assert_eq!(import_uri("file://other-host/tmp"), Some(Err(FilePanelError::InvalidSelection)));
}

#[test]
fn desktop_picker_result_rejects_nonfile_scheme() {
    assert_eq!(import_uri("smb://other-host/tmp"), Some(Err(FilePanelError::InvalidSelection)));
}

#[test]
fn desktop_picker_result_rejects_nul_escape() {
    assert_eq!(import_uri("file:///tmp/%00"), Some(Err(FilePanelError::InvalidSelection)));
}

#[test]
fn desktop_picker_result_rejects_truncated_escape() {
    assert_eq!(import_uri("file:///tmp/%2"), Some(Err(FilePanelError::InvalidSelection)));
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test creates a directory outside the library store"
)]
fn desktop_picker_result_import_preserves_path_bytes() {
    let root = picker_folder();
    let folder = root.path().join(std::ffi::OsString::from_vec(b"folder-\xff%20:".to_vec()));
    std::fs::create_dir(&folder).unwrap();
    let base = root.path().to_str().unwrap();
    assert_eq!(
        import_uri(&format!("file://localhost{base}/folder-%FF%2520:")),
        Some(Ok(folder.as_os_str().as_bytes().to_vec())),
    );
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test writes its input outside the library store"
)]
fn desktop_picker_result_reads_picture_bytes() {
    let root = picker_folder();
    let image = root.path().join("cover.png");
    let contents = b"picture bytes";
    std::fs::write(&image, contents).unwrap();
    assert_eq!(FilePanel::image(None).read_selection(Ok(Some(image))), Ok(Some(contents.to_vec())));
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test writes its input outside the library store"
)]
fn desktop_picker_result_folder_refuses_file() {
    let root = picker_folder();
    let file = root.path().join("file");
    std::fs::write(&file, b"").unwrap();
    assert_eq!(
        selected_folder(FilePanel::directory(None).read_selection(Ok(Some(file)))),
        Some(Err(FilePanelError::InvalidSelection)),
    );
}

#[test]
fn desktop_picker_result_save_accepts_new_file() {
    let root = picker_folder();
    let file = root.path().join("track.flac");
    assert_eq!(
        FilePanel::save(None, "track.flac".into()).read_selection(Ok(Some(file.clone()))),
        Ok(Some(file)),
    );
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test writes its input outside the library store"
)]
fn desktop_picker_result_save_accepts_existing_file() {
    let root = picker_folder();
    let file = root.path().join("track.flac");
    std::fs::write(&file, b"").unwrap();
    assert_eq!(
        FilePanel::save(None, "track.flac".into()).read_selection(Ok(Some(file.clone()))),
        Ok(Some(file)),
    );
}

#[test]
fn desktop_picker_result_save_refuses_directory() {
    let root = picker_folder();
    assert_eq!(
        FilePanel::save(None, "track.flac".into()).read_selection(Ok(Some(root.path().to_owned()))),
        Err(FilePanelError::InvalidSelection),
    );
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test creates a symlink outside the library store"
)]
fn desktop_picker_result_save_preserves_metadata_error() {
    let root = picker_folder();
    let file = root.path().join("track.flac");
    std::os::unix::fs::symlink("track.flac", &file).unwrap();
    assert!(matches!(
        FilePanel::save(None, "track.flac".into()).read_selection(Ok(Some(file))),
        Err(FilePanelError::ReadPath(_)),
    ));
}

#[test]
fn desktop_picker_result_folder_preserves_metadata_error() {
    let root = picker_folder();
    let folder = root.path().join("missing");
    assert!(matches!(
        selected_folder(FilePanel::directory(None).read_selection(Ok(Some(folder)))),
        Some(Err(FilePanelError::ReadPath(_))),
    ));
}

struct Owner {
    panels: FilePanels,
    session: FilePanelSession,
}

impl Render for Owner {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
    }
}

#[gpui::test]
fn desktop_picker_result_drops_replaced_library(cx: &mut gpui::TestAppContext) {
    let owner = cx.add_window(|window, cx| Owner {
        panels: FilePanels::new(window, cx),
        session: FilePanelSession::default(),
    });
    owner
        .update(cx, |owner, _, _| {
            let strings = Strings::new(
                LocalePreferences::default().resolve(),
                MessageBugs::new(|error| panic!("{error}")),
            );
            choose(&mut owner.panels, &owner.session, None, &strings, |_, _, _| {
                panic!("A picker completed for a replaced library");
            })
            .unwrap();
            owner.session = FilePanelSession::default();
            assert!(!owner.panels.can_close());
            assert_eq!(
                choose(&mut owner.panels, &owner.session, None, &strings, |_, _, _| {
                    panic!("A second picker opened on the same window");
                }),
                Err(FilePanelError::AlreadyOpen),
            );
        })
        .unwrap();
    cx.run_until_parked();
    owner.update(cx, |owner, _, _| assert!(owner.panels.can_close())).unwrap();
}
