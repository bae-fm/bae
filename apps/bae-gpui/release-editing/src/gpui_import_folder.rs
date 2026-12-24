//! The pane of a found folder: the folder's line, what an import says before it runs, and the
//! release editor over the candidate's draft, or Find online in the editor's place while the
//! person searches.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, PaneFailureLine},
    strings::Strings,
    theme::GpuiWindowTheme,
    BridgeCandidateDraftSummary, BridgeCandidatePanePlacement, BridgeCandidateStage,
    BridgeDraftAlbum, BridgeImportCandidateHead, BridgeImportDestination, BridgeMappingFileRow,
    BridgeMetadataPresentation, BridgeReleaseLink, BridgeTriageTab,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, ImageCore, ImageStore, ImportPictureReads, PersonSources, PreviewAudio,
    ReleaseFormChange,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, PopUpChoose, Presentations, WindowAction,
};
use bae_gpui_components::{EditingCommitCommands, OpenRecord, WriteQueue};
use bae_gpui_import_confirmation::{
    CoverServices, CoverSheetParts, GpuiAlbumChangeCover, ImportBannersFocus,
    ImportConfirmationBanners, ViewInLibrary,
};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    cover_gallery_state::CoverGalleryOwner,
    desktop_subscriptions::Candidate,
    importer::Importer,
};
use gpui::{
    AnyElement, App, AppContext, Context, Empty, Entity, IntoElement, Render, Subscription, Task,
    Window,
};

use crate::{
    import_folder_pane::{folder_pane, FolderKeyAction, ImportFolderPlaces},
    AlbumSearchServices, CoverWellCommands, DropPicture, FindOnlineBrowserParts, FolderPaths,
    GpuiImportFolderLine, GpuiReleaseEditor, ImportCommitControls, ImportDestinationChoice,
    ImportImageList, ImportMappingActions, ImportMappingFlow, ImportMappingServices,
    ImportOnlineMetadataBrowser, LinkedRecords, PeoplePickerServices, PictureOrigin,
    ReleaseEditorActionRow, ReleaseEditorCommands, ReleaseEditorContent, ReleaseEditorSetup,
    ReleaseFieldsSetup, ReleaseMetadataCommand, ReleaseTrackTableActions,
};

