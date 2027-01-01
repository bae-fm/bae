//! A release's Storage sheet: its storage band over the table of its files.

use std::rc::Rc;

use bae_gpui_album_tracks::read_failure;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeFile, BridgeReleaseFileColumn, BridgeReleaseFileOrder,
    BridgeReleaseFilesRequest, BridgeReleaseStorageBand,
};
use bae_gpui_bae_kit_services::{
    DetailReader, Downloads, KeyedDetailQuery, ReleaseEditor, ReleaseFilesReader, StorageReads,
    Sync,
};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{
    control::Control, leaf, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind,
    ButtonSize, ButtonTone, EntitySheet, GpuiButton, GpuiDivider, GpuiEyebrow, GpuiNotice,
    NoticeAction, NoticeDetails, NoticeHeading, NoticeLook, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiModalHeader, GpuiSheet, SheetLayout};
use bae_gpui_services::outputs::OutputCalls;
use bae_gpui_storage_cells::StorageChipParts;
use bae_gpui_storage_manager::{StorageActionRunner, StorageActionTargets};
use gpui::{
    div, px, size, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, Render, StyleRefinement, Styled, Subscription, Window,
};

use crate::{GpuiReleaseFileTable, GpuiStorageBand, StorageBandActions};

const WIDTH: Pixels = px(640.);

/// What the Storage sheet reads and draws with.
pub struct AlbumStorageServices {
    reads: StorageReads,
    chips: StorageChipParts,
    presentations: Entity<Presentations>,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

impl AlbumStorageServices {
    /// `chips` has the stores that the band's chip follows, with the window's strings and theme,
    /// `presentations` is the window's stack, which the sheet and its alerts open over, and
    /// `on_cancel_error` takes the failure to end a read that the sheet closed.
    pub fn new(
        reads: StorageReads,
        chips: StorageChipParts,
        presentations: Entity<Presentations>,
        unanswered: UnansweredCount,
        on_cancel_error: Rc<dyn Fn(BridgeError)>,
    ) -> Self {
        Self { reads, chips, presentations, unanswered, on_cancel_error }
    }
}

/// A release's Storage sheet. The band and the table each follow a live read of their own, so a
/// storage action's result shows while the sheet is open. Closing it ends the reads and leaves a
/// started action running.
pub struct GpuiAlbumStorage {
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    band: Entity<SheetBand>,
    files: Entity<SheetFiles>,
    done: FocusHandle,
    sheet: Option<EntitySheet>,
}

impl GpuiAlbumStorage {
    /// Open the sheet of the release `release_id` over the window. `title` is its album's, which
    /// the question before unpinning names it by, and `runner` runs the sheet's actions in this
    /// window. The caller gets the sheet, and withdraws it when what it was opened from closes.
    pub fn open<E, S, D, C>(
        release_id: String,
        title: String,
        runner: StorageActionRunner<E, S, D, C>,
        services: AlbumStorageServices,
        window: &mut Window,
        cx: &mut App,
    ) -> EntitySheet
    where
        E: ReleaseEditor,
        S: Sync,
        D: Downloads,
        C: OutputCalls,
    {
        let AlbumStorageServices { reads, chips, presentations, unanswered, on_cancel_error } =
            services;
        let StorageReads { release_band, release_files, .. } = reads;
        let targets = {
            let release_id = release_id.clone();
            move || StorageActionTargets::Release {
                release_id: release_id.clone(),
                title: title.clone(),
            }
        };
        let actions = StorageBandActions {
            run: Rc::new({
                let (runner, targets) = (runner.clone(), targets.clone());
                move |action, window, cx| runner.run(action, targets(), window, cx)
            }),
            cancel_pin: Rc::new({
                let (runner, release_id) = (runner.clone(), release_id.clone());
                move |window, cx| runner.cancel_pin(release_id.clone(), window, cx)
            }),
            retry_pin: Rc::new({
                let (runner, release_id) = (runner.clone(), release_id.clone());
                move |window, cx| runner.retry_pin(release_id.clone(), window, cx)
            }),
            cancel_upload: Rc::new({
                let (runner, release_id) = (runner.clone(), release_id.clone());
                move |window, cx| {
                    runner.cancel_transitions(vec![release_id.clone()], window, cx);
                }
            }),
            show_original: Rc::new({
                let (runner, release_id) = (runner.clone(), release_id.clone());
                move |file, window, cx| runner.show_original(release_id.clone(), file, window, cx)
            }),
            export: Rc::new({
                let (runner, targets) = (runner.clone(), targets.clone());
                move |window, cx| runner.export(targets(), window, cx)
            }),
            save_as: Rc::new(move |window, cx| runner.save_as(targets(), window, cx)),
        };
        let (theme, strings) = (chips.theme.clone(), chips.strings.clone());
        let band = {
            let release_id = release_id.clone();
            let parts = BandParts { chips, presentations: presentations.clone(), actions };
            let (unanswered, on_cancel_error) = (unanswered.clone(), on_cancel_error.clone());
            cx.new(|cx| {
                SheetBand::new(release_id, parts, release_band, &unanswered, on_cancel_error, cx)
            })
        };
        let files = cx.new(|cx| {
            let reading = FilesReading {
                open: release_files,
                unanswered,
                on_cancel_error,
                presentations: presentations.clone(),
                theme: theme.clone(),
                strings: strings.clone(),
            };
            SheetFiles::new(release_id, reading, cx)
        });
        let sheet =
            cx.new(|cx| Self { theme, strings, band, files, done: cx.focus_handle(), sheet: None });
        let done = sheet.read(cx).done.clone().tab_stop(true);
        let open =
            EntitySheet::open(&presentations, &sheet, done, Self::face, Self::close, window, cx);
        sheet.update(cx, |view, _| view.sheet = Some(open.clone()));
        open
    }

