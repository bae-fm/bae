//! A release's Details sheet, which follows the release's own live read.

use std::rc::Rc;

use bae_gpui_album_tracks::{OpenLink, OpenWork};
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCoverImageSource, BridgeError, BridgeImageRef, BridgeReleaseDetails, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    AlbumDetailsReads, DetailReader, ImageContent, ImageCore, ImageStore,
};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, EntitySheet, NoticeDetails, Presentations, WindowAction,
};
use bae_gpui_components::{Artwork, GpuiSheet, OpenRecord, SheetLayout};
use gpui::{
    px, AnyElement, App, AppContext, Context, ElementId, Entity, EventEmitter, FocusHandle,
    IntoElement, Render, SharedString, WeakEntity, Window,
};

use crate::GpuiReleaseDetails;

/// The sheet closes: Done or Escape, a press that opened a page, or the release
/// left the library.
struct CloseDetails;

/// The window's parts a Details sheet opens with.
pub struct ReleaseDetailsParts {
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    /// Opens the page of a name in the sheet.
    pub open_link: OpenLink,
    /// Opens the page of a work in the sheet.
    pub open_work: OpenWork,
    /// Opens a catalog's page.
    pub open_record: OpenRecord,
    pub on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

/// A release's Details, which follow the release's read while the sheet is open.
pub struct GpuiReleaseDetailsContainer<H: ImageCore> {
    /// Keeps the read open while the sheet is.
    _reader: DetailReader<BridgeReleaseDetails>,
    answer: Option<Result<BridgeReleaseDetails, DisplayError>>,
    images: ImageStore<H>,
    open_link: OpenLink,
    open_work: OpenWork,
    open_record: OpenRecord,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    done: FocusHandle,
    details_focus: FocusHandle,
    /// Where a failed read's Details opens its causes; the sheet is in this
    /// stack, so it holds the stack weakly.
    stack: WeakEntity<Presentations>,
}

impl<H: ImageCore> EventEmitter<CloseDetails> for GpuiReleaseDetailsContainer<H> {}

impl<H: ImageCore> GpuiReleaseDetailsContainer<H> {
    /// Show the Details of `release` in a sheet over the window.
    pub fn open(
        reads: &impl AlbumDetailsReads,
        images: ImageStore<H>,
        release: String,
        parts: ReleaseDetailsParts,
        unanswered: &UnansweredCount,
        window: &mut Window,
        cx: &mut App,
    ) {
        let ReleaseDetailsParts {
            stack,
            theme,
            strings,
            open_link,
            open_work,
            open_record,
            on_cancel_error,
        } = parts;
        let weak_stack = stack.downgrade();
        let sheet = cx.new(|cx: &mut Context<Self>| {
            // A press on a name or a work closes the sheet before it opens the
            // page.
            let closes = cx.weak_entity();
            let open_link: OpenLink = Rc::new({
                let closes = closes.clone();
                move |link, window, cx| {
                    drop(closes.update(cx, |_, cx| cx.emit(CloseDetails)));
                    open_link(link, window, cx);
                }
            });
            let open_work: OpenWork = Rc::new(move |work, window, cx| {
                drop(closes.update(cx, |_, cx| cx.emit(CloseDetails)));
                open_work(work, window, cx);
            });
            let mut reader = DetailReader::default();
            let opened = reader.show_with_context(
                release,
                |release| reads.release_details(release.clone()),
                unanswered,
                cx,
                |sheet: &mut Self, _, answer, cx| {
                    sheet.receive(answer, cx);
                    Delivery::Changed
                },
                move |error| on_cancel_error(error),
            );
            let mut sheet = Self {
                _reader: reader,
                answer: None,
                images,
                open_link,
                open_work,
                open_record,
                theme,
                strings,
                done: cx.focus_handle().tab_stop(true),
                details_focus: cx.focus_handle(),
                stack: weak_stack,
            };
            if let Err(error) = opened {
                sheet.receive(Err(error), cx);
            }
            sheet
        });
        let done = sheet.read(cx).done.clone();
        let presented =
            EntitySheet::open(&stack, &sheet, done, Self::face, Self::close, window, cx);
        window
            .subscribe(&sheet, cx, move |_, _: &CloseDetails, window, cx| {
                presented.withdraw(window, cx)
            })
            .detach();
    }

    fn receive(
        &mut self,
        answer: Result<Option<BridgeReleaseDetails>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(Some(details)) => self.answer = Some(Ok(details)),
            // The library no longer has the release.
            Ok(None) => return cx.emit(CloseDetails),
            Err(error) => match error.display_error(self.strings.read(cx)) {
                Some(error) => self.answer = Some(Err(error)),
                None => return,
            },
        }
        cx.notify();
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(CloseDetails);
    }

    fn face(&self, sheet: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.strings.read(cx);
        let name = SharedString::from(text!(strings, Localizable, "Details").into_owned());
        let theme: GpuiTheme = self.theme.read(cx).theme();
        GpuiSheet {
            width: px(1100.),
            layout: SheetLayout::Fixed { height: px(820.), name: Some(name) },
            content: sheet.clone().into_any_element(),
            footer: None,
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}

impl<H: ImageCore> Render for GpuiReleaseDetailsContainer<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let closes = cx.weak_entity();
        let done: WindowAction = Rc::new(move |_, cx| {
            // A released sheet has closed already.
            drop(closes.update(cx, |_, cx| cx.emit(CloseDetails)));
        });
        let error_details = match &self.answer {
            Some(Err(error)) => {
                let focus = self.details_focus.clone();
                NoticeDetails::alert(self.stack.clone(), self.strings.clone(), focus, error)
            }
            _ => None,
        };
        let face = GpuiReleaseDetails {
            answer: self.answer.as_ref().map(Result::as_ref),
            error_details,
            open_link: self.open_link.clone(),
            open_work: self.open_work.clone(),
            open_record: self.open_record.clone(),
            done,
            done_focus: &self.done,
            theme,
        };
        let (images, strings) = (self.images.clone(), self.strings.clone());
        let mut picture = move |id: ElementId,
                                image: Option<&BridgeImageRef>,
                                artwork: Artwork,
                                words: &Strings,
                                window: &mut Window,
                                cx: &mut App| {
            let source: Option<ImageContent> =
                image.cloned().map(|image| BridgeCoverImageSource::Library { image }.into());
            artwork.load(id, source, ImageTurn::Visible, &images, words, window, cx)
        };
        face.element(&mut picture, &strings, window, cx)
    }
}
