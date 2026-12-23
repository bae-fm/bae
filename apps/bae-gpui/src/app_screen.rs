use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LibraryStateWords, LocalizedFailure, Title},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeLibrary, BridgeLibraryState, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_store::LibraryProgress;
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, AlertButtonRole, ButtonAction, ButtonKind,
    GpuiAlert, GpuiAlertButton, GpuiButton, GpuiErrorDetails, GpuiErrorDetailsText,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use bae_gpui_services::load_error::LoadError;
use gpui::{
    div, AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Styled,
    Window,
};

use crate::{
    app_runtime::LibraryRequest,
    startup_failure::{failure_glyph, StartupFailure},
    RootView,
};

pub(super) enum AppScreen {
    Idle,
    FindingLibraries,
    StartupFailure(Entity<StartupFailure>),
    Progress { view: Entity<bae_gpui_components::GpuiProgressContainer>, _read: LibraryProgress },
    EmptyLibraryList,
    Home,
    Notice(LibraryNotice),
}

pub(super) enum LibraryFailure {
    Discovery(BridgeError),
    Unreadable(BridgeLibrary),
    Removal(BridgeUnfinishedRemoval),
    Locked(BridgeError),
    Open(LoadError),
    Seed { error: BridgeError, cleanup: Option<Box<BridgeError>> },
    Close(BridgeError),
}

impl LibraryFailure {
    fn bridge_error(&self) -> Option<&BridgeError> {
        match self {
            Self::Discovery(error)
            | Self::Seed { error, .. }
            | Self::Close(error)
            | Self::Locked(error) => Some(error),
            Self::Open(failure) => Some(&failure.error),
            Self::Removal(removal) => Some(&removal.error),
            Self::Unreadable(library) => match &library.state {
                BridgeLibraryState::Unreadable { error } => Some(error),
                _ => None,
            },
        }
    }

    pub(super) fn is_silent(&self) -> bool {
        matches!(self.bridge_error(), Some(BridgeError::Cancelled | BridgeError::ShuttingDown))
    }
}

pub(super) struct LibraryNotice {
    failure: LibraryFailure,
    retry: Option<LibraryRequest>,
    details: bool,
}

fn close_title(strings: &Strings) -> Cow<'static, str> {
    text!(strings, Core, "ui.gpui.library_close.title")
}

impl LibraryNotice {
    pub(super) fn new(failure: LibraryFailure, retry: Option<LibraryRequest>) -> Self {
        Self { failure, retry, details: false }
    }

    pub(super) fn locked_library_id(&self) -> Option<&str> {
        match (&self.failure, &self.retry) {
            (LibraryFailure::Locked(_), Some(LibraryRequest::Open(id))) => Some(id),
            _ => None,
        }
    }

    fn set_details<H: LibraryHost>(
        root: &mut RootView<H>,
        visible: bool,
        window: &mut Window,
        cx: &mut Context<RootView<H>>,
    ) {
        if let AppScreen::Notice(notice) = &mut root.screen {
            notice.details = visible;
            let focus = if visible { &root.dismiss_focus } else { &root.details_focus };
            window.focus(focus, cx);
            cx.notify();
        }
    }

