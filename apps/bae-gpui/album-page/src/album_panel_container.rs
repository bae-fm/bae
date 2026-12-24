//! The open album's page: its reads, what it shows of them, and what its header, menu, cover
//! and sheets do.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_tracks::OpenLink;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, LocalizedFailure},
    diagnostics::report_bug,
    text,
    theme::GpuiTheme,
    BridgeAlbumDetailRequest, BridgeAlbumHead, BridgeAlbumRating, BridgeAlbumReleaseChoices,
    BridgeConfig, BridgeCoverImageSource, BridgeError, BridgeRatingTarget, BridgeStars, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    AlbumPageReader, AlbumWrites, Downloads, ImageContent, ImageCore, ImageStore, ImportAnswer,
    Library, LibraryCalls, LibrarySessionHandle, PendingHeart, Playback, Queue, ReleaseEditor,
    Sync,
};
use bae_gpui_bae_kit_store::{ReleaseDetail, UnansweredCount};
use bae_gpui_bae_kit_views::{
    track_row_bounds::TrackRowBounds, view_work_counter::ViewWorkCounter, AlertRequest,
    EntitySheet, FailedReadNotice, NoticeLook, PresentationId, WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkShadow, OpenRecord};
use bae_gpui_library_kit::{
    delete_album_confirmation, delete_release_confirmation, Commands, ListedTrackActions,
};
use bae_gpui_picture_gallery::{CoverLightboxParts, GpuiCoverLightbox, ShowPicture};
use bae_gpui_services::{
    artwork::PictureTextReader,
    cover_gallery_state::{CoverGalleryOwner, CoverGalleryState},
    outputs::OutputCalls,
    track_save::TrackSave,
};
use bae_gpui_storage_manager::{StorageActionRunner, StorageActionTargets};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, Styled, Subscription, Task, WeakEntity, Window,
};

use crate::{
    AlbumPageActions, AlbumStorageServices, GpuiAlbumHeader, GpuiAlbumMenu, GpuiAlbumPanel,
    GpuiAlbumStorage, GpuiReleaseDetailsContainer, GpuiTrackColumnsContainer, HeaderUnder,
    ReleaseDetailsParts,
};

/// The release that Edit opens the release editor on.
pub struct EditedRelease {
    pub release_id: String,
    /// The release's name, as the release picker says it.
    pub name: String,
    pub album_id: String,
}

/// Open the release editor on a release. Dropping the task ends the editor's opening.
pub type EditRelease = Rc<dyn Fn(EditedRelease, &mut Window, &mut App) -> Task<()>>;

/// Look the catalogs up for the pictures of the release with this id.
pub type RefreshCovers = Rc<dyn Fn(String) -> ImportAnswer<()>>;

/// What an album page reads, writes and draws with, in its window.
pub struct AlbumPageParts<H, C, E, R, S, D, I>
where
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    actions: ListedTrackActions<H, C, E>,
    library: Rc<Library<H>>,
    /// Runs the page's calls and shows their failures.
    commands: Commands,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    files: StorageActionRunner<R, S, D, C>,
    storage: Rc<dyn Fn() -> AlbumStorageServices>,
    images: ImageStore<I>,
    config: Entity<BridgeConfig>,
    refresh_covers: RefreshCovers,
    open_record: OpenRecord,
    text_reader: Arc<dyn PictureTextReader>,
    edit: EditRelease,
}

