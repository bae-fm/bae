//! The pane of a found folder: the folder's line, what an import says before it runs, and the
//! release editor over the candidate's draft, or Find online in the editor's place while the
//! person searches.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, theme::GpuiWindowTheme,
    BridgeCandidateDraftSummary, BridgeCandidatePanePlacement, BridgeCandidateStage,
    BridgeCoverSelection, BridgeDraftAlbum, BridgeImportCandidateHead, BridgeImportDestination,
    BridgeMappingFileRow, BridgeReleaseLink,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, ImageCore, ImageStore, ImportPictureReads, PersonSources, PreviewAudio,
    ReleaseFormChange,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, PopUpChoose, Presentations, WindowAction,
};
use bae_gpui_components::{EditingCommitCommands, OpenWebPage};
use bae_gpui_import_confirmation::{
    CoverServices, CoverSheetParts, FindRelease, GpuiAlbumChangeCover, ImportBannersFocus,
    ImportConfirmationBanners, ViewInLibrary,
};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    cover_gallery_state::CoverGalleryOwner,
    desktop_subscriptions::Candidate,
    importer::{Importer, ImporterWrites},
};
use gpui::{
    AnyElement, App, AppContext, Context, Empty, Entity, IntoElement, Render, Subscription, Task,
    Window,
};

use crate::{
    import_folder_pane::{candidate_line, folder_pane, FolderKeyAction, ImportFolderPlaces},
    sheet_line_read::SheetLineRead,
    AlbumSearchServices, CoverWellCommands, DropPicture, FindOnlineBrowserParts, GpuiReleaseEditor,
    ImportCommitControls, ImportDestinationChoice, ImportImageList, ImportMappingActions,
    ImportMappingFlow, ImportMappingServices, ImportOnlineMetadataBrowser, LinkedRecords,
    PeoplePickerServices, PictureOrigin, ReleaseEditorActionRow, ReleaseEditorCatalogs,
    ReleaseEditorCommands, ReleaseEditorContent, ReleaseEditorSetup, ReleaseFieldWriter,
    ReleaseFieldsSetup, ReleaseMetadataCommand, ReleaseTrackTableActions,
};

/// What the pane asks of its window.
#[derive(Clone)]
pub struct ImportFolderHost {
    pub places: ImportFolderPlaces,
    pub view_in_library: ViewInLibrary,
    pub open_web_page: OpenWebPage,
    /// Stores where imports go.
    pub select_destination: PopUpChoose<BridgeImportDestination>,
    /// Starts the import of the candidate with this key, once its focused field is stored.
    pub import: FolderKeyAction,
}

