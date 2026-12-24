//! The editor of a saved release: the shared editor over the release's session, with the
//! catalog search, the change of its cover and its documents.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeAlbumPick, BridgeCoverImageSource, BridgeCoverKey, BridgeError, BridgePressingLink,
    BridgeReleaseGallery, BridgeReleaseGalleryRequest,
};
use bae_gpui_bae_kit_services::{
    send_command, CommandAnswer, ImageCore, ImageStore, ImportAnswer, KeyedDetailQuery,
    PersonSources, ReleaseEditForm, ReleaseEditing, ReleaseFormChange,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, FailureNotice, NoticeLook, NoticeRow, Presentations,
    WindowAction,
};
use bae_gpui_components::OpenRecord;
use bae_gpui_import_confirmation::{CoverServices, CoverSheetParts, GpuiAlbumChangeCover};
use bae_gpui_services::{
    candidate_pane_state::FindOnlineSection, cover_gallery_state::CoverGalleryOwner,
    importer::Importer, ui_store::show_error,
};
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, EventEmitter, FocusHandle, IntoElement,
    ParentElement, Render, Styled, Task, Window, WindowId,
};

use crate::{
    drop_tracks_confirmation::drop_tracks_confirmation,
    release_editor_catalog_search::{CatalogSearchHost, ReleaseEditorCatalogSearch},
    AlbumSearchServices, AuditionActions, CatalogSearchParts, CoverWellCommands, GpuiReleaseEditor,
    ImportImageList, LinkedRecords, PeoplePickerServices, ReleaseCoverWrites, ReleaseEditServices,
    ReleaseEditorActionRow, ReleaseEditorCommands, ReleaseEditorContent, ReleaseEditorSetup,
    ReleaseFieldWriter, ReleaseFieldsSetup, ReleaseFormCommand, ReleaseMetadataCommand,
    ReleaseMetadataEditSession, ReleaseSave, ReleaseSaveRow, ReleaseSessionChange,
    ReleaseTrackTableActions, SheetCaptionActions,
};

mod gpui_album_edit;

pub use gpui_album_edit::GpuiAlbumEdit;

/// Opens the live read of a release's cover gallery.
pub type ReleaseGalleryOpen = Rc<
    dyn Fn(
        BridgeReleaseGalleryRequest,
    ) -> Result<
        KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>,
        BridgeError,
    >,
>;

/// Plays a release from a track: the release, then the track.
type PlayFromTrack = Rc<dyn Fn(String, String, &mut App)>;

/// Reads a document of a release: the release, then the file.
type ReadDocument = Rc<dyn Fn(String, String) -> ImportAnswer<String>>;

/// What a saved release's editor draws with, reads and calls.
pub struct SavedReleaseEditorParts<E, I: Importer, S, H: ImageCore> {
    editing: Rc<E>,
    services: ReleaseEditServices,
    search: CatalogSearchParts<I, H>,
    /// Where the menus, the alerts and the sheets open.
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    people: PeoplePickerServices<S, H>,
    albums: AlbumSearchServices,
    images: ImageStore<H>,
    covers: CoverServices<H>,
    gallery: ReleaseGalleryOpen,
    cover_writes: ReleaseCoverWrites,
    /// Reads a document of the release: the release, then the file.
    read_document: ReadDocument,
    open_record: OpenRecord,
    play_track: PlayFromTrack,
}

impl<E, I: Importer, S, H: ImageCore> SavedReleaseEditorParts<E, I, S, H> {
    /// The menus, the alerts and the sheets open in `stack`. `gallery` reads the release's
    /// cover gallery, `read_document` one of its documents, and `play_track` plays it from a
    /// track.
    pub fn new(
        editing: Rc<E>,
        services: ReleaseEditServices,
        search: CatalogSearchParts<I, H>,
        stack: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        people: PeoplePickerServices<S, H>,
        albums: AlbumSearchServices,
        images: ImageStore<H>,
        covers: CoverServices<H>,
        gallery: ReleaseGalleryOpen,
        cover_writes: ReleaseCoverWrites,
        read_document: ReadDocument,
        open_record: OpenRecord,
        play_track: PlayFromTrack,
    ) -> Self {
        Self {
            editing,
            services,
            search,
            stack,
            theme,
            people,
            albums,
            images,
            covers,
            gallery,
            cover_writes,
            read_document,
            open_record,
            play_track,
        }
    }
}

/// What became of the release its editor shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedReleaseEditorEvent {
    /// The release is gone from the library.
    Gone,
    /// A save went through; the release is on this album.
    Saved { album_id: String },
}