    /// Done and Escape.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = self.sheet.take() {
            sheet.withdraw(window, cx);
        }
    }

    fn face(&self, _: &Entity<Self>, close: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let title = text!(strings, Localizable, "Storage").into_owned();
        let close = close.clone();
        let done =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "storage-done",
                        text!(strings, Localizable, "Done").into_owned(),
                        &self.done,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| close(window, cx),
                    cx,
                );
        let header = GpuiModalHeader {
            title: title.clone().into(),
            subtitle: None,
            large: false,
            actions: vec![done],
            theme,
        };
        let files = AnyView::from(self.files.clone())
            .cached(StyleRefinement::default().w_full().flex_1().min_h_0());
        GpuiSheet {
            width: WIDTH,
            layout: SheetLayout::Fixed { height: px(600.), name: Some(title.into()) },
            content: div()
                .size_full()
                .flex()
                .flex_col()
                .child(header)
                .child(self.band.clone())
                .child(files)
                .into_any_element(),
            footer: None,
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}

/// What the band draws with once its read answers.
struct BandParts {
    chips: StorageChipParts,
    presentations: Entity<Presentations>,
    actions: StorageBandActions,
}

/// The sheet's band as its read last gave it: the release's storage, or a notice of why the
/// read gives nothing to show. Nothing shows until the read first answers.
struct SheetBand {
    release_id: String,
    parts: BandParts,
    band: Option<Entity<GpuiStorageBand>>,
    /// Why the read gives nothing to show: it failed, or the release is not in the library.
    failure: Option<DisplayError>,
    details: FocusHandle,
    _reader: DetailReader<BridgeReleaseStorageBand>,
    _subscriptions: [Subscription; 2],
}

