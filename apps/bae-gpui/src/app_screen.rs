use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LibraryStateWords, LocalizedFailure, Title},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeLibrary, BridgeLibraryState, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::{LibraryClosingSteps, LibraryOpenProgress, LibraryRemovalHost};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, AlertButtonRole, ButtonAction, ButtonKind,
    GpuiAlert, GpuiAlertButton, GpuiButton, GpuiErrorDetails, GpuiErrorDetailsText,
};
use bae_gpui_components::{GpuiProgressContainer, GpuiStep, GpuiStepActions};
use bae_gpui_services::load_error::{LoadError, LoadStep};
use gpui::{
    div, AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Styled,
    Window,
};

use crate::{
    library_lifecycle::LibraryRequest,
    startup_failure::{failure_glyph, StartupFailure},
    RootView,
};

/// What the main window shows: what it waits on, why a library couldn't be listed or opened, or
/// the window's home.
pub(super) enum AppScreen {
    Loading(LoadingWork),
    StartupFailure(Entity<StartupFailure>),
    EmptyLibraryList,
    /// Nothing else is up: the open library when one is open.
    Home,
    KeychainLocked {
        library_id: String,
    },
    Notice(LibraryNotice),
}

/// What the loading screen waits on, which it names while no step of it runs.
pub(super) enum LoadingWork {
    /// Reading which libraries this computer holds, at launch.
    FindingLibraries,
    Opening(ProgressScreen<LibraryOpenProgress>),
    Closing(ProgressScreen<LibraryClosingSteps>),
    /// The library removals follow their own steps.
    FinishingRemovals(Entity<GpuiProgressContainer>),
}

/// The view of a call's steps, and what reads them while the view is shown.
pub(super) struct ProgressScreen<P> {
    pub(super) view: Entity<GpuiProgressContainer>,
    pub(super) _read: P,
}

impl LoadingWork {
    pub(super) fn view(&self) -> Option<&Entity<GpuiProgressContainer>> {
        match self {
            Self::FindingLibraries => None,
            Self::Opening(progress) => Some(&progress.view),
            Self::Closing(progress) => Some(&progress.view),
            Self::FinishingRemovals(view) => Some(view),
        }
    }
}

pub(super) enum LibraryFailure {
    /// A listing or an open that failed. `cleanup` is why closing the handle that the open had
    /// acquired failed as well.
    Load {
        error: LoadError,
        cleanup: Option<BridgeError>,
    },
    Unreadable(BridgeLibrary),
    Removal(BridgeUnfinishedRemoval),
    Close(BridgeError),
}

impl LibraryFailure {
    fn bridge_error(&self) -> Option<&BridgeError> {
        match self {
            Self::Close(error) => Some(error),
            Self::Load { error, .. } => Some(&error.error),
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

    fn set_details<H: LibraryRemovalHost>(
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
            LibraryFailure::Load { error, .. } => match error.step {
                LoadStep::List => text!(strings, Core, "ui.load_error.library_list.title"),
                LoadStep::Open { .. } => text!(strings, Core, "ui.load_error.library_open.title"),
                LoadStep::Reset { .. } => text!(strings, Core, "ui.load_error.device_reset.title"),
            },
            LibraryFailure::Unreadable(library) => library.title(strings),
            LibraryFailure::Removal(_) => text!(strings, Core, "ui.load_error.removal.title"),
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

    pub(super) fn render<H: LibraryRemovalHost>(
        &self,
        view: &RootView<H>,
        theme: GpuiTheme,
        cx: &mut Context<RootView<H>>,
    ) -> AnyElement {
        let strings = view.strings.read(cx);
        let (shown, retry) = match self.display(strings) {
            Some(shown) => (shown, &self.retry),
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
                (error.display_error(strings).expect("an internal error has a line"), &None)
            }
        };
        let title = self.title(strings).into_owned();
        let details_label = text!(strings, Localizable, "Details");
        let retry_label = text!(strings, Localizable, "Retry");
        let dismiss_label = text!(strings, Localizable, "OK").into_owned();
        let copy_label = text!(strings, Localizable, "Copy details").into_owned();
        let line = shown.line.clone();
        let mut detail =
            GpuiErrorDetailsText::from_failure(&shown, &shown.line).map(|text| GpuiErrorDetails {
                text,
                copy_label: copy_label.clone().into(),
                copy_focus: view.copy_focus.clone(),
            });
        let cleanup = match &self.failure {
            LibraryFailure::Load { cleanup, .. } => cleanup.as_ref(),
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
            let request = cx.listener(move |root, _: &(), _, cx| root.request(retry.clone(), cx));
            actions.push(
                GpuiButton { kind: ButtonKind::Borderless, ..Default::default() }.element(
                    Control::new("retry-library", retry_label, &view.retry_focus)
                        .enabled(!self.details),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| request(&(), window, cx),
                    cx,
                ),
            );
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

/// The keychain is locked: the person unlocks the computer and tries the open again.
pub(super) fn keychain_locked<H: LibraryRemovalHost>(
    view: &RootView<H>,
    library_id: &str,
    theme: GpuiTheme,
    cx: &mut Context<RootView<H>>,
) -> AnyElement {
    let strings = view.strings.read(cx);
    let title = text!(strings, Localizable, "Library locked").into_owned();
    let line = text!(strings, Core, "ui.gpui.library_locked.line").into_owned();
    let retry_label = text!(strings, Localizable, "Try again");
    let retry = LibraryRequest::Open(library_id.to_owned());
    let request = cx.listener(move |root, _: &(), _, cx| root.request(retry.clone(), cx));
    let button = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
        Control::new("retry-library", retry_label, &view.retry_focus),
        theme,
        ButtonAction::Press,
        move |window, cx| request(&(), window, cx),
        cx,
    );
    GpuiStep { title: title.into(), text: Some(line.into()), theme }
        .element(
            "library-locked-title",
            [GpuiStepActions::element(vec![button]).into_any_element()],
            cx,
        )
        .into_any_element()
}