/// What the pane is built from.
pub struct ImportFolderParts<I: Importer, P: PreviewAudio, S, H: ImageCore> {
    host: ImportFolderHost,
    /// What the editor's parts do to the candidate, and the reads of the selected one.
    mapping: Rc<ImportMappingServices<I, P>>,
    /// The writes of each folder's draft and cover, which the import list shares.
    writes: ImporterWrites,
    /// What Find online draws with and calls.
    browser: FindOnlineBrowserParts<I, H>,
    /// Stores the field with the focus, which the mapping's and the browser's commits ask.
    editing: EditingCommitCommands,
    people: PeoplePickerServices<S, H>,
    albums: AlbumSearchServices,
    images: ImageStore<H>,
    /// What the Change cover sheet draws with, and the reads of its pictures.
    covers: CoverServices<H>,
    pictures: Rc<dyn ImportPictureReads>,
    config: ConfigStore,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<I: Importer, P: PreviewAudio, S, H: ImageCore> ImportFolderParts<I, P, S, H> {
    pub fn new(
        host: ImportFolderHost,
        mapping: Rc<ImportMappingServices<I, P>>,
        writes: ImporterWrites,
        browser: FindOnlineBrowserParts<I, H>,
        editing: EditingCommitCommands,
        people: PeoplePickerServices<S, H>,
        albums: AlbumSearchServices,
        images: ImageStore<H>,
        covers: CoverServices<H>,
        pictures: Rc<dyn ImportPictureReads>,
        config: ConfigStore,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self {
            host,
            mapping,
            writes,
            browser,
            editing,
            people,
            albums,
            images,
            covers,
            pictures,
            config,
            stack,
            strings,
            theme,
        }
    }
}

/// The candidate the pane shows.
struct Shown<I: Importer, S, H: ImageCore> {
    reads: Candidate,
    state: Entity<CandidatePaneState>,
    actions: Actions,
    /// None until the candidate has a draft.
    editor: Option<Entity<GpuiReleaseEditor<S, H>>>,
    /// Find online, while the candidate's pane stands on it.
    browser: Option<Entity<ImportOnlineMetadataBrowser<I, H>>>,
    /// The import that waits for the focused field's write. Dropping it imports nothing.
    import: Option<Task<()>>,
    /// The changes to the folder's draft, each in turn with the other writes of it.
    writer: ReleaseFieldWriter,
    _reads: [Subscription; 9],
}

/// The candidate's actions, which its editor and its pictures share.
struct Actions {
    mapping: ImportMappingActions,
    tracks: Rc<ReleaseTrackTableActions>,
}

/// The pane a found folder becomes a release on. It keeps the previous candidate, its editor
/// off, until the reads of the newly selected one have answered, and then shows the new one whole.
pub struct GpuiImportFolder<I: Importer, P: PreviewAudio, S: PersonSources, H: ImageCore> {
    parts: ImportFolderParts<I, P, S, H>,
    banners: ImportBannersFocus,
    /// Reads what a FILE line of the shown candidate's sheets can play from.
    sheet_lines: Entity<SheetLineRead>,
    shown: Option<Shown<I, S, H>>,
    _subscriptions: [Subscription; 6],
}

impl<I: Importer, P: PreviewAudio, S: PersonSources, H: ImageCore> GpuiImportFolder<I, P, S, H> {
    pub fn new(
        parts: ImportFolderParts<I, P, S, H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            parts.mapping.observe_selection(window, cx, Self::follow),
            parts.mapping.observe_picks(cx, Self::show_identify),
            cx.observe(parts.config.config(), |folder, _, cx| folder.show_actions(cx)),
            cx.observe(parts.config.recorded(), |folder, _, cx| folder.show_actions(cx)),
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        let banners = ImportBannersFocus {
            view: cx.focus_handle(),
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
            error_details: cx.focus_handle(),
        };
        let sheet_lines = parts.mapping.sheet_line_read(parts.stack.clone(), cx);
        let mut folder =
            Self { parts, banners, sheet_lines, shown: None, _subscriptions: subscriptions };
        folder.follow(window, cx);
        folder
    }

    /// Takes the candidate the pane reads now, and turns the previous one's editor off.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Leaving the folder stops its waiting import, though its pane stays until the next
        // folder's reads answer.
        let mapping = &self.parts.mapping;
        let shown = self.shown.as_mut();
        if let Some(left) = shown.filter(|shown| !mapping.is_selected(&shown.reads.key, cx)) {
            left.import = None;
        }
        let next = self.parts.mapping.shown(cx);
        let Some((reads, state)) = next else {
            self.shown = None;
            cx.notify();
            return;
        };
        let shown = self.shown.as_ref().map(|shown| shown.reads.head.entity_id());
        if shown != Some(reads.head.entity_id()) {
            self.show(reads, state, window, cx);
        }
        self.show_editable(window, cx);
        cx.notify();
    }