impl<H, C, E, R, S, D, I> AlbumPageParts<H, C, E, R, S, D, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    /// `actions` are the track rows', which carry the window's navigation, stack, theme and
    /// strings. The page reads and writes `library`, runs its calls through `commands`,
    /// counts what it asks in `unanswered` and gives `on_cancel_error` the failure to end a
    /// read. `files` runs Export…, Save as… and the Storage sheet's actions, whose failures the
    /// page titles, and `storage`
    /// makes what each Storage sheet reads and draws with. The Detail setting of `config` says how much of a
    /// release the header shows. `open_record` opens a catalog's page from Details,
    /// `text_reader` reads the text of a picture the lightbox shows, and `edit` opens the
    /// release editor.
    #[expect(clippy::too_many_arguments, reason = "what the page's parts read and ask")]
    pub fn new(
        actions: ListedTrackActions<H, C, E>,
        library: Rc<Library<H>>,
        commands: Commands,
        unanswered: UnansweredCount,
        on_cancel_error: Rc<dyn Fn(BridgeError)>,
        files: StorageActionRunner<R, S, D, C>,
        storage: Rc<dyn Fn() -> AlbumStorageServices>,
        images: ImageStore<I>,
        config: Entity<BridgeConfig>,
        refresh_covers: RefreshCovers,
        open_record: OpenRecord,
        text_reader: Arc<dyn PictureTextReader>,
        edit: EditRelease,
    ) -> Self {
        Self {
            actions,
            library,
            commands,
            unanswered,
            on_cancel_error,
            files: files.titling_failures(),
            storage,
            images,
            config,
            refresh_covers,
            open_record,
            text_reader,
            edit,
        }
    }
}

/// What a delete from the page deletes.
enum Deleted {
    Album,
    Release(String),
}

/// The lightbox of a release's pictures, while it is up. Dropping its gallery ends the read
/// and the lookup.
struct Pictures {
    sheet: PresentationId,
    covers: Entity<CoverGalleryState>,
    /// The failure of the catalogs' lookup that the app's alert was told last.
    reported: Option<DisplayError>,
    _follows: Subscription,
}

/// What the header draws of the page's answers. The tracks are the columns' to draw.
struct Head {
    head: BridgeAlbumHead,
    choices: BridgeAlbumReleaseChoices,
    release: ReleaseDetail,
}

/// The album page of one album, which the grid shows under the album's card. It draws
/// nothing until its reads answer.
pub struct GpuiAlbumPanelContainer<H, C, E, R, S, D, I>
where
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    parts: Rc<AlbumPageParts<H, C, E, R, S, D, I>>,
    album_id: String,
    reader: Entity<AlbumPageReader>,
    columns: Entity<GpuiTrackColumnsContainer<H, C, E>>,
    pending_heart: Entity<PendingHeart>,
    /// What the reads were opened with, while the album is the open one.
    request: Option<BridgeAlbumDetailRequest>,
    /// The Details and Storage sheets the page opened.
    sheets: Vec<EntitySheet>,
    /// The alert that asked last before a delete.
    confirmation: Option<PresentationId>,
    pictures: Option<Pictures>,
    /// Edit's opening of the release editor.
    edit: Option<Task<()>>,
    close_focus: FocusHandle,
}

