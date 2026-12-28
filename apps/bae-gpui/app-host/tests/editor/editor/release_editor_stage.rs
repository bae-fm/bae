//! The whole release editor over a saved release's fake form.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeTrackTableSide, RecordingBugReporter};
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures};
use bae_gpui_release_editing::{
    AuditionActions, GpuiReleaseEditor, ReleaseEditorActionRow, ReleaseEditorCatalogs,
    ReleaseEditorCommands, ReleaseEditorContent, ReleaseEditorSetup, ReleaseFieldsSetup,
    ReleaseFormCommand, ReleaseSave, ReleaseSaveRow, ReleaseTrackTableActions, SheetCaptionActions,
    SheetLineSource,
};
use gpui::{Context, Window};

use super::host::{opening, EditorHost, PartSetup};
use crate::component_window::ComponentWindow;
pub(super) use bae_gpui_app_host::editor_fixtures::album_services;

pub(super) type Editor = GpuiReleaseEditor<FakePeople, FakeImages>;
pub(super) type EditorWindow = ComponentWindow<EditorHost<Editor>>;

fn commands() -> ReleaseEditorCommands {
    ReleaseEditorCommands {
        identify_automatically: Rc::new(|_, _| {}),
        search: Rc::new(|_, _| {}),
        metadata: Rc::new(|_, _, _| {}),
        unlink: Rc::new(|_, _| {}),
        pick_album: Rc::new(|_, _, _| {}),
        open_web_page: Rc::new(|_, _, _| {}),
        tracks: Rc::new(ReleaseTrackTableActions {
            sheet_caption: SheetCaptionActions {
                open: Rc::new(|_, _, _, _| {}),
                place: Rc::new(|_, _, _, _| {}),
                bind: Rc::new(|_, _, _, _, _| {}),
                choices: SheetLineSource::Listed(BugReports::new(Arc::new(
                    RecordingBugReporter::default(),
                ))),
            },
            audition: AuditionActions {
                preview: Rc::new(|_, _| {}),
                stop_preview: Rc::new(|_| {}),
            },
            play_track: None,
        }),
    }
}

/// The saved release's editor over `sides`, with nothing changed.
pub(super) async fn open(sides: Vec<BridgeTrackTableSide>) -> EditorWindow {
    let mut form = opening();
    form.tracks = Some(sides.clone());
    let build = move |setup: PartSetup, window: &mut Window, cx: &mut Context<Editor>| {
        let people = setup.people_services(FakePeopleFixtures::default(), cx);
        let PartSetup { values, offers, writer, commands: fields, theme, stack, strings, .. } =
            setup;
        let albums = album_services(
            setup.line.clone(),
            theme.clone(),
            strings.clone(),
            setup.unanswered.clone(),
        );
        let fields = ReleaseFieldsSetup { writer, commands: fields, stack, strings, theme };
        let editor = ReleaseEditorSetup::new(fields, people, albums, setup.images.clone());
        let content = ReleaseEditorContent {
            values,
            offers,
            album_artists: None,
            cover: None,
            cover_commands: None,
            can_identify: true,
            source_audio: None,
            catalogs: ReleaseEditorCatalogs { records: None, discogs_page: None },
            album: None,
            images: None,
            tracks: Some(sides),
            files: None,
            actions: ReleaseEditorActionRow::Saving(ReleaseSaveRow {
                save: ReleaseSave {
                    changed: false,
                    cancel: Rc::new(|_, _| {}),
                    save: Rc::new(|_, _| {}),
                    stop: None,
                },
                command: ReleaseFormCommand::Idle,
                notice: None,
            }),
        };
        GpuiReleaseEditor::new(editor, commands(), content, window, cx)
    };
    EditorHost::open(form, |_, _| {}, build, |_, _, _, _| {}).await
}
