//! What the views of credits share, a track's popover and a release's Details
//! sheet: the window's parts they open with, how a press in them leaves, and
//! how they take the answers of the read they follow.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    theme::GpuiWindowTheme,
    BridgeError,
};
use bae_gpui_bae_kit_views::{GpuiNotice, NoticeDetails, NoticeHeading, NoticeLook, Presentations};
use gpui::{Context, ElementId, Entity, EventEmitter};

use crate::{OpenLink, OpenWork};

/// The view closes: a press opened a page, the person dismissed it, or what it
/// follows left the library.
pub struct CloseCredits;

/// The window's parts a view of credits opens with.
pub struct CreditsParts {
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    /// Opens the page of a name in the view.
    pub open_link: OpenLink,
    /// Opens the page of a work in the view.
    pub open_work: OpenWork,
    pub on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

/// `open_link` and `open_work`, each closing the view before it opens the page.
pub fn close_then_open<V: EventEmitter<CloseCredits>>(
    open_link: OpenLink,
    open_work: OpenWork,
    cx: &Context<V>,
) -> (OpenLink, OpenWork) {
    let closes = cx.weak_entity();
    let open_link: OpenLink = Rc::new({
        let closes = closes.clone();
        move |link, window, cx| {
            closes.update_unless_released(cx, |_, cx| cx.emit(CloseCredits));
            open_link(link, window, cx);
        }
    });
    let open_work: OpenWork = Rc::new(move |work, window, cx| {
        closes.update_unless_released(cx, |_, cx| cx.emit(CloseCredits));
        open_work(work, window, cx);
    });
    (open_link, open_work)
}

/// Take an answer of the read the view follows into `shown`, and close the view
/// when the library no longer has what it follows.
pub fn receive_followed<T, V: EventEmitter<CloseCredits>>(
    shown: &mut Option<Result<T, DisplayError>>,
    answer: Result<Option<T>, BridgeError>,
    strings: &Entity<Strings>,
    cx: &mut Context<V>,
) {
    match answer {
        Ok(Some(value)) => *shown = Some(Ok(value)),
        Ok(None) => return cx.emit(CloseCredits),
        Err(error) => match error.display_error(strings.read(cx)) {
            Some(error) => *shown = Some(Err(error)),
            None => return,
        },
    }
    cx.notify();
}

/// A failed read, as the view shows it in place of its content.
pub fn read_failure(
    id: impl Into<ElementId>,
    error: &DisplayError,
    causes: Option<NoticeDetails>,
) -> GpuiNotice {
    let mut notice = GpuiNotice::new(
        id,
        NoticeHeading::Line(error.line.clone().into()),
        StatusTone::Danger,
        NoticeLook::Centered(Default::default()),
    );
    notice.details = causes;
    notice
}