impl<H, C, E, R, S, D, I> GpuiAlbumPanelContainer<H, C, E, R, S, D, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    R: ReleaseEditor,
    S: Sync,
    D: Downloads,
    I: ImageCore,
{
    /// The page of `album_id`, which reads the album while it is the open one. It reports
    /// where it draws each track's row to `rows`.
    pub fn new(
        parts: Rc<AlbumPageParts<H, C, E, R, S, D, I>>,
        album_id: String,
        rows: TrackRowBounds,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let actions = &parts.actions;
        let on_cancel_error = parts.on_cancel_error.clone();
        let reader = cx.new(|_| {
            AlbumPageReader::new(
                parts.unanswered.clone(),
                actions.strings().clone(),
                move |error| on_cancel_error(error),
            )
        });
        let columns = cx.new(|cx| GpuiTrackColumnsContainer::new(actions.clone(), rows, cx));
        let pending_heart = cx.new(|_| PendingHeart::default());
        cx.observe_in(&reader, window, |page, _, window, cx| page.follow_reads(window, cx))
            .detach();
        cx.observe_in(actions.ui(), window, |page, _, window, cx| page.follow_ui(window, cx))
            .detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.config, |_, _, cx| cx.notify()).detach();
        cx.observe(&pending_heart, |_, _, cx| cx.notify()).detach();
        cx.on_release_in(window, |page, window, cx| page.close_overlays(window, cx)).detach();
        let mut page = Self {
            parts,
            album_id,
            reader,
            columns,
            pending_heart,
            request: None,
            sheets: Vec::new(),
            confirmation: None,
            pictures: None,
            edit: None,
            close_focus: cx.focus_handle().tab_stop(true),
        };
        page.follow_ui(window, cx);
        page
    }

    /// Read what the window shows of the album. Once another album or none is open, the reads
    /// and everything opened from the page close, and the page keeps what it showed while the
    /// grid closes it.
    fn follow_ui(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ui = self.parts.actions.ui().read(cx);
        let request = ui.album_request().filter(|request| request.album_id == self.album_id);
        if request == self.request {
            return;
        }
        match &request {
            Some(request) => {
                let reads = self.parts.library.album_page_reads();
                let request = request.clone();
                self.reader.update(cx, |reader, cx| reader.show(&*reads, request, cx));
            }
            None => {
                self.reader.update(cx, |reader, _| {
                    reader.close();
                });
                self.close_overlays(window, cx);
            }
        }
        self.request = request;
    }

    fn follow_reads(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = self.reader.read(cx).state().answer().flatten();
        if let Some(detail) = answer {
            let release = detail.release.id.clone();
            let is_compilation = detail.head.album.is_compilation;
            let track_list = detail.track_list.clone();
            self.columns.update(cx, |columns, cx| {
                columns.show(&release, is_compilation, &track_list, window, cx);
            });
        }
        cx.notify();
    }

    fn close_overlays(&mut self, window: &mut Window, cx: &mut App) {
        self.edit = None;
        for sheet in self.sheets.drain(..) {
            sheet.withdraw(window, cx);
        }
        let stack = self.parts.actions.stack().clone();
        let entries =
            [self.pictures.take().map(|pictures| pictures.sheet), self.confirmation.take()];
        for entry in entries.into_iter().flatten() {
            stack.update(cx, |stack, cx| stack.withdraw(entry, window, cx));
        }
    }

    /// An action of the window that runs `act` on the page, while there is one.
    fn action(
        page: WeakEntity<Self>,
        act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> WindowAction {
        Rc::new(move |window, cx| {
            // A released page has closed, with its controls.
            drop(page.update(cx, |page, cx| act(page, window, cx)));
        })
    }

    fn close_page(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.parts.actions.ui().update(cx, |ui, cx| ui.select_album(None, cx));
    }

    /// Show the release the person picked. Picking the primary release clears the choice
    /// instead of storing it.
    fn select_release(&mut self, release: String, primary: &str, cx: &mut Context<Self>) {
        let chosen = (release != primary).then_some(release);
        let album = self.album_id.clone();
        self.parts.actions.ui().update(cx, |ui, cx| ui.select_release(album, chosen, cx));
    }

    fn play(&mut self, release: &str, shuffle: bool, window: &mut Window, cx: &mut Context<Self>) {
        let playback = self.parts.library.playback();
        let play = playback.play_release(release.to_owned(), None, shuffle);
        self.parts.commands.play(play, window, cx);
    }

    /// The shown release's tracks, in the order the page lists them.
    fn track_ids(&self, cx: &App) -> Vec<String> {
        let detail = self.reader.read(cx).state().answer().flatten();
        detail
            .into_iter()
            .flat_map(|detail| &detail.track_list.track_groups)
            .flat_map(|group| &group.tracks)
            .map(|track| track.id.clone())
            .collect()
    }

    fn play_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tracks = self.track_ids(cx);
        let add = self.parts.library.queue().add_next(tracks);
        self.parts.commands.add(add, window, cx);
    }

    fn add_to_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tracks = self.track_ids(cx);
        let add = self.parts.library.queue().add_to_queue(tracks);
        self.parts.commands.add(add, window, cx);
    }

    fn rating_target(&self) -> BridgeRatingTarget {
        BridgeRatingTarget::Album { id: self.album_id.clone() }
    }

    /// The album's rating, with the heart the person just chose in place of the read's until
    /// the write returns.
    fn shown_rating(&self, read: &BridgeAlbumRating, cx: &App) -> BridgeAlbumRating {
        match (read, self.pending_heart.read(cx).choice(&self.rating_target())) {
            (BridgeAlbumRating::Heart { hearters, .. }, Some(hearted)) => {
                BridgeAlbumRating::Heart { hearted, hearters: hearters.clone() }
            }
            _ => read.clone(),
        }
    }

    fn rate(&mut self, stars: Option<BridgeStars>, window: &mut Window, cx: &mut Context<Self>) {
        let write = self.parts.library.album_writes().set_rating(self.rating_target(), stars);
        self.parts.commands.run(write, window, cx, |(), _| {});
    }

    fn set_hearted(&mut self, hearted: bool, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.rating_target();
        let writes = self.parts.library.album_writes();
        let report = self.parts.commands.report(window);
        let unanswered = &self.parts.unanswered;
        self.pending_heart.update(cx, |pending, cx| {
            let report = move |error, cx: &mut Context<PendingHeart>| report(&error, cx);
            pending.choose(target, hearted, &*writes, unanswered, report, cx);
        });
    }

    fn set_as_primary(&mut self, release: &str, window: &mut Window, cx: &mut Context<Self>) {
        let actions = &self.parts.actions;
        let writes = self.parts.library.album_writes();
        let write = writes.set_primary_release(self.album_id.clone(), release.to_owned());
        let (ui, strings) = (actions.ui().clone(), actions.strings().clone());
        let window_id = window.window_handle().window_id();
        self.parts.commands.run(async move { Ok(write.await) }, window, cx, move |result, cx| {
            let Err(error) = result else { return };
            let words = strings.read(cx);
            // An error with no line, such as a cancellation, shows nothing.
            let Some(failure) = error.display_error(words) else { return };
            let context = text!(words, Localizable, "Failed to set primary release");
            let failure = failure.adding_context(&context, words);
            ui.update(cx, |ui, cx| ui.show_error(window_id, failure, None, cx));
        });
    }

    fn ask_to_delete(&mut self, deleted: Deleted, window: &mut Window, cx: &mut Context<Self>) {
        let strings = self.parts.actions.strings().read(cx);
        let page = cx.weak_entity();
        let request: AlertRequest = match deleted {
            Deleted::Album => {
                let delete = Self::action(page, |page, window, cx| {
                    page.delete(Deleted::Album, window, cx);
                });
                delete_album_confirmation(strings, move |window, cx| delete(window, cx))
            }
            Deleted::Release(release) => {
                let delete = Self::action(page, move |page, window, cx| {
                    page.delete(Deleted::Release(release.clone()), window, cx);
                });
                delete_release_confirmation(strings, move |window, cx| delete(window, cx))
            }
        };
        let stack = self.parts.actions.stack().clone();
        self.confirmation = stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }

    /// Delete the album or a release of it. A release delete that succeeds closes the page if
    /// this album is still the open one, and a deleted album's page closes as the album leaves
    /// the grid's list. A delete that fails keeps the page and says why, also once the page
    /// has closed.
    fn delete(&mut self, deleted: Deleted, window: &mut Window, cx: &mut Context<Self>) {
        let actions = &self.parts.actions;
        let writes = self.parts.library.album_writes();
        let (ui, strings) = (actions.ui().clone(), actions.strings().clone());
        let window_id = window.window_handle().window_id();
        let album = self.album_id.clone();
        let closes = matches!(deleted, Deleted::Release(_)).then(|| album.clone());
        let answered = move |result: Result<(), BridgeError>, cx: &mut App| match result {
            Ok(()) => {
                let Some(album) = closes else { return };
                ui.update(cx, |ui, cx| {
                    if ui.album_request().is_some_and(|request| request.album_id == album) {
                        ui.select_album(None, cx);
                    }
                });
            }
            Err(error) => {
                let words = strings.read(cx);
                let Some(failure) = error.display_error(words) else { return };
                let title = text!(words, Localizable, "Delete failed").into_owned();
                ui.update(cx, |ui, cx| ui.show_error(window_id, failure, Some(title), cx));
            }
        };
        self.reader.update(cx, |reader, cx| match deleted {
            Deleted::Album => reader.delete(writes.delete_album(album), answered, cx),
            Deleted::Release(release) => {
                reader.delete(writes.delete_release(release), answered, cx);
            }
        });
    }

    fn keep_sheet(&mut self, sheet: EntitySheet, cx: &App) {
        self.sheets.retain(|sheet| sheet.is_open(cx));
        self.sheets.push(sheet);
    }

    fn manage_storage(
        &mut self,
        release: String,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let services = (self.parts.storage)();
        let files = self.parts.files.clone();
        let sheet = GpuiAlbumStorage::open(release, title, files, services, window, cx);
        self.keep_sheet(sheet, cx);
    }

    fn show_details(&mut self, release: String, window: &mut Window, cx: &mut Context<Self>) {
        let actions = &self.parts.actions;
        let parts = ReleaseDetailsParts {
            credits: actions.credits_parts(),
            open_record: self.parts.open_record.clone(),
        };
        let reads = self.parts.library.album_page_reads();
        let sheet = GpuiReleaseDetailsContainer::open(
            &*reads,
            self.parts.images.clone(),
            release,
            parts,
            &self.parts.unanswered,
            window,
            cx,
        );
        self.keep_sheet(sheet, cx);
    }

    /// The release's pictures in the lightbox, on its cover's own entry.
    fn open_pictures(&mut self, release: String, window: &mut Window, cx: &mut Context<Self>) {
        let actions = &self.parts.actions;
        let library = self.parts.library.clone();
        let open = Rc::new(move |request| library.release_gallery(request));
        let owner = CoverGalleryOwner::Release { id: release.clone(), open };
        let (refresh, strings) = (self.parts.refresh_covers.clone(), actions.strings().clone());
        let (unanswered, on_cancel_error) =
            (self.parts.unanswered.clone(), self.parts.on_cancel_error.clone());
        let covers = cx.new(|cx| {
            CoverGalleryState::new(
                owner,
                None,
                move || refresh(release.clone()),
                strings,
                unanswered,
                move |error| on_cancel_error(error),
                cx,
            )
        });
        let follows = cx.observe_in(&covers, window, Self::report_lookup_failure);
        let reporter = self.parts.library.reporter().clone();
        let parts = CoverLightboxParts::new(
            self.parts.images.clone(),
            actions.strings().clone(),
            actions.theme().clone(),
            self.parts.text_reader.clone(),
            Rc::new(move |bug: &str| {
                report_bug(reporter.as_ref(), "show a release's pictures", bug, bug);
            }),
        );
        let gallery = covers.clone();
        let show: ShowPicture = Rc::new(move |key, cx| {
            gallery.update(cx, |covers, cx| covers.focus(key, cx));
        });
        let dismiss = Self::action(cx.weak_entity(), Self::close_pictures);
        let stack = actions.stack().clone();
        let sheet =
            GpuiCoverLightbox::<I>::open(&stack, parts, covers.clone(), show, dismiss, window, cx);
        let opened_failed = covers.read(cx).read_failure().is_some();
        self.pictures = Some(Pictures { sheet, covers, reported: None, _follows: follows });
        // A read that could not be opened failed before the lightbox could hear of it.
        if opened_failed {
            self.close_pictures(window, cx);
        }
    }

    /// Say on the app's alert why the catalogs' lookup failed, once.
    fn report_lookup_failure(
        &mut self,
        covers: Entity<CoverGalleryState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let failure = covers.read(cx).failure().cloned();
        let Some(pictures) = &mut self.pictures else { return };
        if pictures.reported == failure {
            return;
        }
        pictures.reported = failure.clone();
        if let Some(failure) = failure {
            self.show_failure(failure, window, cx);
        }
    }

    fn show_failure(&self, failure: DisplayError, window: &Window, cx: &mut Context<Self>) {
        let window = window.window_handle().window_id();
        let ui = self.parts.actions.ui();
        ui.update(cx, |ui, cx| ui.show_error(window, failure, None, cx));
    }

    /// Close the lightbox. One that closes because the gallery's read failed says why on the
    /// app's alert.
    fn close_pictures(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pictures) = self.pictures.take() else { return };
        if let Some(failure) = pictures.covers.read(cx).read_failure().cloned() {
            self.show_failure(failure, window, cx);
        }
        let stack = self.parts.actions.stack().clone();
        stack.update(cx, |stack, cx| stack.withdraw(pictures.sheet, window, cx));
    }

    fn edit(&mut self, release: EditedRelease, window: &mut Window, cx: &mut Context<Self>) {
        self.edit = Some((self.parts.edit)(release, window, cx));
    }

    fn menu(&self, head: &Head, cx: &mut Context<Self>) -> GpuiAlbumMenu {
        let page = cx.weak_entity();
        let release = head.release.id.clone();
        let title = head.head.album.title.clone();
        let strings = self.parts.actions.strings().read(cx);
        let name = head.release.name.text(strings);
        let act =
            |act: fn(&mut Self, &mut Window, &mut Context<Self>)| Self::action(page.clone(), act);
        let on_release = |act: fn(&mut Self, String, &mut Window, &mut Context<Self>)| {
            let release = release.clone();
            Self::action(page.clone(), move |page, window, cx| {
                act(page, release.clone(), window, cx)
            })
        };
        let targets = {
            let release = release.clone();
            move || StorageActionTargets::Release {
                release_id: release.clone(),
                title: title.clone(),
            }
        };
        let rate = page.clone();
        let hearted = page.clone();
        GpuiAlbumMenu {
            offers_set_as_primary: head.choices.shown_release_can_become_primary,
            rating: self.shown_rating(&head.head.rating, cx),
            rate: Rc::new(move |stars, window, cx| {
                drop(rate.update(cx, |page, cx| page.rate(stars, window, cx)));
            }),
            set_hearted: Rc::new(move |chosen, window, cx| {
                drop(hearted.update(cx, |page, cx| page.set_hearted(chosen, window, cx)));
            }),
            shuffle: on_release(|page, release, window, cx| {
                page.play(&release, true, window, cx);
            }),
            play_next: act(Self::play_next),
            add_to_queue: act(Self::add_to_queue),
            edit: {
                let (release, album) = (release.clone(), self.album_id.clone());
                Self::action(page.clone(), move |page, window, cx| {
                    let release = EditedRelease {
                        release_id: release.clone(),
                        name: name.clone(),
                        album_id: album.clone(),
                    };
                    page.edit(release, window, cx);
                })
            },
            manage_storage: {
                let (release, title) = (release.clone(), head.head.album.title.clone());
                Self::action(page.clone(), move |page, window, cx| {
                    page.manage_storage(release.clone(), title.clone(), window, cx);
                })
            },
            export: {
                let targets = targets.clone();
                Self::action(page.clone(), move |page, window, cx| {
                    page.parts.files.export(targets(), window, cx);
                })
            },
            save_as: Self::action(page.clone(), move |page, window, cx| {
                page.parts.files.save_as(targets(), window, cx);
            }),
            set_as_primary: on_release(|page, release, window, cx| {
                page.set_as_primary(&release, window, cx);
            }),
            delete_release: on_release(|page, release, window, cx| {
                page.ask_to_delete(Deleted::Release(release), window, cx);
            }),
            delete_album: act(|page, window, cx| {
                page.ask_to_delete(Deleted::Album, window, cx);
            }),
        }
    }

    fn panel(
        &self,
        shown: Head,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let actions = &self.parts.actions;
        let (strings, stack) = (actions.strings().clone(), actions.stack().clone());
        let ui = actions.ui().clone();
        let open_artist: OpenLink = Rc::new(move |link, _, cx| {
            ui.update(cx, |ui, cx| ui.open_link(link, cx));
        });
        let menu = self.menu(&shown, cx);
        let page = cx.weak_entity();
        let release = shown.release.id.clone();
        let select_release = {
            let (page, primary) = (page.clone(), shown.head.album.primary_release_id.clone());
            Rc::new(move |release, _: &mut Window, cx: &mut App| {
                drop(page.update(cx, |page, cx| page.select_release(release, &primary, cx)));
            })
        };
        let play = {
            let release = release.clone();
            Self::action(page.clone(), move |page, window, cx| {
                page.play(&release, false, window, cx);
            })
        };
        let show_details = {
            let release = release.clone();
            Self::action(page.clone(), move |page, window, cx| {
                page.show_details(release.clone(), window, cx);
            })
        };
        let open_pictures = Self::action(page.clone(), move |page, window, cx| {
            page.open_pictures(release.clone(), window, cx);
        });
        let close = Self::action(page, Self::close_page);

        let head_detail = self.parts.config.read(cx).album_head_detail;
        let album = &shown.head.album;
        let header = GpuiAlbumHeader {
            title: &album.title,
            artists: &album.artist_line,
            year: album.year,
            open_artist,
            under: HeaderUnder::Page(Box::new(AlbumPageActions {
                release: &shown.release,
                choices: &shown.choices,
                head_detail,
                select_release,
                play,
                show_details,
                menu,
                stack,
            })),
        }
        .element(theme, &strings, window, cx);

        let image = shown.release.cover.clone();
        let source: Option<ImageContent> =
            image.map(|image| BridgeCoverImageSource::Library { image }.into());
        let artwork = Artwork {
            shadow: Some(ArtworkShadow::Panel),
            ..Artwork::square(GpuiAlbumPanel::COVER, theme)
        };
        let images = &self.parts.images;
        let cover = strings.update(cx, |words, cx| {
            let id = "album-panel-cover-art";
            artwork.load(id, source, ImageTurn::Visible, images, words, window, cx)
        });
        GpuiAlbumPanel {
            cover,
            open_pictures,
            header,
            tracks: self.columns.clone().into_any_element(),
            close,
            close_focus: &self.close_focus,
        }
        .element(theme, strings.read(cx), cx)
    }

    /// The failed read in the panel's place, with Retry.
    fn failure(
        &self,
        error: DisplayError,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let actions = &self.parts.actions;
        let retry = Self::action(cx.weak_entity(), |page, _, cx| {
            let reads = page.parts.library.album_page_reads();
            page.reader.update(cx, |reader, cx| reader.retry(&*reads, cx));
        });
        let notice = FailedReadNotice {
            id: "album-panel-read-failure",
            title: None,
            look: NoticeLook::Centered(Default::default()),
            error,
            retry,
        }
        .element(actions.stack(), actions.strings(), theme, window, cx);
        div().w_full().h(GpuiAlbumPanel::COVER).child(notice).into_any_element()
    }
}

impl<H, C, E, R, S, D, I> Render for GpuiAlbumPanelContainer<H, C, E, R, S, D, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    R: ReleaseEditor,
    S: Sync,
    D: Downloads,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.actions.theme().read(cx).theme();
        let state = self.reader.read(cx).state();
        if let Some(detail) = state.answer().flatten() {
            let shown = Head {
                head: detail.head.clone(),
                choices: detail.choices.clone(),
                release: detail.release.clone(),
            };
            return self.panel(shown, theme, window, cx);
        }
        match state.error().cloned() {
            Some(error) => self.failure(error, theme, window, cx),
            None => div().into_any_element(),
        }
    }
}
