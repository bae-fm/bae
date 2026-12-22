use std::borrow::Cow;

use bae_gpui_bae_kit::{
    app_icon::app_icon,
    bridge_words::{DisplayError, LibraryStateWords, LocalizedFailure, Title},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeLibrary, BridgeLibraryState, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_views::{
    shot_elements::{shot_button, shot_text},
    GpuiAlert, GpuiButton, GpuiErrorDetails,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    app_runtime::LibraryRequest,
    library_open_progress::{LibraryOpenProgress, ProgressRead},
    startup_failure::{button, failure_glyph, StartupFailure},
    RootView,
};

pub(super) enum AppScreen {
    Idle,
    FindingLibraries,
    StartupFailure(Entity<StartupFailure>),
    Progress { view: Entity<LibraryOpenProgress>, _read: ProgressRead },
    EmptyLibraryList,
    Home,
    Notice(LibraryNotice),
}

pub(super) enum LibraryFailure {
    Discovery(BridgeError),
    Unreadable(BridgeLibrary),
    Removal(BridgeUnfinishedRemoval),
    Locked(BridgeError),
    Open(BridgeError),
    Seed { error: BridgeError, cleanup: Option<Box<BridgeError>> },
    Close(BridgeError),
}

impl LibraryFailure {
    fn bridge_error(&self) -> Option<&BridgeError> {
        match self {
            Self::Discovery(error)
            | Self::Open(error)
            | Self::Seed { error, .. }
            | Self::Close(error)
            | Self::Locked(error) => Some(error),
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
                crate::diagnostics::report_app_bug(
                    &view.reporter,
                    "Show the library notice",
                    &error,
                    "The library notice has no explanation",
                );
                (error.display_error(strings).expect("an internal error has a line"), false, &None)
            }
        };
        let excerpt = shown.detail_excerpt();
        let title = self.title(strings).into_owned();
        let details_label = text!(strings, Localizable, "Details");
        let retry_label = if locked {
            text!(strings, Localizable, "Try again")
        } else {
            text!(strings, Localizable, "Retry")
        };
        let dismiss_label = text!(strings, Localizable, "OK").into_owned();
        let copy_label = text!(strings, Localizable, "Copy").into_owned();
        let mut line = shown.line.clone();
        let mut detail = shown.detail.zip(excerpt);
        let cleanup = match &self.failure {
            LibraryFailure::Seed { cleanup, .. } => cleanup.as_deref(),
            _ => None,
        };
        if let Some(cleanup) = cleanup.and_then(|error| error.display_error(strings)) {
            let title = close_title(strings);
            let excerpt = cleanup.detail_excerpt();
            let section = format!("{title}\n{}", cleanup.line);
            let (mut full, mut short) =
                detail.map(|(full, short)| (vec![full], vec![short])).unwrap_or_default();
            full.push(section.clone());
            short.push(section);
            full.extend(cleanup.detail);
            short.extend(excerpt);
            detail = Some((full.join("\n"), short.join("\n")));
        }
        let mut actions = div().flex().items_center().justify_center().gap(ThemeSpace::RELATED);
        if locked {
            line = text!(strings, Core, "ui.gpui.library_locked.line").into_owned();
            detail = None;
        }
        if detail.is_some() {
            let focus = (!self.details).then_some(&view.details_focus);
            actions = actions.child(shot_button(
                button("library-details", details_label.clone(), focus, theme, cx)
                    .debug_selector(|| "library-details".into())
                    .when(!self.details, |button| {
                        button.on_click(cx.listener(|root, _, window, cx| {
                            Self::set_details(root, true, window, cx)
                        }))
                    }),
                &details_label,
                focus,
                cx,
            ));
        }
        if let Some(retry) = retry.clone() {
            let focus = (!self.details).then_some(&view.retry_focus);
            let retry_button = if locked {
                GpuiButton::Primary.element(
                    "retry-library",
                    retry_label.clone().into_owned().into(),
                    &view.retry_focus,
                    theme,
                    cx,
                )
            } else {
                button("retry-library", retry_label.clone(), focus, theme, cx)
                    .debug_selector(|| "retry-library".into())
                    .text_color(theme.accent())
            };
            actions = actions.child(shot_button(
                retry_button.when(!self.details, |button| {
                    button.on_click(
                        cx.listener(move |root, _, _, cx| root.request(retry.clone(), cx)),
                    )
                }),
                &retry_label,
                focus,
                cx,
            ));
        }
        let alert = detail.filter(|_| self.details).map(|(causes, excerpt)| {
            let dismiss = GpuiButton::Primary
                .element(
                    "dismiss-library-details",
                    dismiss_label.clone().into(),
                    &view.dismiss_focus,
                    theme,
                    cx,
                )
                .on_click(
                    cx.listener(|root, _, window, cx| Self::set_details(root, false, window, cx)),
                );
            div()
                .absolute()
                .inset_0()
                .on_key_down(cx.listener(|root, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        Self::set_details(root, false, window, cx);
                    }
                }))
                .child(GpuiAlert {
                    theme,
                    title: title.clone().into(),
                    message: shown.line.into(),
                    icon: app_icon(),
                    details: Some(GpuiErrorDetails {
                        causes: causes.into(),
                        excerpt: Some(excerpt.into()),
                        copy_label: copy_label.into(),
                        copy_focus: view.copy_focus.clone(),
                    }),
                    actions: vec![shot_button(
                        dismiss,
                        &dismiss_label,
                        Some(&view.dismiss_focus),
                        cx,
                    )],
                    bundled_fonts: true,
                    dimmed: true,
                })
        });
        let title_style =
            if locked { GpuiThemeTextStyle::TITLE } else { GpuiThemeTextStyle::HEADING };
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
                    .when(!locked, |title| title.child(failure_glyph(theme)))
                    .child(
                        title_style
                            .styled_div(true)
                            .when(locked, |title| {
                                title.debug_selector(|| "library-locked-title".into())
                            })
                            .child(shot_text(title, cx)),
                    ),
            )
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(line, cx)),
            )
            .child(actions)
            .children(alert)
            .into_any_element()
    }
}
