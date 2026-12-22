use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    diagnostics::{report_locale, report_message},
    fonts::load_bundled_fonts,
    strings::{system_locale_preferences, LocalePreferences, MessageBugs, Strings},
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    CauseChain,
};
use bae_gpui_bae_kit_views::focus::{self, CloseWindow};
use gpui::{
    div, px, size, App, AppContext, ClickEvent, ClipboardItem, Context, FocusHandle, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions,
};

use crate::instance::{Edition, LaunchError};

pub fn show_launch_error(edition: Edition, error: &LaunchError) {
    let preferences = match system_locale_preferences() {
        Ok(preferences) => preferences,
        Err(error) => {
            report_locale(&error);
            LocalePreferences::default()
        }
    };
    let strings = Strings::new(preferences.resolve(), MessageBugs::new(report_message));
    let copy = NoticeCopy::from_error(&strings, error);
    let platform = gpui_platform::current_platform(false);
    if let Err(error) = load_bundled_fonts(platform.text_system().as_ref()) {
        tracing::warn!(%error, "could not load the fonts for the launch notice");
    }
    gpui::Application::with_platform(platform)
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx| {
            cx.set_app_identity(edition.app_id(), edition.name());
            focus::bind_keys(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(480.), px(320.)), cx)),
                app_id: Some(edition.app_id().into()),
                ..WindowOptions::default()
            };
            let opening = cx.open_window(options, move |window, cx| {
                window.set_window_title(&copy.title);
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    LaunchNotice { copy, focus, details_visible: false }
                })
            });
            cx.spawn(async move |cx| {
                if let Err(error) = opening.await {
                    tracing::error!(%error, "could not open the launch notice");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}

struct NoticeCopy {
    title: SharedString,
    recovery: SharedString,
    close: SharedString,
    details: SharedString,
    copy: SharedString,
    cause: Option<SharedString>,
}

impl NoticeCopy {
    fn from_error(strings: &Strings, error: &LaunchError) -> Self {
        let recovery = match error {
            LaunchError::OtherEdition(edition) => {
                text!(strings, Core, "ui.gpui.launch.other_edition", edition.name())
            }
            LaunchError::Handoff(_) | LaunchError::Rejected(_) => {
                text!(strings, Core, "ui.gpui.launch.handoff_failed")
            }
            LaunchError::Uncertain(_) => {
                text!(strings, Core, "ui.gpui.launch.delivery_uncertain")
            }
            LaunchError::Setup(_) => text!(strings, Core, "ui.load_error.startup.line"),
        };
        let cause = match error {
            LaunchError::OtherEdition(_) => None,
            LaunchError::Rejected(reason) => Some(SharedString::from(*reason)),
            LaunchError::Handoff(source)
            | LaunchError::Uncertain(source)
            | LaunchError::Setup(source) => Some(CauseChain(source).to_string().into()),
        };
        Self {
            title: text!(strings, Core, "ui.load_error.startup.title").into_owned().into(),
            recovery: recovery.into_owned().into(),
            close: text!(strings, Localizable, "Close").into_owned().into(),
            details: text!(strings, Localizable, "Details").into_owned().into(),
            copy: text!(strings, Localizable, "Copy").into_owned().into(),
            cause,
        }
    }
}

struct LaunchNotice {
    copy: NoticeCopy,
    focus: FocusHandle,
    details_visible: bool,
}

impl Render for LaunchNotice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = GpuiTheme::resolve(GpuiAppearance::default(), window.appearance());
        let body = GpuiThemeTextStyle::BODY;
        let mut actions = div().flex().items_center().justify_end().gap(ThemeSpace::RELATED);
        let details = self.copy.cause.clone().filter(|_| self.details_visible);
        if let Some(cause) = details.clone() {
            actions =
                actions.child(button("copy", self.copy.copy.clone(), theme, move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(cause.to_string()));
                }));
        } else if self.copy.cause.is_some() {
            actions = actions.child(button(
                "details",
                self.copy.details.clone(),
                theme,
                cx.listener(|view, _, _, cx| {
                    view.details_visible = true;
                    cx.notify();
                }),
            ));
        }
        actions = actions.child(button("close", self.copy.close.clone(), theme, |_, window, _| {
            window.remove_window();
        }));
        focus::window_root(
            div()
                .tab_group()
                .size_full()
                .bg(theme.surfaces().background)
                .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                .font(body.font())
                .text_size(body.size)
                .p(ThemeSpace::EDGE)
                .gap(ThemeSpace::RELATED)
                .flex()
                .flex_col()
                .child(div().font_weight(FontWeight::SEMIBOLD).child(self.copy.title.clone()))
                .child(div().child(self.copy.recovery.clone()))
                .children(details.map(|cause| {
                    div()
                        .id("launch-cause")
                        .min_h_0()
                        .overflow_y_scroll()
                        .bg(theme.color(GpuiThemeColor::INSET_PANEL))
                        .p(ThemeSpace::RELATED)
                        .child(cause)
                }))
                .child(actions),
            &self.focus,
        )
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
    }
}

fn button(
    id: &'static str,
    label: SharedString,
    theme: GpuiTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .role(Role::Button)
        .tab_index(0)
        .bg(theme.surfaces().control)
        .rounded(ThemeRadius::CONTROL)
        .px(ThemeSpace::RELATED)
        .py(ThemeSpace::RELATED)
        .focus_visible(|style| {
            style.border_1().border_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        })
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    #[test]
    fn launch_notice_names_the_edition_and_explains_uncertain_delivery() {
        let locales = LocalePreferences { languages: vec!["pl".into()], numbers: None }.resolve();
        let strings = Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
        let edition = NoticeCopy::from_error(&strings, &LaunchError::OtherEdition(Edition::Baeium));
        assert_eq!(edition.recovery.as_ref(), "Zamknij baeium, a potem ponownie otwórz tę edycję.");
        assert!(edition.cause.is_none());

        let error =
            LaunchError::Uncertain(io::Error::new(io::ErrorKind::TimedOut, "reply timed out"));
        let uncertain = NoticeCopy::from_error(&strings, &error);
        assert_eq!(uncertain.cause.as_deref(), Some("reply timed out"));
        assert_eq!(
            uncertain.recovery.as_ref(),
            "Zanim spróbujesz ponownie, sprawdź, czy działający odtwarzacz otrzymał żądanie."
        );
    }
}