    /// Takes a newly read candidate. The reads of the one shown keep its editor.
    fn show(
        &mut self,
        reads: Candidate,
        state: Entity<CandidatePaneState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let subscriptions = [
            cx.observe_in(&reads.head, window, |folder, _, window, cx| {
                folder.head_changed(window, cx)
            }),
            cx.observe_in(&reads.summary, window, |folder, _, window, cx| {
                folder.summary_changed(window, cx)
            }),
            cx.observe_in(&reads.album_artists, window, |folder, _, window, cx| {
                folder.show_album_artists(window, cx)
            }),
            cx.observe_in(&reads.tracks, window, |folder, _, window, cx| {
                folder.show_tracks(window, cx)
            }),
            cx.observe(&reads.files, |folder, _, cx| folder.show_files(cx)),
            cx.observe(&reads.images, |folder, _, cx| folder.show_images(cx)),
            cx.observe(&reads.filed_album, |folder, _, cx| folder.show_album(cx)),
            cx.observe(&reads.left_out, |folder, _, cx| folder.show_actions(cx)),
            cx.observe_in(&state, window, |folder, _, window, cx| folder.show_search(window, cx)),
        ];
        let writer = ImportMappingFlow::writer(reads.key.clone(), &self.parts.mapping);
        let mapping = ImportMappingFlow::actions(
            reads.key.clone(),
            writer.clone(),
            &self.sheet_lines,
            &self.parts.mapping,
        );
        let tracks = Rc::new(ReleaseTrackTableActions {
            sheet_caption: mapping.sheet_caption.clone(),
            audition: mapping.audition.clone(),
            play_track: None,
        });
        // Find online follows the selection itself. Another read of the same candidate keeps its
        // editor, with what the person is typing, and the import that waits for that text.
        let (previous, browser, import) = match self.shown.take() {
            Some(shown) => {
                let same = shown.reads.key == reads.key;
                (shown.editor.filter(|_| same), shown.browser, shown.import.filter(|_| same))
            }
            None => (None, None, None),
        };
        let kept = previous.is_some();
        let actions = Actions { mapping, tracks };
        let shown = Shown {
            reads,
            state,
            actions,
            editor: previous,
            browser,
            import,
            writer,
            _reads: subscriptions,
        };
        self.shown = Some(shown);
        if kept {
            self.summary_changed(window, cx);
            self.show_album_artists(window, cx);
            self.show_tracks(window, cx);
            self.show_files(cx);
            self.show_images(cx);
            self.show_parts(window, cx);
        } else {
            self.build_editor(window, cx);
        }
        self.show_search(window, cx);
    }

    fn head(&self, cx: &App) -> Option<BridgeImportCandidateHead> {
        self.shown.as_ref()?.reads.head.read(cx).clone()
    }

    fn summary(&self, cx: &App) -> Option<BridgeCandidateDraftSummary> {
        self.shown.as_ref()?.reads.summary.read(cx).clone()
    }

    /// Whether the shown candidate takes changes: its folder can be acted on, and it is the one
    /// selected.
    fn editable(&self, cx: &App) -> bool {
        let Some(shown) = &self.shown else { return false };
        self.parts.mapping.is_selected(&shown.reads.key, cx)
            && self.head(cx).is_some_and(|head| head.actionable)
    }

    fn update_editor(
        &mut self,
        cx: &mut Context<Self>,
        update: impl FnOnce(&mut GpuiReleaseEditor<S, H>, &mut Context<GpuiReleaseEditor<S, H>>),
    ) {
        if let Some(editor) = self.shown.as_ref().and_then(|shown| shown.editor.clone()) {
            editor.update(cx, update);
        }
    }