/// What the pane asks of its window.
#[derive(Clone)]
pub struct ImportFolderHost {
    pub places: ImportFolderPlaces,
    pub view_in_library: ViewInLibrary,
    pub open_record: OpenRecord,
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
    /// The same words for the fields, which read them while they build their menus and names.
    field_strings: Rc<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<I: Importer, P: PreviewAudio, S, H: ImageCore> ImportFolderParts<I, P, S, H> {
    pub fn new(
        host: ImportFolderHost,
        mapping: Rc<ImportMappingServices<I, P>>,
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
        field_strings: Rc<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self {
            host,
            mapping,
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
            field_strings,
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
    shown: Option<Shown<I, S, H>>,
    /// The writes of the pictures dropped on the cover, one at a time. core runs a cover write
    /// to its end, so nothing cancels one, and the person is told of a refused one whatever the
    /// pane shows by then.
    cover_writes: WriteQueue,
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
        let mut folder = Self {
            parts,
            banners,
            shown: None,
            cover_writes: WriteQueue::default(),
            _subscriptions: subscriptions,
        };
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
        let mapping = ImportMappingFlow::actions(reads.key.clone(), &self.parts.mapping);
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
            strings: parts.field_strings.clone(),
            theme: parts.theme.clone(),
        };
        let setup = ReleaseEditorSetup::new(
            fields,
            parts.people.clone(),
            parts.albums.clone(),
            parts.images.clone(),
        );
        let editor = cx.new(|cx| GpuiReleaseEditor::new(setup, commands, content, window, cx));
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
        let writer = shown.actions.mapping.writer.clone();
        let (reset_services, reset_key) = (services.clone(), key.clone());
        ReleaseEditorCommands {
            identify_automatically: act(ImportMappingFlow::identify),
            search,
            metadata: Rc::new(move |command, _, cx| {
                let key = reset_key.clone();
                match command {
                    ReleaseMetadataCommand::ResetToFileMetadata => {
                        ImportMappingFlow::reset_to_file_metadata(key, &reset_services, cx)
                    }
                    ReleaseMetadataCommand::ClearMetadata => {
                        ImportMappingFlow::clear_metadata(key, &reset_services, cx)
                    }
                }
            }),
            unlink: act(ImportMappingFlow::unlink),
            pick_album: Rc::new(move |pick, window, cx| {
                drop(writer.send(move |_| ReleaseFormChange::Album(pick), window, cx));
            }),
            open_record: self.parts.host.open_record.clone(),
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
            records: records(&summary),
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
            let destination = config.syncs(cx).then(|| ImportDestinationChoice {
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
                    find_release: Some(find_release),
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

    /// Makes the dropped picture the cover, once core has answered the drops before it: core
    /// refuses a cover write that another one overtook.
    fn drop_cover(&self, file_id: String, window: &Window, cx: &App) {
        let shown = self.shown.as_ref().expect("a cover takes drops for a shown candidate");
        let (key, services) = (shown.reads.key.clone(), self.parts.mapping.clone());
        let write = move |_: &mut Window, cx: &mut App| {
            ImportMappingFlow::drop_cover(key, file_id, &services, cx)
        };
        drop(self.cover_writes.push(write, window, cx));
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
                    let records = records(&summary);
                    editor.set_head(summary.cover, commands, summary.source_audio, records, cx);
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
        let opens_on = self.head(cx).and_then(|head| match head.stage {
            BridgeCandidateStage::Drafting { opens_on, .. } => Some(opens_on),
            BridgeCandidateStage::Imported { .. } => None,
        });
        opens_on.is_some()
            && shown.state.read(cx).presentation(opens_on) == BridgeMetadataPresentation::FindOnline
    }

    /// Puts Find online in the editor's place, or takes it away.
    fn show_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let searching = self.searching(cx);
        let Some(shown) = &mut self.shown else { return };
        if !searching {
            shown.browser = None;
        } else if shown.browser.is_none() {
            let browser = self.parts.browser.clone();
            shown.browser =
                Some(cx.new(|cx| ImportOnlineMetadataBrowser::new(browser, window, cx)));
        }
        let search = shown.browser.clone().map(Into::into);
        self.update_editor(cx, |editor, cx| editor.set_search(search, cx));
        cx.notify();
    }

    /// The folder's line, as the queue places it.
    fn line(&self, head: &BridgeImportCandidateHead, cx: &App) -> GpuiImportFolderLine {
        let candidate = &head.candidate;
        let tab = match head.placement {
            BridgeCandidatePanePlacement::Pending { .. } => BridgeTriageTab::Pending,
            BridgeCandidatePanePlacement::Skipped => BridgeTriageTab::Skipped,
            BridgeCandidatePanePlacement::Done => BridgeTriageTab::Done,
        };
        let places = &self.parts.host.places;
        let (show_in_queue, key) = (places.show_in_queue.clone(), candidate.candidate_key.clone());
        let folder_paths: FolderPaths = {
            let (services, key) = (self.parts.mapping.clone(), key.clone());
            Rc::new(move |cx| ImportMappingFlow::source_folders(key.clone(), &services, cx))
        };
        GpuiImportFolderLine {
            id: "import-folder-line".into(),
            tab: Some(tab),
            folder_name: candidate.source_folder_name.clone().into(),
            folder_paths,
            navigate: Rc::new(move |window, cx| show_in_queue(key.clone(), window, cx)),
            show_folder: places.show_folder.clone(),
            report: places.report.clone(),
            theme: self.parts.theme.read(cx).theme(),
        }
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
        let error = pane_failure.and_then(|failure| {
            let line = failure.line(strings)?;
            Some(failure.error.display_error(strings)?.rewording(|_| line))
        });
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

/// The catalog records of the draft's link.
fn records(summary: &BridgeCandidateDraftSummary) -> Option<LinkedRecords> {
    let pressing_unknown =
        matches!(summary.release_link, Some(BridgeReleaseLink::AlbumWithoutPressing));
    summary.records.clone().map(|records| LinkedRecords { records, pressing_unknown })
}

impl<I: Importer, P: PreviewAudio, S: PersonSources, H: ImageCore> Render
    for GpuiImportFolder<I, P, S, H>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(head) = self.head(cx) else { return Empty.into_any_element() };
        let line = self.line(&head, cx);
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
