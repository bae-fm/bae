//! A release's Details sheet, which follows the release's own live read.

use std::rc::Rc;

use bae_gpui_album_tracks::{
    close_then_open, receive_followed, CloseCredits, CreditsParts, OpenLink, OpenWork,
};
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCoverImageSource, BridgeError, BridgeImageRef, BridgePictureTurn, BridgeReleaseDetails,
};
use bae_gpui_bae_kit_services::{
    AlbumDetailsReads, DetailReader, ImageContent, ImageCore, ImageStore,
};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, EntitySheet, NoticeDetails, Presentations, WindowAction,
};
use bae_gpui_components::{Artwork, GpuiSheet, OpenWebPage, SheetLayout};
use gpui::{
    px, AnyElement, App, AppContext, Context, ElementId, Entity, EventEmitter, FocusHandle,
    IntoElement, Render, SharedString, WeakEntity, Window,
};

use crate::{FailedDetails, GpuiReleaseDetails};

/// The window's parts a Details sheet opens with.
pub struct ReleaseDetailsParts {
    pub credits: CreditsParts,
    /// Opens a catalog's page, or the page with the release's Discogs data.
    pub open_web_page: OpenWebPage,
}

/// A release's Details, which follow the release's read while the sheet is open.
pub struct GpuiReleaseDetailsContainer<H: ImageCore> {
    /// Keeps the read open while the sheet is.
    _reader: DetailReader<BridgeReleaseDetails>,
    answer: Option<Result<BridgeReleaseDetails, DisplayError>>,
    images: ImageStore<H>,
    open_link: OpenLink,
    open_work: OpenWork,
    open_web_page: OpenWebPage,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    done: FocusHandle,
    details_focus: FocusHandle,
    /// Where a failed read's Details opens its causes; the sheet is in this
    /// stack, so it holds the stack weakly.
    stack: WeakEntity<Presentations>,
}

impl<H: ImageCore> EventEmitter<CloseCredits> for GpuiReleaseDetailsContainer<H> {}

impl<H: ImageCore> GpuiReleaseDetailsContainer<H> {
    /// Show the Details of `release` in a sheet over the window, and give the sheet to the
    /// caller, which withdraws it when what it was opened from closes.
    pub fn open(
        reads: &impl AlbumDetailsReads,
        images: ImageStore<H>,
        release: String,
        parts: ReleaseDetailsParts,
        unanswered: &UnansweredCount,
        window: &mut Window,
        cx: &mut App,
    ) -> EntitySheet {
        let ReleaseDetailsParts { credits, open_web_page } = parts;
        let CreditsParts { stack, theme, strings, open_link, open_work, on_cancel_error } = credits;
        let weak_stack = stack.downgrade();
        let sheet = cx.new(|cx: &mut Context<Self>| {
            // A press on a name or a work closes the sheet before it opens the
            // page.
            let (open_link, open_work) = close_then_open(open_link, open_work, cx);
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
                open_web_page,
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
        let closing = presented.clone();
        window
            .subscribe(&sheet, cx, move |_, _: &CloseCredits, window, cx| {
                closing.withdraw(window, cx)
            })
            .detach();
        presented
    }

    fn receive(
        &mut self,
        answer: Result<Option<BridgeReleaseDetails>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        receive_followed(&mut self.answer, answer, &self.strings, cx);
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(CloseCredits);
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
            closes.update_unless_released(cx, |_, cx| cx.emit(CloseCredits));
        });
        let answer = self.answer.as_ref().map(|answer| {
            answer.as_ref().map_err(|error| FailedDetails {
                error,
                causes: NoticeDetails::alert(
                    self.stack.clone(),
                    self.strings.clone(),
                    self.details_focus.clone(),
                    error,
                ),
            })
        });
        let face = GpuiReleaseDetails {
            answer,
            open_link: self.open_link.clone(),
            open_work: self.open_work.clone(),
            open_web_page: self.open_web_page.clone(),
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
            artwork.load(id, source, BridgePictureTurn::Visible, &images, words, window, cx)
        };
        face.element(&mut picture, &strings, window, cx)
    }
}