    pub(super) fn title<'a>(&'a self, strings: &Strings) -> Cow<'a, str> {
        match &self.failure {
            LibraryFailure::Discovery(_) => {
                text!(strings, Core, "ui.load_error.library_list.title")
            }
            LibraryFailure::Unreadable(library) => library.title(strings),
            LibraryFailure::Removal(_) => text!(strings, Core, "ui.load_error.removal.title"),
            LibraryFailure::Locked(_) => text!(strings, Localizable, "Library locked"),
            LibraryFailure::Open(_) | LibraryFailure::Seed { .. } => {
                text!(strings, Core, "ui.load_error.library_open.title")
            }
            LibraryFailure::Close(_) => close_title(strings),
        }
    }

    fn display(&self, strings: &Strings) -> Option<DisplayError> {
        if let Some(error) = self.failure.bridge_error() {
            return error.display_error(strings);
        }
        let LibraryFailure::Unreadable(library) = &self.failure else { return None };
        library.state_line(strings).map(|reason| DisplayError::new(reason.into_owned()))
    }

    pub(super) fn render<H: LibraryHost>(
        &self,
        view: &RootView<H>,
        theme: GpuiTheme,
        cx: &mut Context<RootView<H>>,
    ) -> AnyElement {
        let strings = view.strings.read(cx);
        let (shown, locked, retry) = match self.display(strings) {
            Some(shown) => (shown, matches!(self.failure, LibraryFailure::Locked(_)), &self.retry),
            None => {
                let error = BridgeError::diagnostic(
                    BridgeErrorCategory::Internal,
                    format!("The library notice {:?} has no explanation", self.title(strings)),
                );
                bae_gpui_bae_kit::diagnostics::report_bug(
                    &view.reporter,
                    "Show the library notice",
                    &error,
                    "The library notice has no explanation",
                );
                (error.display_error(strings).expect("an internal error has a line"), false, &None)
            }
        };
        let title = self.title(strings).into_owned();
        let details_label = text!(strings, Localizable, "Details");
        let retry_label = if locked {
            text!(strings, Localizable, "Try again")
        } else {
            text!(strings, Localizable, "Retry")
        };
        let dismiss_label = text!(strings, Localizable, "OK").into_owned();
        let copy_label = text!(strings, Localizable, "Copy details").into_owned();
        let mut line = shown.line.clone();
        let mut detail =
            GpuiErrorDetailsText::from_failure(&shown, &shown.line).map(|text| GpuiErrorDetails {
                text,
                copy_label: copy_label.clone().into(),
                copy_focus: view.copy_focus.clone(),
            });
        let cleanup = match &self.failure {
            LibraryFailure::Seed { cleanup, .. } => cleanup.as_deref(),
            _ => None,
        };
        if let Some(cleanup) = cleanup.and_then(|error| error.display_error(strings)) {
            let title = close_title(strings);
            let excerpt = cleanup.detail_excerpt();
            let section = format!("{title}\n{}", cleanup.line);
            let (mut full, mut short) = detail
                .map(|details| {
                    (
                        vec![details.text.original().to_owned()],
                        vec![details.text.displayed().to_owned()],
                    )
                })
                .unwrap_or_default();
            full.push(section.clone());
            short.push(section);
            full.extend(cleanup.detail);
            short.extend(excerpt);
            detail = Some(GpuiErrorDetails::new(
                full.join("\n").into(),
                Some(short.join("\n").into()),
                copy_label.into(),
                view.copy_focus.clone(),
            ));
        }
        let mut actions = Vec::new();
        if locked {
            line = text!(strings, Core, "ui.gpui.library_locked.line").into_owned();
            detail = None;
        }
        if detail.is_some() {
            let open =
                cx.listener(|root, _: &(), window, cx| Self::set_details(root, true, window, cx));
            actions.push(
                GpuiButton { kind: ButtonKind::Borderless, ..Default::default() }.element(
                    Control::new("library-details", details_label, &view.details_focus)
                        .enabled(!self.details),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| open(&(), window, cx),
                    cx,
                ),
            );
        }
        if let Some(retry) = retry.clone() {
            let kind = if locked { ButtonKind::Primary } else { ButtonKind::Borderless };
            let request = cx.listener(move |root, _: &(), _, cx| root.request(retry.clone(), cx));
            actions.push(
                GpuiButton { kind, ..Default::default() }.element(
                    Control::new("retry-library", retry_label, &view.retry_focus)
                        .enabled(!self.details),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| request(&(), window, cx),
                    cx,
                ),
            );
        }
        if locked {
            return GpuiStep { title: title.into(), text: Some(line.into()), theme }
                .element(
                    "library-locked-title",
                    [GpuiStepActions::element(actions).into_any_element()],
                    cx,
                )
                .into_any_element();
        }
        let alert = detail.filter(|_| self.details).map(|details| {
            let close =
                cx.listener(|root, _: &(), window, cx| Self::set_details(root, false, window, cx));
            let dismiss = GpuiAlertButton::new(
                Control::new("dismiss-library-details", dismiss_label, &view.dismiss_focus),
                AlertButtonRole::Action,
                move |window, cx| close(&(), window, cx),
            );
            div()
                .absolute()
                .inset_0()
                .on_key_down(cx.listener(|root, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        Self::set_details(root, false, window, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(GpuiAlert {
                    theme,
                    title: title.clone().into(),
                    message: Some(shown.line.into()),
                    details: Some(details),
                    suppression: None,
                    actions: vec![dismiss],
                    bundled_fonts: true,
                    dimmed: true,
                })
        });
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .size_full()
            .p(ThemeSpace::EDGE)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .gap(ThemeSpace::GROUP)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::COMPACT)
                    .child(failure_glyph(theme))
                    .child(
                        GpuiThemeTextStyle::HEADING.styled_div(true).child(shot_text(title, cx)),
                    ),
            )
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(line, cx)),
            )
            .child(GpuiStepActions::element(actions))
            .children(alert)
            .into_any_element()
    }
}