    /// An editor over the candidate's draft, once it has one.
    fn build_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(content) = self.content(cx) else { return };
        let commands = self.commands();
        let parts = &self.parts;
        let shown = self.shown.as_mut().expect("the editor's content is a shown candidate's");
        let fields = ReleaseFieldsSetup {
            writer: shown.actions.mapping.writer.clone(),
            commands: parts.editing.clone(),
            stack: parts.stack.clone(),
            strings: parts.strings.clone(),
            theme: parts.theme.clone(),
        };
        let setup = ReleaseEditorSetup::new(
            fields,
            parts.people.clone(),
            parts.albums.clone(),
            parts.images.clone(),
        );
        let editor = cx.new(|cx| GpuiReleaseEditor::new(setup, commands, content, window, cx));
        let covers = parts.writes.cover_writes.of(&shown.reads.key);
        editor.update(cx, |_, cx| parts.editing.follow(&covers, cx));
        shown.editor = Some(editor);
        self.show_editable(window, cx);
        cx.notify();
    }

    /// What the editor's own controls do to the shown candidate.
    fn commands(&self) -> ReleaseEditorCommands {
        let shown = self.shown.as_ref().expect("the editor is built for a shown candidate");
        let key = shown.reads.key.clone();
        let services = &self.parts.mapping;
        let act = |act: fn(Vec<u8>, &ImportMappingServices<I, P>, &mut App)| -> WindowAction {
            let (services, key) = (services.clone(), key.clone());
            Rc::new(move |_, cx| act(key.clone(), &services, cx))
        };
        let search: WindowAction = {
            let (services, key) = (services.clone(), key.clone());
            Rc::new(move |_, cx| {
                let search = PaneMove::Open(FindOnlineSection::Search);
                ImportMappingFlow::move_pane(search, &key, &services, cx);
            })
        };
        let writer = shown.writer.clone();
        let (reset_services, reset_key) = (services.clone(), key.clone());
        let (unlink_services, unlink_key) = (services.clone(), key.clone());
        ReleaseEditorCommands {
            identify_automatically: act(ImportMappingFlow::identify),
            search,
            metadata: Rc::new(move |command, window, cx| {
                let key = reset_key.clone();
                let services = &reset_services;
                match command {
                    ReleaseMetadataCommand::ResetToFileMetadata => {
                        ImportMappingFlow::reset_to_file_metadata(key, services, window, cx)
                    }
                    ReleaseMetadataCommand::ClearMetadata => {
                        ImportMappingFlow::clear_metadata(key, services, window, cx)
                    }
                }
            }),
            unlink: Rc::new(move |window, cx| {
                let key = unlink_key.clone();
                ImportMappingFlow::unlink(key, &unlink_services, window, cx);
            }),
            pick_album: Rc::new(move |pick, window, cx| {
                drop(writer.send(move |_| ReleaseFormChange::Album(pick), window, cx));
            }),
            open_web_page: self.parts.host.open_web_page.clone(),
            tracks: shown.actions.tracks.clone(),
        }
    }

    /// What the editor shows, each value from its read; `None` while the candidate has no draft.
    fn content(&self, cx: &Context<Self>) -> Option<ReleaseEditorContent> {
        let summary = self.summary(cx)?;
        let reads = &self.shown.as_ref()?.reads;
        let sides = reads.tracks.read(cx).as_ref().map(|tracks| tracks.sides.clone());
        Some(ReleaseEditorContent {
            values: summary.metadata_draft.clone(),
            offers: summary.pressing_offers.clone(),
            album_artists: reads.album_artists.read(cx).clone(),
            cover: summary.cover.clone(),
            cover_commands: self.cover_commands(&summary, cx),
            can_identify: !self.parts.mapping.is_applying(&reads.key, cx),
            source_audio: summary.source_audio.clone(),
            catalogs: catalogs(&summary),
            album: self.album(cx),
            images: self.pictures(cx),
            tracks: sides,
            files: self.files(cx),
            actions: self.action_row(cx),
        })
    }

    /// The album an import of the draft files under; `None` while the draft is blank.
    fn album(&self, cx: &App) -> Option<BridgeDraftAlbum> {
        if self.summary(cx)?.metadata_draft_is_blank {
            return None;
        }
        self.shown.as_ref()?.reads.filed_album.read(cx).clone()
    }

    /// The folder's files that no track plays, while it has any.
    fn files(&self, cx: &App) -> Option<Rc<[BridgeMappingFileRow]>> {
        let read = self.shown.as_ref()?.reads.files.read(cx).as_ref();
        read.map(|read| read.rows.clone().into())
    }

    /// The folder's pictures, while it has any.
    fn pictures(&self, cx: &App) -> Option<ImportImageList> {
        let shown = self.shown.as_ref()?;
        let images = shown.reads.images.read(cx).as_ref();
        images.map(|read| ImportImageList::Folder {
            key: shown.reads.key.clone(),
            images: read.images.clone().into(),
            open: shown.actions.mapping.open_images.clone(),
        })
    }

    /// The commit row over the draft, absent while the draft is entirely blank.
    fn action_row(&self, cx: &Context<Self>) -> ReleaseEditorActionRow {
        let commit = self.summary(cx).filter(|summary| !summary.metadata_draft_is_blank);
        ReleaseEditorActionRow::Importing(commit.zip(self.head(cx)).map(|(summary, head)| {
            let config = &self.parts.config;
            let destination =
                config.chooses_import_destination(cx).then(|| ImportDestinationChoice {
                    home: config.home().read(cx).clone(),
                    destination: config.config().read(cx).import_destination,
                    select: self.parts.host.select_destination.clone(),
                });
            let folder_check = match head.placement {
                BridgeCandidatePanePlacement::Pending { folder_check } => folder_check,
                BridgeCandidatePanePlacement::Skipped | BridgeCandidatePanePlacement::Done => None,
            };
            let reads = &self.shown.as_ref().expect("the commit is a shown candidate's").reads;
            ImportCommitControls {
                untitled_tracks: summary.untitled_track_count,
                folder_check,
                left_out_audio: reads.left_out.read(cx).clone(),
                import_status: head.import_status,
                destination,
                import: self.import(cx),
            }
        }))
    }

    /// What a press of *Import* or *Retry import* does.
    fn import(&self, cx: &Context<Self>) -> WindowAction {
        let pane = cx.weak_entity();
        Rc::new(move |window, cx| {
            if let Err(gone) = pane.update(cx, |pane, cx| pane.start_import(window, cx)) {
                tracing::debug!("No pane to import in: {gone}");
            }
        })
    }

    /// Stores the field with the focus, then has the window start the import. Another press
    /// replaces the import that waits.
    fn start_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown.as_mut().expect("an import is a shown candidate's");
        let (key, import) = (shown.reads.key.clone(), self.parts.host.import.clone());
        let services = &self.parts.mapping;
        shown.import =
            Some(ImportMappingFlow::after_commit(services, window, cx, move |window, cx| {
                import(key, window, cx)
            }));
    }

    /// A click on the cover opens its sheet, and a picture of this folder dropped on it becomes
    /// the cover; `None` where there is no artwork to pick from.
    fn cover_commands(
        &self,
        summary: &BridgeCandidateDraftSummary,
        cx: &Context<Self>,
    ) -> Option<CoverWellCommands> {
        if !summary.has_cover_options {
            return None;
        }
        let key = self.shown.as_ref()?.reads.key.clone();
        let parts = &self.parts;
        let open: WindowAction = {
            let (key, services) = (key.clone(), parts.mapping.clone());
            let (stack, covers, pictures) =
                (parts.stack.clone(), parts.covers.clone(), parts.pictures.clone());
            Rc::new(move |window, cx| {
                let (refresh, save) = ImportMappingFlow::cover_calls(key.clone(), &services);
                let pictures = pictures.clone();
                let owner = CoverGalleryOwner::Candidate {
                    key: key.clone(),
                    open: Rc::new(move |request| pictures.cover_gallery(request)),
                };
                let (mapping, candidate) = (services.clone(), key.clone());
                let find_release: WindowAction = Rc::new(move |_, cx| {
                    ImportMappingFlow::move_pane(PaneMove::FindOnline, &candidate, &mapping, cx)
                });
                let sheet = CoverSheetParts {
                    owner,
                    refresh,
                    find_release: Some(FindRelease { find: find_release, held: None }),
                    opens_on: None,
                    save,
                };
                GpuiAlbumChangeCover::open(&stack, covers.clone(), sheet, window, cx);
            })
        };
        let pane = cx.weak_entity();
        let from = PictureOrigin::Folder(key);
        let set = Rc::new(move |file_id, window: &mut Window, cx: &mut App| {
            if let Err(gone) = pane.update(cx, |pane, cx| pane.drop_cover(file_id, window, cx)) {
                tracing::debug!("No pane to drop the cover in: {gone}");
            }
        });
        Some(CoverWellCommands { open, drop_picture: Some(DropPicture { from, set }) })
    }

    /// Makes the dropped picture the cover, once core has answered the covers and the draft
    /// writes before it: core refuses a cover write that another change overtook.
    fn drop_cover(&self, file_id: String, window: &Window, cx: &App) {
        let shown = self.shown.as_ref().expect("a cover takes drops for a shown candidate");
        let (key, services) = (shown.reads.key.clone(), self.parts.mapping.clone());
        let cover = BridgeCoverSelection::ReleaseImage { file_id };
        let write = ImportMappingFlow::cover_write(key.clone(), cover, &services);
        let send = move |_: &mut Window, cx: &mut App| {
            ImportMappingFlow::send_dropped_cover(write, &services, cx)
        };
        let covers = self.parts.writes.cover_writes.of(&key);
        drop(covers.push(send, window, cx));
    }

    fn head_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A folder that left the list states nothing of itself, and one that returns is read anew.
        if self.head(cx).is_none() {
            if let Some(shown) = &mut self.shown {
                shown.editor = None;
                shown.browser = None;
            }
        } else {
            self.show_parts(window, cx);
        }
        cx.notify();
    }

    /// Shows what depends on the head: the commit row, whether the editor takes changes and where
    /// the pane stands.
    fn show_parts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown.as_ref().is_some_and(|shown| shown.editor.is_none()) {
            self.build_editor(window, cx);
        }
        self.show_actions(cx);
        self.show_editable(window, cx);
        self.show_search(window, cx);
    }

    fn summary_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has_editor = self.shown.as_ref().is_some_and(|shown| shown.editor.is_some());
        match self.summary(cx) {
            None => {
                if let Some(shown) = &mut self.shown {
                    shown.editor = None;
                }
            }
            Some(_) if !has_editor => self.build_editor(window, cx),
            Some(summary) => {
                let commands = self.cover_commands(&summary, cx);
                let album = self.album(cx);
                self.update_editor(cx, |editor, cx| {
                    let (values, offers) =
                        (summary.metadata_draft.clone(), summary.pressing_offers.clone());
                    editor.set_values(values, offers, window, cx);
                    let catalogs = catalogs(&summary);
                    editor.set_head(summary.cover, commands, summary.source_audio, catalogs, cx);
                    editor.set_album(album, cx);
                });
                self.show_actions(cx);
            }
        }
        cx.notify();
    }

    fn show_actions(&mut self, cx: &mut Context<Self>) {
        if self.summary(cx).is_none() {
            return;
        }
        let actions = self.action_row(cx);
        self.update_editor(cx, |editor, cx| editor.set_actions(actions, cx));
    }

    fn show_editable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editable = self.editable(cx);
        self.update_editor(cx, |editor, cx| editor.set_editable(editable, window, cx));
    }

    fn show_identify(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let can_identify = !self.parts.mapping.is_applying(&shown.reads.key, cx);
        self.update_editor(cx, |editor, cx| editor.set_can_identify(can_identify, cx));
    }

    fn show_album(&mut self, cx: &mut Context<Self>) {
        let album = self.album(cx);
        self.update_editor(cx, |editor, cx| editor.set_album(album, cx));
    }

    fn show_album_artists(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let artists = shown.reads.album_artists.read(cx).clone();
        self.update_editor(cx, |editor, cx| editor.set_album_artists(artists, window, cx));
    }

    fn show_tracks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let sides = shown.reads.tracks.read(cx).as_ref().map(|tracks| tracks.sides.clone());
        self.update_editor(cx, |editor, cx| editor.set_tracks(sides, window, cx));
    }

    fn show_files(&mut self, cx: &mut Context<Self>) {
        let rows = self.files(cx);
        self.update_editor(cx, |editor, cx| editor.set_files(rows, cx));
    }

    fn show_images(&mut self, cx: &mut Context<Self>) {
        let images = self.pictures(cx);
        self.update_editor(cx, |editor, cx| editor.set_images(images, cx));
    }

    /// Whether the candidate's pane stands on Find online: where the person moved it, or else
    /// where core says it opens.
    fn searching(&self, cx: &App) -> bool {
        let Some(shown) = &self.shown else { return false };
        self.head(cx).is_some_and(|head| shown.state.read(cx).searching(&head.stage))
    }

    /// Puts Find online in the editor's place, or takes it away.
    fn show_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let searching = self.searching(cx);
        let Some(shown) = &mut self.shown else { return };
        if !searching {
            shown.browser = None;
        } else if shown.browser.is_none() {
            let browser = self.parts.browser.clone();
            let writes = self.parts.writes.clone();
            shown.browser =
                Some(cx.new(|cx| ImportOnlineMetadataBrowser::new(browser, writes, window, cx)));
        }
        let search = shown.browser.clone().map(Into::into);
        self.update_editor(cx, |editor, cx| editor.set_search(search, cx));
        cx.notify();
    }

    /// What the library holds of the release, why the import failed and why the last command did.
    fn banners(&self, head: &BridgeImportCandidateHead, cx: &Context<Self>) -> Vec<AnyElement> {
        let (failure, pane_failure) = match &head.stage {
            BridgeCandidateStage::Drafting { failure, pane_failure, .. } => {
                (failure.clone(), pane_failure.as_ref())
            }
            BridgeCandidateStage::Imported { .. } => (None, None),
        };
        // Find online states the pane's failure itself while it stands in the editor's place.
        let searching = self.shown.as_ref().is_some_and(|shown| shown.browser.is_some());
        let pane_failure = pane_failure.filter(|_| !searching);
        let strings = self.parts.strings.read(cx);
        let error = pane_failure.and_then(|failure| failure.display_error(strings));
        let banners = ImportConfirmationBanners {
            library_status: self.summary(cx).and_then(|summary| summary.picked_library_status),
            import_status: head.import_status.clone(),
            error,
            failure,
            can_edit: self.editable(cx),
            retry: self.import(cx),
            view_in_library: self.parts.host.view_in_library.clone(),
            theme: self.parts.theme.read(cx).theme(),
        };
        banners.elements(&self.banners, &self.parts.stack, &self.parts.strings, cx)
    }
}

