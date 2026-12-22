use std::os::unix::ffi::{OsStrExt, OsStringExt};

use bae_gpui_services::{
    file_panels::{linux::local_path, FilePanelError, FilePanelMode, FileSelection},
    import_folder_entry::selected_folder,
};

#[test]
fn desktop_picker_result_cancel_and_failure() {
    assert_eq!(selected_folder(FilePanelMode::Directory.read_selection(Ok(None))), None);
    let error = FilePanelError::Portal("Connection closed".into());
    assert_eq!(
        selected_folder(FilePanelMode::Directory.read_selection(Err(error))),
        Some(Err(FilePanelError::Portal("Connection closed".into()))),
    );
}

#[test]
fn desktop_picker_result_rejects_nonlocal_and_invalid_paths() {
    for uri in
        ["file://other-host/tmp", "smb://other-host/tmp", "file:///tmp/%00", "file:///tmp/%2"]
    {
        let result = FilePanelMode::Directory.read_selection(local_path(uri).map(Some));
        assert_eq!(selected_folder(result), Some(Err(FilePanelError::InvalidSelection)));
    }
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test creates a directory outside the library store"
)]
fn desktop_picker_result_import_preserves_path_bytes() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join(std::ffi::OsString::from_vec(b"folder-\xff%20:".to_vec()));
    std::fs::create_dir(&folder).unwrap();
    let base = root.path().to_str().unwrap();
    let path = local_path(&format!("file://localhost{base}/folder-%FF%2520:")).unwrap();
    let result = FilePanelMode::Directory.read_selection(Ok(Some(path)));
    assert_eq!(selected_folder(result), Some(Ok(folder.as_os_str().as_bytes().to_vec())));
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the picker test writes its input outside the library store"
)]
fn desktop_picker_result_image_and_save() {
    let root = tempfile::tempdir().unwrap();
    let image = root.path().join("cover.png");
    let contents = b"picture bytes";
    std::fs::write(&image, contents).unwrap();
    assert_eq!(
        FilePanelMode::Image.read_selection(Ok(Some(image.clone()))),
        Ok(Some(FileSelection::Image(contents.to_vec()))),
    );
    assert_eq!(
        selected_folder(FilePanelMode::Directory.read_selection(Ok(Some(image.clone())))),
        Some(Err(FilePanelError::InvalidSelection)),
    );

    let file = root.path().join("track.flac");
    let save = || FilePanelMode::Save { suggested_name: "track.flac".into() };
    assert_eq!(save().read_selection(Ok(Some(file.clone()))), Ok(Some(FileSelection::Save(file))));
    assert_eq!(
        save().read_selection(Ok(Some(image.clone()))),
        Ok(Some(FileSelection::Save(image)))
    );
    assert_eq!(
        save().read_selection(Ok(Some(root.path().to_owned()))),
        Err(FilePanelError::InvalidSelection),
    );
}

#[gpui::test]
fn desktop_picker_result_drops_replaced_library(cx: &mut gpui::TestAppContext) {
    use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};
    use bae_gpui_services::file_panels::{FilePanel, FilePanels};
    use gpui::{Context, IntoElement, Render, Window};

    #[derive(Default)]
    struct Owner {
        panels: FilePanels,
    }

    impl Render for Owner {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div()
        }
    }

    let owner = cx.add_window(|_, _| Owner::default());
    owner
        .update(cx, |owner, window, cx| {
            let strings = Strings::new(
                LocalePreferences::default().resolve(),
                MessageBugs::new(|error| panic!("{error}")),
            );
            owner.panels.open(
                FilePanel { mode: FilePanelMode::Directory, initial_directory: None },
                &strings,
                window,
                cx,
                |_, _, _| panic!("A picker completed for a replaced library"),
            );
            assert!(owner.panels.is_open());
            owner.panels = FilePanels::default();
        })
        .unwrap();
    cx.run_until_parked();
}
