//! Why something failed, said where its result would show.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
};
use gpui::{AnyElement, App, ElementId, Entity, FocusHandle, SharedString, WeakEntity, Window};

use crate::{
    error_details_opener, focus::kept_focus, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, Presentations, WindowAction,
};

/// Why a read failed, in part of a screen or in place of a view that the failure left with nothing
/// to show. *Details* opens the causes, and *Retry* shows when reading again can help.
pub struct FailedReadNotice {
    /// Names the notice in its window, and keeps its buttons' focus.
    pub id: &'static str,
    pub error: DisplayError,
    /// Reads again.
    pub retry: WindowAction,
}

impl FailedReadNotice {
    /// The notice filled, for part of a screen, whose *Details* alert opens over `presentations`.
    pub fn element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let look = NoticeLook::Filled(Default::default());
        self.drawn(look, presentations, strings, theme, window, cx)
    }

    /// The notice quiet, for part of a view that stays around it, whose *Details* alert opens
    /// over `presentations`.
    pub fn quiet_element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let look = NoticeLook::Quiet(Default::default());
        self.drawn(look, presentations, strings, theme, window, cx)
    }

    /// The notice centred and quiet, for a view that failed whole, whose *Details* alert opens
    /// over `presentations`.
    pub fn centered_element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let look = NoticeLook::Centered(Default::default());
        self.drawn(look, presentations, strings, theme, window, cx)
    }

    fn drawn(
        self,
        look: NoticeLook,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { id, error, retry } = self;
        let retry_focus = kept_focus((ElementId::from(id), "retry-focus"), window, cx);
        let details_focus = kept_focus((ElementId::from(id), "details-focus"), window, cx);
        FailureNotice {
            id,
            title: None,
            error: &error,
            look,
            retry: Some((retry, &retry_focus)),
            details_focus,
        }
        .element(presentations.downgrade(), strings, theme, cx)
    }
}

/// A screen's read of the library that failed, said where its rows would be.
pub struct LibraryReadFailure<'a> {
    /// Names the notice.
    pub id: &'static str,
    pub error: &'a DisplayError,
    /// Reads again, on a screen that can.
    pub retry: Option<(WindowAction, &'a FocusHandle)>,
    pub details_focus: FocusHandle,
}

impl LibraryReadFailure<'_> {
    /// The notice, whose *Details* alert opens over `presentations`.
    pub fn element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let Self { id, error, retry, details_focus } = self;
        let title =
            text!(strings.read(cx), Localizable, "Could not read your library").into_owned();
        FailureNotice {
            id,
            title: Some(title.into()),
            error,
            look: NoticeLook::Centered(Default::default()),
            retry,
            details_focus,
        }
        .element(presentations.downgrade(), strings, theme, cx)
    }
}

/// Why something failed. *Details* opens the causes, and *Retry* shows when the caller can do it
/// again and doing so can help.
pub struct FailureNotice<'a> {
    /// Names the notice.
    pub id: &'static str,
    /// What heads the notice, or none for the failure's own line.
    pub title: Option<SharedString>,
    pub error: &'a DisplayError,
    /// Filled in part of a screen, quiet inside a dialog or a sheet, centred in a view that
    /// failed whole.
    pub look: NoticeLook,
    pub retry: Option<(WindowAction, &'a FocusHandle)>,
    pub details_focus: FocusHandle,
}

impl FailureNotice<'_> {
    /// The notice, whose *Details* alert opens over `presentations`, which a view that the stack
    /// keeps holds weakly.
    pub fn element(
        self,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        self.element_advised(None, presentations, strings, theme, cx)
    }

    /// [`Self::element`] with `advice`, what the failure means for the person, under its title
    /// and in the *Details* alert.
    pub fn element_advised(
        self,
        advice: Option<SharedString>,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        self.drawn(advice, strings.read(cx), presentations, strings, theme, cx)
    }

    /// [`Self::element`] for a caller that draws while it updates `strings`, which cannot be
    /// read then, and hands on `words`, what it updates.
    pub fn element_worded(
        self,
        words: &Strings,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        self.drawn(None, words, presentations, strings, theme, cx)
    }

    /// The notice that [`Self::element_worded`] draws, for a caller that changes its button
    /// before drawing it.
    pub fn notice_worded(
        self,
        words: &Strings,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
    ) -> GpuiNotice {
        self.built(None, words, presentations, strings)
    }

    /// The notice that [`Self::element_advised`] draws, for a caller that changes its tone before
    /// drawing it.
    pub fn notice_advised(
        self,
        advice: SharedString,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
        cx: &App,
    ) -> GpuiNotice {
        self.built(Some(advice), strings.read(cx), presentations, strings)
    }

    fn drawn(
        self,
        advice: Option<SharedString>,
        words: &Strings,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        self.built(advice, words, presentations, strings).element(theme, words, cx)
    }

    fn built(
        self,
        advice: Option<SharedString>,
        words: &Strings,
        presentations: WeakEntity<Presentations>,
        strings: &Entity<Strings>,
    ) -> GpuiNotice {
        let Self { id, title, error, look, retry, details_focus } = self;
        // The words the *Details* alert is headed by.
        let said = title.clone().unwrap_or_else(|| error.line.clone().into());
        let heading = match title {
            Some(title) => {
                NoticeHeading::Titled { title, advice: advice.clone(), listed: Vec::new() }
            }
            None => NoticeHeading::Line(said.clone()),
        };
        let mut notice = GpuiNotice::new(id, heading, StatusTone::Danger, look);
        notice.action = retry.and_then(|(retry, focus)| {
            NoticeAction::retry(
                error,
                (ElementId::from(id), "retry"),
                focus,
                words,
                move |window, cx| retry(window, cx),
            )
        });
        notice.details =
            error_details_opener(error, said, advice, presentations, strings).map(|open| {
                NoticeDetails {
                    opening: NoticeOpening::Button,
                    focus: details_focus,
                    tab_stop: true,
                    open,
                }
            });
        notice
    }
}