/// What the card shows of the catalogs that describe the draft.
fn catalogs(summary: &BridgeCandidateDraftSummary) -> ReleaseEditorCatalogs {
    let pressing_unknown =
        matches!(summary.release_link, Some(BridgeReleaseLink::AlbumWithoutPressing));
    let records =
        summary.records.clone().map(|records| LinkedRecords { records, pressing_unknown });
    ReleaseEditorCatalogs { records, discogs_page: summary.discogs_page.clone() }
}

impl<I: Importer, P: PreviewAudio, S: PersonSources, H: ImageCore> Render
    for GpuiImportFolder<I, P, S, H>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(head) = self.head(cx) else { return Empty.into_any_element() };
        let theme = self.parts.theme.read(cx).theme();
        let line = candidate_line(&head, &self.parts.host.places, &self.parts.mapping, theme);
        let banners = self.banners(&head, cx);
        let line = self.parts.strings.update(cx, |strings, cx| line.element(strings, window, cx));
        let editor = self.shown.as_ref().and_then(|shown| shown.editor.clone());
        // Find online shows while the draft is still a read away.
        let editor = match editor {
            Some(editor) => Some(editor.into_any_element()),
            None => {
                let browser = self.shown.as_ref().and_then(|shown| shown.browser.clone());
                browser.map(IntoElement::into_any_element)
            }
        };
        folder_pane("import-folder", [line].into_iter().chain(banners).chain(editor))
    }
}
