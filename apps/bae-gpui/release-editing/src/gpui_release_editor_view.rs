//! The editor of a saved release: the shared editor over the release's session, with the
//! catalog search, the change of its cover and its documents.

use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeAlbumPick, BridgeCoverImageSource, BridgeCoverKey, BridgeError,
    BridgePressingLink, BridgeReleaseEditHead, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
    BridgeSourceAudioSummary,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, ImportAnswer, KeyedDetailQuery, PersonSources, ReleaseEditForm,
    ReleaseEditing, ReleaseFormChange,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, FailureNotice, NoticeLook, Presentations, WindowAction,
};
use bae_gpui_components::OpenWebPage;
use bae_gpui_import_confirmation::{
    CoverServices, CoverSheetParts, FindRelease, GpuiAlbumChangeCover,
};
use bae_gpui_services::{
    candidate_pane_state::FindOnlineSection, cover_gallery_state::CoverGalleryOwner,
    importer::Importer, ui_store::run_command,
};
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, EventEmitter, FocusHandle, IntoElement,
    ParentElement, Render, Styled, Window,
};

use crate::{
    drop_tracks_confirmation::drop_tracks_confirmation,
    release_editor_catalog_search::{CatalogSearchHost, ReleaseEditorCatalogSearch},
    AlbumSearchServices, AuditionActions, CatalogSearchParts, CoverWellCommands, GpuiReleaseEditor,
    ImportImageList, LinkedRecords, PeoplePickerServices, ReleaseCoverWrites, ReleaseEditServices,
    ReleaseEditorActionRow, ReleaseEditorCatalogs, ReleaseEditorCommands, ReleaseEditorContent,
    ReleaseEditorSetup, ReleaseFieldWriter, ReleaseFieldsSetup, ReleaseFormCommand,
    ReleaseMetadataCommand, ReleaseMetadataEditSession, ReleaseSave, ReleaseSaveRow,
    ReleaseSessionChange, ReleaseTrackTableActions, SheetCaptionActions, SheetLineSource,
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

/// Which pictures the editor lists under the release.
pub enum EditorPictures {
    /// The release's own, which a click opens in *Change cover*.
    Release,
    /// The pictures of the folder the release was imported from, as its scan read them; none
    /// where the folder holds no picture.
    Folder(Option<ImportImageList>),
}

/// What a saved release's editor draws with, reads and calls.
pub struct SavedReleaseEditorParts<E, I: Importer, S, H: ImageCore> {
    editing: Rc<E>,
    services: ReleaseEditServices,
    view: ViewParts<I, S, H>,
}

impl<E, I: Importer, S, H: ImageCore> Clone for SavedReleaseEditorParts<E, I, S, H> {
    fn clone(&self) -> Self {
        Self {
            editing: self.editing.clone(),
            services: self.services.clone(),
            view: self.view.clone(),
        }
    }
}

impl<I: Importer, S, H: ImageCore> Clone for ViewParts<I, S, H> {
    fn clone(&self) -> Self {
        Self {
            search: self.search.clone(),
            stack: self.stack.clone(),
            theme: self.theme.clone(),
            people: self.people.clone(),
            albums: self.albums.clone(),
            images: self.images.clone(),
            covers: self.covers.clone(),
            gallery: self.gallery.clone(),
            cover_writes: self.cover_writes.clone(),
            read_document: self.read_document.clone(),
            open_web_page: self.open_web_page.clone(),
            play_track: self.play_track.clone(),
        }
    }
}

/// What the view of an editor keeps beside its session.
struct ViewParts<I: Importer, S, H: ImageCore> {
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
    open_web_page: OpenWebPage,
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
        open_web_page: OpenWebPage,
        play_track: PlayFromTrack,
    ) -> Self {
        let view = ViewParts {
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
            open_web_page,
            play_track,
        };
        Self { editing, services, view }
    }

    /// Reads the editable form of `release`, counted among the reads that have not answered
    /// until it does. Dropping the read cancels it.
    pub(crate) fn read_form(
        &self,
        release: String,
    ) -> impl Future<Output = Result<E::Form, BridgeError>>
    where
        E: ReleaseEditing,
    {
        let mut command = self.services.unanswered().command();
        let read = self.editing.open(release);
        async move { command.run(read).await }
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

/// The one editor of a saved release.
pub struct GpuiReleaseEditorView<E: ReleaseEditing, I: Importer, S, H: ImageCore> {
    session: Entity<ReleaseMetadataEditSession<E>>,
    services: ReleaseEditServices,
    parts: ViewParts<I, S, H>,
    writer: ReleaseFieldWriter,
    pictures: EditorPictures,
    /// Whether the editor takes changes at all, which its host sets.
    enabled: bool,
    /// The editor, built once the session has its parts.
    built: Option<BuiltEditor<I, S, H>>,
    /// The *Details* button of the notice for a read that failed before the editor could show.
    details_focus: FocusHandle,
}

struct BuiltEditor<I: Importer, S, H: ImageCore> {
    editor: Entity<GpuiReleaseEditor<S, H>>,
    /// The search that takes the card's place while the person searches.
    search: Option<Entity<ReleaseEditorCatalogSearch<I, H>>>,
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
    /// The editor of `release`, whose form `editing` has opened, with `pictures` under it.
    pub fn new(
        parts: SavedReleaseEditorParts<E, I, S, H>,
        release: String,
        form: E::Form,
        pictures: EditorPictures,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let SavedReleaseEditorParts { editing, services, view } = parts;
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
                session.update(cx, |session, cx| session.change(change, cx))
            })
        };
        cx.observe(services.strings(), |view, _, cx| view.show_actions(cx)).detach();
        cx.on_release(|view, cx| view.session.update(cx, |session, _| session.close())).detach();
        Self {
            session,
            services,
            parts: view,
            writer,
            pictures,
            enabled: true,
            built: None,
            details_focus: cx.focus_handle(),
        }
    }

    /// Lists the folder's pictures as its scan reads them now, in an editor that lists a
    /// folder's.
    pub(crate) fn set_folder_pictures(
        &mut self,
        pictures: Option<ImportImageList>,
        cx: &mut Context<Self>,
    ) {
        self.pictures = EditorPictures::Folder(pictures);
        if let Some(editor) = self.built.as_ref().map(|built| built.editor.clone()) {
            let images = self.images(cx);
            editor.update(cx, |editor, cx| editor.set_images(images, cx));
        }
    }

    /// Turns the controls of the editor and of its search on or off.
    pub(crate) fn set_enabled(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        let Some(built) = &self.built else { return };
        if let Some(search) = &built.search {
            search.update(cx, |search, cx| search.set_enabled(enabled, window, cx));
        }
        let editable = self.editable(cx);
        built.editor.update(cx, |editor, cx| editor.set_editable(editable, window, cx));
    }

    /// Whether the editor takes changes now: its host has it on, and no command on the form
    /// runs.
    fn editable(&self, cx: &App) -> bool {
        self.enabled && !self.session.read(cx).is_busy()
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
            _ => match &self.built {
                Some(built) => self.show(built.editor.clone(), change, window, cx),
                None => self.build(window, cx),
            },
        }
    }

    /// Builds the editor once every part has its first value; until then the view shows why a
    /// read failed.
    fn build(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(head) = self.session.read(cx).loaded_head().cloned() else {
            cx.notify();
            return;
        };
        let fields = ReleaseFieldsSetup {
            writer: self.writer.clone(),
            commands: self.services.commit().clone(),
            stack: self.parts.stack.clone(),
            strings: self.services.strings().clone(),
            theme: self.parts.theme.clone(),
        };
        let (people, albums) = (self.parts.people.clone(), self.parts.albums.clone());
        let setup = ReleaseEditorSetup::new(fields, people, albums, self.parts.images.clone());
        let content = self.content(&head, cx);
        let commands = self.commands(cx);
        let editable = self.editable(cx);
        let editor = cx.new(|cx| {
            let mut editor = GpuiReleaseEditor::new(setup, commands, content, window, cx);
            editor.set_editable(editable, window, cx);
            editor
        });
        self.built = Some(BuiltEditor { editor, search: None });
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
                if let Some(head) = session.head() {
                    let (cover, source_audio, catalogs) = head_parts(head);
                    let open = Some(self.cover_commands(cx));
                    editor.update(cx, |editor, cx| {
                        editor.set_head(cover, open, source_audio, catalogs, cx)
                    });
                }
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
                let (row, editable) = (self.row(cx), self.editable(cx));
                editor.update(cx, |editor, cx| {
                    editor.set_actions(row, cx);
                    editor.set_editable(editable, window, cx);
                });
            }
            ReleaseSessionChange::Gone
            | ReleaseSessionChange::Saved { .. }
            | ReleaseSessionChange::TrackDataWouldBeLost => {}
        }
    }

    /// The action row again, as when the words of its notice change.
    fn show_actions(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.built.as_ref().map(|built| built.editor.clone()) {
            let row = self.row(cx);
            editor.update(cx, |editor, cx| editor.set_actions(row, cx));
        }
    }

    fn files(&self, cx: &App) -> Option<Rc<[bae_gpui_bae_kit::BridgeMappingFileRow]>> {
        self.session.read(cx).files().map(|rows| rows.as_slice().into())
    }

    fn images(&self, cx: &mut Context<Self>) -> Option<ImportImageList> {
        if let EditorPictures::Folder(pictures) = &self.pictures {
            return pictures.clone();
        }
        let view = cx.weak_entity();
        let session = self.session.read(cx);
        let images = session.images()?.as_slice().into();
        let release_id = session.release_id().to_owned();
        let open = Rc::new(move |key: BridgeCoverKey, window: &mut Window, cx: &mut App| {
            view.update_unless_released(cx, |view, cx| view.change_cover(Some(key), window, cx));
        });
        Some(ImportImageList::Release { release_id, images, open })
    }

    fn row(&self, cx: &App) -> ReleaseEditorActionRow {
        let session = self.session.read(cx);
        let strings = self.services.strings().read(cx);
        let command = if let Some(step) = session.applying_step() {
            ReleaseFormCommand::Applying(step)
        } else if session.save_waits() {
            ReleaseFormCommand::Waiting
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
        let stop = session.save_waits().then(|| {
            let session = self.session.clone();
            Rc::new(move |_: &mut Window, cx: &mut App| session.read(cx).stop_save())
                as WindowAction
        });
        let save = ReleaseSave { changed: session.form().changed(), cancel, save, stop };
        ReleaseEditorActionRow::Saving(ReleaseSaveRow {
            save,
            command,
            notice: session.notice(strings),
        })
    }

    fn content(
        &self,
        head: &BridgeReleaseEditHead,
        cx: &mut Context<Self>,
    ) -> ReleaseEditorContent {
        let (cover, source_audio, catalogs) = head_parts(head);
        let images = self.images(cx);
        let cover_commands = Some(self.cover_commands(cx));
        let session = self.session.read(cx);
        ReleaseEditorContent {
            values: session.form().edit(),
            offers: session.form().pressing_offers(),
            album_artists: session.album_artists().cloned(),
            cover,
            cover_commands,
            can_identify: true,
            source_audio,
            catalogs,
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
                view.update_unless_released(cx, |view, cx| view.identify_automatically(window, cx));
            })
        };
        let search: WindowAction = {
            let view = view.clone();
            Rc::new(move |window, cx| {
                view.update_unless_released(cx, |view, cx| {
                    view.open_search(FindOnlineSection::Search, window, cx)
                });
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
        ReleaseEditorCommands {
            identify_automatically,
            search,
            metadata,
            unlink,
            pick_album,
            open_web_page: self.parts.open_web_page.clone(),
            tracks: Rc::new(self.table_actions(cx)),
        }
    }

    /// A click on the cover opens its change, whether or not the release has one. A saved
    /// release's cover takes no drop.
    fn cover_commands(&self, cx: &mut Context<Self>) -> CoverWellCommands {
        let view = cx.weak_entity();
        CoverWellCommands {
            open: Rc::new(move |window, cx| {
                view.update_unless_released(cx, |view, cx| view.change_cover(None, window, cx));
            }),
            drop_picture: None,
        }
    }

    fn table_actions(&self, cx: &mut Context<Self>) -> ReleaseTrackTableActions {
        let view = cx.weak_entity();
        let open = Rc::new(move |name, file, window: &mut Window, cx: &mut App| {
            view.update_unless_released(cx, |view, cx| view.open_document(name, file, window, cx));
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
            let (play, session) = (self.parts.play_track.clone(), self.session.clone());
            Rc::new(move |track, cx: &mut App| {
                let release = session.read(cx).release_id().to_owned();
                play(release, track, cx)
            })
        };
        ReleaseTrackTableActions {
            sheet_caption: SheetCaptionActions {
                open,
                place,
                bind,
                choices: SheetLineSource::Listed(self.services.bugs().clone()),
            },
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
        let call = self.parts.search.identify(release);
        let window = window.window_handle().window_id();
        let services = &self.services;
        let (unanswered, ui) = (services.unanswered(), services.ui());
        run_command(unanswered, ui, services.strings(), window, call, cx, |(), _| {}).detach();
    }

    fn open_search(
        &mut self,
        section: FindOnlineSection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let built = self.built.as_mut().expect("only the built editor's controls open the search");
        // An open search moves to the section, keeping what it has read.
        if let Some(search) = &built.search {
            search.update(cx, |search, cx| search.open_section(section, cx));
            return;
        }
        let view = cx.weak_entity();
        let back: WindowAction = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update_unless_released(cx, |view, cx| view.close_search(cx)))
        };
        let pick = Rc::new(move |link: BridgePressingLink, window: &mut Window, cx: &mut App| {
            view.update_unless_released(cx, |view, cx| view.pick(link, window, cx));
        });
        let (parts, services) = (self.parts.search.clone(), self.services.clone());
        let release = self.session.read(cx).release_id().to_owned();
        let host = CatalogSearchHost { enabled: self.enabled, back, pick };
        let search = cx.new(|cx| {
            ReleaseEditorCatalogSearch::new(parts, services, release, section, host, window, cx)
        });
        let pane = AnyView::from(search.clone());
        built.editor.update(cx, |editor, cx| editor.set_search(Some(pane), cx));
        built.search = Some(search);
    }

    /// Shows the card again and ends the search.
    fn close_search(&mut self, cx: &mut Context<Self>) {
        if let Some(built) = &mut self.built {
            built.editor.update(cx, |editor, cx| editor.set_search(None, cx));
            built.search = None;
        }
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
            CoverGalleryOwner::Release { id: release.clone(), open: self.parts.gallery.clone() };
        let refresh = {
            let (search, release) = (self.parts.search.clone(), release.clone());
            Rc::new(move || search.refresh_covers(release.clone()))
        };
        let find_release = Some(self.find_release(cx));
        let save = {
            let cover_writes = self.parts.cover_writes.clone();
            Rc::new(move |selection, _: &mut Window, _: &mut App| {
                cover_writes.change_cover(release.clone(), selection)
            })
        };
        let parts = CoverSheetParts { owner, refresh, find_release, opens_on, save };
        let covers = self.parts.covers.clone();
        GpuiAlbumChangeCover::open(&self.parts.stack, covers, parts, window, cx);
    }

    /// The sheet's *Find release…*, which opens the search. A command on the form runs alone,
    /// so it is off while one runs.
    fn find_release(&self, cx: &mut Context<Self>) -> FindRelease {
        let session = &self.session;
        let held = cx.new(|cx| {
            cx.subscribe(session, |held: &mut bool, session, _: &ReleaseSessionChange, cx| {
                let busy = session.read(cx).is_busy();
                if *held != busy {
                    *held = busy;
                    cx.notify();
                }
            })
            .detach();
            session.read(cx).is_busy()
        });
        let view = cx.weak_entity();
        let find: WindowAction = Rc::new(move |window, cx| {
            view.update_unless_released(cx, |view, cx| {
                view.open_search(FindOnlineSection::Search, window, cx)
            });
        });
        FindRelease { find, held: Some(held) }
    }

    fn open_document(
        &mut self,
        name: String,
        file: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let release = self.session.read(cx).release_id().to_owned();
        let read = (self.parts.read_document)(release, file);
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
        self.parts.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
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
        let content = div().w_full();
        if let Some(built) = &self.built {
            return content.child(built.editor.clone());
        }
        let strings = self.services.strings().read(cx);
        let failure = self.session.read(cx).notice(strings);
        content.children(failure.map(|failure| {
            let theme = self.parts.theme.read(cx).theme();
            FailureNotice {
                id: "release-editor-read-failure",
                title: None,
                error: &failure,
                look: NoticeLook::Centered(Default::default()),
                retry: None,
                details_focus: self.details_focus.clone(),
            }
            .element(self.parts.stack.downgrade(), self.services.strings(), theme, cx)
        }))
    }
}

/// What the card shows of the release's head: its cover, the summary of its audio and its
/// catalogs.
fn head_parts(
    head: &BridgeReleaseEditHead,
) -> (Option<BridgeCoverImageSource>, Option<BridgeSourceAudioSummary>, ReleaseEditorCatalogs) {
    let cover = head.cover.clone().map(|image| BridgeCoverImageSource::Library { image });
    // The library files a release under a catalog's release, never an album alone.
    let records =
        head.records.clone().map(|records| LinkedRecords { records, pressing_unknown: false });
    let catalogs = ReleaseEditorCatalogs { records, discogs_page: head.discogs_page.clone() };
    (cover, head.source_audio.clone(), catalogs)
}
