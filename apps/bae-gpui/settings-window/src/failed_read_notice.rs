use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    error_details_alert, GpuiErrorDetailsText, GpuiNotice, NoticeAction,
    NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, Presentations, WindowAction,
};
use gpui::{AnyElement, App, ElementId, Entity, FocusHandle, SharedString, Window};

/// Why a pane's read failed. *Details* opens the causes, and *Retry* shows when
/// reading again can help.
pub struct FailedReadNotice {
    /// Names the notice among the pane's, and keeps its buttons' focus.
    pub id: &'static str,
    pub error: DisplayError,
    /// Reads again.
    pub retry: WindowAction,
}

impl FailedReadNotice {
    /// The notice, whose *Details* alert opens over `presentations`.
    pub fn element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { id, error, retry } = self;
        let retry_focus = focus(id, "retry-focus", window, cx);
        let details_focus = focus(id, "details-focus", window, cx);
        let line: SharedString = error.line.clone().into();
        let mut notice = GpuiNotice::new(
            id,
            NoticeHeading::Line(line.clone()),
            StatusTone::Danger,
            NoticeLook::Filled(Default::default()),
        );
        notice.action = NoticeAction::retry(
            &error,
            (ElementId::from(id), "retry"),
            &retry_focus,
            strings.read(cx),
            move |window, cx| retry(window, cx),
        );
        // A failure with no causes says all it has in its line.
        if let Some(causes) = GpuiErrorDetailsText::from_failure(&error, &line) {
            let presentations = presentations.clone();
            let strings = strings.clone();
            notice.details = Some(NoticeDetails {
                opening: NoticeOpening::Button,
                focus: details_focus,
                tab_stop: true,
                open: std::rc::Rc::new(move |window, cx| {
                    let request =
                        error_details_alert(causes.clone(), line.clone(), None, strings.read(cx));
                    presentations.update(cx, |presentations, cx| {
                        presentations.open_alert(request, window, cx);
                    });
                }),
            });
        }
        notice.element(theme, strings.read(cx), cx)
    }
}

/// The focus of one of the notice's buttons, kept while the window draws it.
fn focus(id: &'static str, key: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state((ElementId::from(id), key), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}