/// What the view keeps of its parts after the editor is built.
struct Calls<I: Importer, H: ImageCore> {
    search: CatalogSearchParts<I, H>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    covers: CoverServices<H>,
    gallery: ReleaseGalleryOpen,
    cover_writes: ReleaseCoverWrites,
    read_document: ReadDocument,
    open_record: OpenRecord,
    play_track: PlayFromTrack,
}

/// The one editor of a saved release.
pub struct GpuiReleaseEditorView<E: ReleaseEditing, I: Importer, S, H: ImageCore> {
    session: Entity<ReleaseMetadataEditSession<E>>,
    services: ReleaseEditServices,
    calls: Calls<I, H>,
    writer: ReleaseFieldWriter,
    /// What the shared editor is built from once the session has its parts.
    unbuilt: Option<ReleaseEditorSetup<S, H>>,
    editor: Option<Entity<GpuiReleaseEditor<S, H>>>,
    search: Option<Entity<ReleaseEditorCatalogSearch<I, H>>>,
    /// Why a read failed before the editor could show.
    details_focus: FocusHandle,
}

impl<E, I, S, H> EventEmitter<SavedReleaseEditorEvent> for GpuiReleaseEditorView<E, I, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    S: PersonSources,
    H: ImageCore,
{
}

impl<E, I, S, H> GpuiReleaseEditorView<E, I, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    S: PersonSources,
    H: ImageCore,
{
    /// The editor of `release`, whose form `editing` has opened.
    pub fn new(
        parts: SavedReleaseEditorParts<E, I, S, H>,
        release: String,
        form: E::Form,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let SavedReleaseEditorParts {
            editing,
            services,
            search,
            stack,
            theme,
            people,
            albums,
            images,
            covers,
            gallery,
            cover_writes,
            read_document,
            open_record,
            play_track,
        } = parts;
        let window_id = window.window_handle().window_id();
        let session = cx.new(|cx| {
            ReleaseMetadataEditSession::new(editing, release, form, services.clone(), window_id, cx)
        });
        cx.subscribe_in(&session, window, |view, _, change, window, cx| {
            view.changed(change, window, cx)
        })
        .detach();
        let writer = {
            let session = session.clone();
            ReleaseFieldWriter::new(move |change, _, cx| {
                session.update(cx, |session, cx| session.change(change, cx));
                Task::ready(())
            })
        };
        let fields = ReleaseFieldsSetup {
            writer: writer.clone(),
            commands: services.commit().clone(),
            stack: stack.clone(),
            strings: services.strings().clone(),
            theme: theme.clone(),
        };
        let setup = ReleaseEditorSetup::new(fields, people, albums, images);
        cx.observe(services.strings(), |view, _, cx| view.show_actions(cx)).detach();
        cx.on_release(|view, cx| view.session.update(cx, |session, _| session.close())).detach();
        let calls = Calls {
            search,
            stack,
            theme,
            covers,
            gallery,
            cover_writes,
            read_document,
            open_record,
            play_track,
        };
        Self {
            session,
            services,
            calls,
            writer,
            unbuilt: Some(setup),
            editor: None,
            search: None,
            details_focus: cx.focus_handle(),
        }
    }

    fn changed(
        &mut self,
        change: &ReleaseSessionChange,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match change {
            ReleaseSessionChange::Gone => cx.emit(SavedReleaseEditorEvent::Gone),
            ReleaseSessionChange::Saved { album_id } => {
                cx.emit(SavedReleaseEditorEvent::Saved { album_id: album_id.clone() })
            }
            ReleaseSessionChange::TrackDataWouldBeLost => self.confirm_drop_tracks(window, cx),
            _ => match &self.editor {
                Some(editor) => self.show(editor.clone(), change, window, cx),
                None => self.build(window, cx),
            },
        }
    }

    /// Builds the editor once every part has its first value; until then the view shows why a
    /// read failed.
    fn build(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.session.read(cx).is_loaded() {
            cx.notify();
            return;
        }
        let Some(setup) = self.unbuilt.take() else { return };
        let content = self.content(cx);
        let commands = self.commands(cx);
        let busy = self.session.read(cx).is_busy();
        self.editor = Some(cx.new(|cx| {
            let mut editor = GpuiReleaseEditor::new(setup, commands, content, window, cx);
            editor.set_editable(!busy, window, cx);
            editor
        }));
        cx.notify();
    }

    fn show(
        &self,
        editor: Entity<GpuiReleaseEditor<S, H>>,
        change: &ReleaseSessionChange,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.session.read(cx);
        match change {
            ReleaseSessionChange::Values => {
                let (values, offers) = (session.form().edit(), session.form().pressing_offers());
                editor.update(cx, |editor, cx| editor.set_values(values, offers, window, cx));
            }
            ReleaseSessionChange::Head => {
                let (cover, source_audio, records) = self.head(cx);
                editor.update(cx, |editor, cx| editor.set_head(cover, source_audio, records, cx));
            }
            ReleaseSessionChange::AlbumArtists => {
                let artists = session.album_artists().cloned();
                editor.update(cx, |editor, cx| editor.set_album_artists(artists, window, cx));
            }
            ReleaseSessionChange::Tracks => {
                let tracks = session.tracks().cloned();
                editor.update(cx, |editor, cx| editor.set_tracks(tracks, window, cx));
            }
            ReleaseSessionChange::Files => {
                let files = self.files(cx);
                editor.update(cx, |editor, cx| editor.set_files(files, cx));
            }
            ReleaseSessionChange::Images => {
                let images = self.images(cx);
                editor.update(cx, |editor, cx| editor.set_images(images, cx));
            }
            ReleaseSessionChange::FiledAlbum => {
                let album = session.filed_album().cloned();
                editor.update(cx, |editor, cx| editor.set_album(album, cx));
            }
            ReleaseSessionChange::Command => {
                let busy = session.is_busy();
                let row = self.row(cx);
                editor.update(cx, |editor, cx| {
                    editor.set_actions(row, cx);
                    editor.set_editable(!busy, window, cx);
                });
            }
            ReleaseSessionChange::Gone
            | ReleaseSessionChange::Saved { .. }
            | ReleaseSessionChange::TrackDataWouldBeLost => {}
        }
    }

    /// The action row again, as when the words of its notice change.
    fn show_actions(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.clone() {
            let row = self.row(cx);
            editor.update(cx, |editor, cx| editor.set_actions(row, cx));
        }
    }

    fn head(
        &self,
        cx: &App,
    ) -> (
        Option<BridgeCoverImageSource>,
        Option<bae_gpui_bae_kit::BridgeSourceAudioSummary>,
        Option<LinkedRecords>,
    ) {
        let Some(head) = self.session.read(cx).head() else { return (None, None, None) };
        let cover = head.cover.clone().map(|image| BridgeCoverImageSource::Library { image });
        // The library files a release under a catalog's release, never an album alone.
        let records =
            head.records.clone().map(|records| LinkedRecords { records, pressing_unknown: false });
        (cover, head.source_audio.clone(), records)
    }

    fn files(&self, cx: &App) -> Option<Rc<[bae_gpui_bae_kit::BridgeMappingFileRow]>> {
        self.session.read(cx).files().map(|rows| rows.as_slice().into())
    }

    fn images(&self, cx: &mut Context<Self>) -> Option<ImportImageList> {
        let view = cx.weak_entity();
        let session = self.session.read(cx);
        let images = session.images()?.as_slice().into();
        let release_id = session.release_id().to_owned();
        let open = Rc::new(move |key: BridgeCoverKey, window: &mut Window, cx: &mut App| {
            drop(view.update(cx, |view, cx| view.change_cover(Some(key), window, cx)));
        });
        Some(ImportImageList::Release { release_id, images, open })
    }

    fn row(&self, cx: &App) -> ReleaseEditorActionRow {
        let session = self.session.read(cx);
        let strings = self.services.strings().read(cx);
        let command = if let Some(step) = session.applying_step() {
            ReleaseFormCommand::Applying(step)
        } else if session.is_busy() {
            let reading = session.reading_line(strings).map(Into::into);
            ReleaseFormCommand::Running { reading }
        } else {
            ReleaseFormCommand::Idle
        };
        let cancel: WindowAction = {
            let (session, writer) = (self.session.clone(), self.writer.clone());
            Rc::new(move |window, cx| {
                ReleaseMetadataEditSession::cancel_changes(&session, &writer, window, cx)
            })
        };
        let save: WindowAction = {
            let (session, writer) = (self.session.clone(), self.writer.clone());
            Rc::new(move |window, cx| {
                ReleaseMetadataEditSession::save(&session, &writer, false, window, cx)
            })
        };
        let save = ReleaseSave { changed: session.form().changed(), cancel, save };
        ReleaseEditorActionRow::Saving(ReleaseSaveRow {
            save,
            command,
            notice: session.notice(strings),
        })
    }

    fn content(&self, cx: &mut Context<Self>) -> ReleaseEditorContent {
        let (cover, source_audio, records) = self.head(cx);
        let images = self.images(cx);
        let session = self.session.read(cx);
        ReleaseEditorContent {
            values: session.form().edit(),
            offers: session.form().pressing_offers(),
            album_artists: session.album_artists().cloned(),
            cover,
            source_audio,
            records,
            album: session.filed_album().cloned(),
            images,
            tracks: session.tracks().cloned(),
            files: self.files(cx),
            actions: self.row(cx),
        }
    }

    fn commands(&self, cx: &mut Context<Self>) -> ReleaseEditorCommands {
        let view = cx.weak_entity();
        let identify_automatically: WindowAction = {
            let view = view.clone();
            Rc::new(move |window, cx| {
                drop(view.update(cx, |view, cx| view.identify_automatically(window, cx)));
            })
        };
        let search: WindowAction = {
            let view = view.clone();
            Rc::new(move |window, cx| {
                drop(view.update(cx, |view, cx| {
                    view.open_search(FindOnlineSection::Search, window, cx)
                }));
            })
        };
        let metadata = {
            let (session, writer) = (self.session.clone(), self.writer.clone());
            Rc::new(move |command, window: &mut Window, cx: &mut App| match command {
                ReleaseMetadataCommand::ResetToFileMetadata => {
                    ReleaseMetadataEditSession::reset_to_file_metadata(
                        &session, &writer, window, cx,
                    )
                }
                ReleaseMetadataCommand::ClearMetadata => {
                    ReleaseMetadataEditSession::clear_metadata(&session, &writer, window, cx)
                }
            })
        };
        let unlink: WindowAction = {
            let writer = self.writer.clone();
            Rc::new(move |window, cx| {
                drop(writer.send(|_| ReleaseFormChange::Unlinked, window, cx));
            })
        };
        let pick_album = {
            let writer = self.writer.clone();
            Rc::new(move |pick: BridgeAlbumPick, window: &mut Window, cx: &mut App| {
                drop(writer.send(move |_| ReleaseFormChange::Album(pick), window, cx));
            })
        };
        let cover = {
            let view = view.clone();
            CoverWellCommands {
                open: Rc::new(move |window, cx| {
                    drop(view.update(cx, |view, cx| view.change_cover(None, window, cx)));
                }),
                drop_picture: None,
            }
        };
        ReleaseEditorCommands {
            identify_automatically,
            search,
            metadata,
            unlink,
            pick_album,
            open_record: self.calls.open_record.clone(),
            cover: Some(cover),
            tracks: Rc::new(self.table_actions(cx)),
        }
    }

    fn table_actions(&self, cx: &mut Context<Self>) -> ReleaseTrackTableActions {
        let view = cx.weak_entity();
        let open = Rc::new(move |name, file, window: &mut Window, cx: &mut App| {
            drop(view.update(cx, |view, cx| view.open_document(name, file, window, cx)));
        });
        let place = {
            let writer = self.writer.clone();
            Rc::new(move |sheet_file_id, place, window: &mut Window, cx: &mut App| {
                let change =
                    move |_: &mut App| ReleaseFormChange::SheetPlace { sheet_file_id, place };
                drop(writer.send(change, window, cx));
            })
        };
        let bind = {
            let writer = self.writer.clone();
            Rc::new(
                move |sheet_file_id,
                      file_reference,
                      audio_file_id,
                      window: &mut Window,
                      cx: &mut App| {
                    let change = move |_: &mut App| ReleaseFormChange::SheetFile {
                        sheet_file_id,
                        file_reference,
                        audio_file_id,
                    };
                    drop(writer.send(change, window, cx));
                },
            )
        };
        let play_track = {
            let (play, session) = (self.calls.play_track.clone(), self.session.clone());
            Rc::new(move |track, cx: &mut App| {
                let release = session.read(cx).release_id().to_owned();
                play(release, track, cx)
            })
        };
        ReleaseTrackTableActions {
            sheet_caption: SheetCaptionActions { open, place, bind },
            // A library release has no folder's row to audition.
            audition: AuditionActions {
                preview: Rc::new(|_, _| {}),
                stop_preview: Rc::new(|_| {}),
            },
            play_track: Some(play_track),
        }
    }

    fn identify_automatically(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_search(FindOnlineSection::Automatic, window, cx);
        let release = self.session.read(cx).release_id().to_owned();
        let command = self.calls.search.identify(release);
        let report = self.report(window.window_handle().window_id());
        send_command(self.services.unanswered(), command, cx, move |answer, cx| match answer {
            CommandAnswer::Returned(()) => {}
            CommandAnswer::Failed(error) => report(error, cx),
        });
    }

    /// States in the window's alert why a call failed.
    fn report(&self, window: WindowId) -> impl FnOnce(BridgeError, &mut App) + 'static {
        let (ui, strings) = (self.services.ui().clone(), self.services.strings().clone());
        move |error, cx| show_error(&ui, &strings, window, &error, None, cx)
    }

    fn open_search(
        &mut self,
        section: FindOnlineSection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.editor.clone() else { return };
        let view = cx.weak_entity();
        let back: WindowAction = {
            let view = view.clone();
            Rc::new(move |_, cx| drop(view.update(cx, |view, cx| view.close_search(cx))))
        };
        let pick = Rc::new(move |link: BridgePressingLink, window: &mut Window, cx: &mut App| {
            drop(view.update(cx, |view, cx| view.pick(link, window, cx)));
        });
        let (parts, services) = (self.calls.search.clone(), self.services.clone());
        let release = self.session.read(cx).release_id().to_owned();
        let host = CatalogSearchHost { back, pick };
        let search = cx.new(|cx| {
            ReleaseEditorCatalogSearch::new(parts, services, release, section, host, window, cx)
        });
        editor.update(cx, |editor, cx| editor.set_search(Some(AnyView::from(search.clone())), cx));
        self.search = Some(search);
    }

    /// Shows the card again and ends the search.
    fn close_search(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.set_search(None, cx));
        }
        self.search = None;
    }

    fn pick(&mut self, link: BridgePressingLink, window: &mut Window, cx: &mut Context<Self>) {
        self.close_search(cx);
        ReleaseMetadataEditSession::apply_catalog(&self.session, &self.writer, link, window, cx);
    }

    /// Opens the change of the release's cover, on the picture `opens_on` names when one is
    /// given.
    fn change_cover(
        &mut self,
        opens_on: Option<BridgeCoverKey>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let release = self.session.read(cx).release_id().to_owned();
        let owner =
            CoverGalleryOwner::Release { id: release.clone(), open: self.calls.gallery.clone() };
        let refresh = {
            let (search, release) = (self.calls.search.clone(), release.clone());
            Rc::new(move || search.refresh_covers(release.clone()))
        };
        let view = cx.weak_entity();
        let find_release: WindowAction = Rc::new(move |window, cx| {
            drop(
                view.update(cx, |view, cx| view.open_search(FindOnlineSection::Search, window, cx)),
            );
        });
        let save = {
            let cover_writes = self.calls.cover_writes.clone();
            Rc::new(move |selection| cover_writes.change_cover(release.clone(), selection))
        };
        let parts =
            CoverSheetParts { owner, refresh, find_release: Some(find_release), opens_on, save };
        let covers = self.calls.covers.clone();
        GpuiAlbumChangeCover::open(&self.calls.stack, covers, parts, window, cx);
    }

    fn open_document(
        &mut self,
        name: String,
        file: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let release = self.session.read(cx).release_id().to_owned();
        let read = (self.calls.read_document)(release, file);
        let window = window.window_handle().window_id();
        let services = &self.services;
        let (unanswered, strings) = (services.unanswered().clone(), services.strings().clone());
        services
            .ui()
            .clone()
            .update(cx, |ui, cx| ui.open_document(window, name, read, &unanswered, strings, cx));
    }

    fn confirm_drop_tracks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (session, writer) = (self.session.clone(), self.writer.clone());
        let save: WindowAction = Rc::new(move |window, cx| {
            ReleaseMetadataEditSession::save(&session, &writer, true, window, cx)
        });
        let request = drop_tracks_confirmation(self.services.strings().read(cx), save);
        self.calls.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }
}

impl<E, I, S, H> Render for GpuiReleaseEditorView<E, I, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    S: PersonSources,
    H: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div().w_full().p(ThemeSpace::SECTION);
        if let Some(editor) = &self.editor {
            return content.child(editor.clone());
        }
        let strings = self.services.strings().read(cx);
        let failure = self.session.read(cx).notice(strings);
        content.children(failure.map(|failure| {
            let theme = self.calls.theme.read(cx).theme();
            FailureNotice {
                id: "release-editor-read-failure",
                title: None,
                error: &failure,
                look: NoticeLook::Filled(NoticeRow::default()),
                retry: None,
                details_focus: self.details_focus.clone(),
            }
            .element(self.calls.stack.downgrade(), self.services.strings(), theme, cx)
        }))
    }
}