impl SheetBand {
    fn new(
        release_id: String,
        parts: BandParts,
        open: Box<dyn Fn() -> KeyedDetailQuery<String, BridgeReleaseStorageBand>>,
        unanswered: &UnansweredCount,
        on_cancel_error: Rc<dyn Fn(BridgeError)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let appearance = cx.observe(&parts.chips.theme, |_, _, cx| cx.notify());
        let language = cx.observe(&parts.chips.strings, |_, _, cx| cx.notify());
        let mut reader = DetailReader::default();
        let opened = reader.show_with_context(
            release_id.clone(),
            |id| open().start_at(id.clone()),
            unanswered,
            cx,
            |band: &mut Self, _, answer, cx| {
                band.receive(answer, cx);
                Delivery::Changed
            },
            move |error| on_cancel_error(error),
        );
        let mut band = Self {
            release_id,
            parts,
            band: None,
            failure: None,
            details: cx.focus_handle(),
            _reader: reader,
            _subscriptions: [appearance, language],
        };
        if let Err(error) = opened {
            band.receive(Err(error), cx);
        }
        band
    }

    fn receive(
        &mut self,
        answer: Result<Option<BridgeReleaseStorageBand>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(Some(storage)) => {
                self.failure = None;
                match &self.band {
                    Some(band) => band.update(cx, |band, cx| band.show(storage, cx)),
                    None => self.band = Some(self.make_band(storage, cx)),
                }
            }
            Ok(None) => {
                let strings = self.parts.chips.strings.read(cx);
                let line = text!(strings, Localizable, "This release is no longer in the library.");
                self.failure = Some(DisplayError::new(line.into_owned()));
            }
            Err(error) => {
                // A cancelled read has nothing to say.
                let Some(failure) = error.display_error(self.parts.chips.strings.read(cx)) else {
                    return;
                };
                self.failure = Some(failure);
            }
        }
    }

    fn make_band(
        &self,
        storage: BridgeReleaseStorageBand,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiStorageBand> {
        let BandParts { chips, presentations, actions } = &self.parts;
        let (chips, presentations) = (chips.clone(), presentations.clone());
        let (release_id, actions) = (self.release_id.clone(), actions.clone());
        cx.new(|cx| GpuiStorageBand::new(release_id, storage, chips, presentations, actions, cx))
    }
}

impl Render for SheetBand {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let view = div().w_full().flex_none();
        let Some(failure) = &self.failure else {
            // The band is cached at its height, so a change of the files draws neither it nor
            // its chip.
            let band = self.band.clone().map(|band| {
                let height = band.update(cx, |band, cx| band.laid_out_height(WIDTH, window, cx));
                leaf(band, size(WIDTH, height))
            });
            return view.children(band);
        };
        let theme = self.parts.chips.theme.read(cx).theme();
        let strings = self.parts.chips.strings.read(cx);
        let mut notice = GpuiNotice::new(
            "storage-band-error",
            NoticeHeading::Line(failure.line.clone().into()),
            StatusTone::Danger,
            NoticeLook::Filled(Default::default()),
        );
        notice.details = NoticeDetails::alert(
            self.parts.presentations.downgrade(),
            self.parts.chips.strings.clone(),
            self.details.clone(),
            failure,
        );
        view.p(ThemeSpace::EDGE).child(notice.element(theme, strings, cx))
    }
}

/// What the table's read opens with and its failure draws with.
struct FilesReading {
    open: Box<dyn Fn() -> KeyedDetailQuery<BridgeReleaseFilesRequest, Vec<BridgeFile>>>,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    presentations: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

/// The sheet's table of the release's files, as their read last gave them in the table's sort,
/// or a notice of why the read failed.
struct SheetFiles {
    release_id: String,
    reading: FilesReading,
    /// The one read of the files, which moves as the sort changes.
    reader: ReleaseFilesReader,
    table: Entity<GpuiReleaseFileTable>,
    failure: Option<DisplayError>,
    retry: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl SheetFiles {
    fn new(release_id: String, reading: FilesReading, cx: &mut Context<Self>) -> Self {
        let appearance = cx.observe(&reading.theme, |_, _, cx| cx.notify());
        let language = cx.observe(&reading.strings, |_, _, cx| cx.notify());
        let order =
            BridgeReleaseFileOrder { column: BridgeReleaseFileColumn::Name, descending: false };
        let files = cx.weak_entity();
        let table = cx.new(|cx| {
            let read_in = Rc::new(move |order, _: &mut Window, cx: &mut App| {
                // A released sheet has closed.
                files.update_unless_released(cx, |files, cx| files.read(order, cx));
            });
            let (theme, strings) = (reading.theme.clone(), reading.strings.clone());
            GpuiReleaseFileTable::new(order, theme, strings, read_in, cx)
        });
        let mut files = Self {
            release_id,
            reading,
            reader: ReleaseFilesReader::default(),
            table,
            failure: None,
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
            _subscriptions: [appearance, language],
        };
        files.read(order, cx);
        files
    }

    /// Read the files in `order`. The rows stay until the answer arrives.
    fn read(&mut self, order: BridgeReleaseFileOrder, cx: &mut Context<Self>) {
        if self.failure.take().is_some() {
            cx.notify();
        }
        let request = BridgeReleaseFilesRequest { release_id: self.release_id.clone(), order };
        let on_cancel_error = self.reading.on_cancel_error.clone();
        let open = &self.reading.open;
        let opened = self.reader.show_with_context(
            request,
            |request| open().start_at(request.clone()),
            &self.reading.unanswered,
            cx,
            |files: &mut Self, _, answer, cx| {
                files.receive(answer, cx);
                Delivery::Changed
            },
            move |error| on_cancel_error(error),
        );
        if let Err(error) = opened {
            self.receive(Err(error), cx);
            cx.notify();
        }
    }

    /// Open a new read, in the sort the table marks.
    fn retry(&mut self, cx: &mut Context<Self>) {
        drop(self.reader.close());
        let order = self.table.read(cx).order();
        self.read(order, cx);
    }

    fn receive(
        &mut self,
        answer: Result<Option<Vec<BridgeFile>>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(files) => {
                self.failure = None;
                // A release that the library no longer has, which the band says, has no files.
                self.table.update(cx, |table, cx| table.show(files.unwrap_or_default(), cx));
            }
            Err(error) => {
                // A cancelled read has nothing to say.
                let Some(failure) = error.display_error(self.reading.strings.read(cx)) else {
                    return;
                };
                self.failure = Some(failure);
            }
        }
    }

    /// The failed read in the table's place.
    fn failed(&self, failure: &DisplayError, cx: &Context<Self>) -> AnyElement {
        let theme = self.reading.theme.read(cx).theme();
        let strings = self.reading.strings.read(cx);
        let causes = NoticeDetails::alert(
            self.reading.presentations.downgrade(),
            self.reading.strings.clone(),
            self.details.clone(),
            failure,
        );
        let mut notice = read_failure("release-files-error", failure, causes);
        let files = cx.weak_entity();
        notice.action = NoticeAction::retry(
            failure,
            "release-files-retry",
            &self.retry,
            strings,
            move |_, cx| {
                // A released sheet has closed.
                files.update_unless_released(cx, |files, cx| files.retry(cx));
            },
        );
        notice.element(theme, strings, cx)
    }
}

impl Render for SheetFiles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.reading.theme.read(cx).theme();
        let strings = self.reading.strings.read(cx);
        let title = text!(strings, Localizable, "Files").into_owned();
        let body = match &self.failure {
            Some(failure) => self.failed(failure, cx),
            None => self.table.clone().into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(GpuiDivider::horizontal().element(theme, window))
            .child(
                GpuiEyebrow(title.into())
                    .element(theme, cx)
                    .px(ThemeSpace::EDGE)
                    .pt(ThemeSpace::RELATED)
                    .pb(ThemeSpace::INLINE),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}
