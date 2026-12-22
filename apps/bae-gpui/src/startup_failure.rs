use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace,
    },
    BridgeErrorCategory,
};
use gpui::{
    div, prelude::FluentBuilder, App, Context, Div, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Styled, Window,
};

use bae_gpui_bae_kit_views::{
    control::Control, focus::ConfirmControl, shot_elements::shot_text, ButtonAction, ButtonKind,
    ButtonSize, GpuiAlert, GpuiButton, GpuiErrorDetails,
};

pub(super) struct StartupFailure {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    bundled_fonts: bool,
    category: Option<BridgeErrorCategory>,
    causes: String,
    details_open: bool,
    details_button: FocusHandle,
    copy_button: FocusHandle,
    dismiss_button: FocusHandle,
}

impl StartupFailure {
    pub(super) fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        bundled_fonts: bool,
        causes: String,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self {
            strings,
            theme,
            bundled_fonts,
            category: None,
            causes,
            details_open: false,
            details_button: cx.focus_handle().tab_stop(true),
            copy_button: cx.focus_handle().tab_stop(true),
            dismiss_button: cx.focus_handle().tab_stop(true),
        }
    }

    pub(super) fn host_failure(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        category: Option<BridgeErrorCategory>,
        causes: String,
        cx: &mut Context<Self>,
    ) -> Self {
        Self { category, ..Self::new(strings, theme, true, causes, cx) }
    }

    fn secure_storage(&self) -> bool {
        matches!(
            self.category,
            Some(BridgeErrorCategory::Keyring | BridgeErrorCategory::KeyringLocked)
        )
    }

    pub(super) fn title(&self, cx: &App) -> Cow<'static, str> {
        let strings = self.strings.read(cx);
        if self.secure_storage() {
            text!(strings, Core, "ui.load_error.secure_storage.title")
        } else {
            text!(strings, Core, "ui.load_error.startup.title")
        }
    }

    pub(super) fn category_line(&self, cx: &App) -> String {
        let strings = self.strings.read(cx);
        match &self.category {
            Some(category) => category.text(strings),
            None => text!(strings, Core, "core.error.category.internal").into_owned(),
        }
    }

    pub(super) fn set_details(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.details_open == open {
            return;
        }
        self.details_open = open;
        let focus = if open { &self.dismiss_button } else { &self.details_button };
        window.focus(focus, cx);
        cx.notify();
    }

    fn notice(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> Div {
        let strings = self.strings.read(cx);
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let label = text!(strings, Localizable, "Details");
        let open = cx.listener(|view, _: &(), window, cx| view.set_details(true, window, cx));
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .text_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::COMPACT)
                    .child(failure_glyph(theme))
                    .child(
                        self.text_style(GpuiThemeTextStyle::HEADING)
                            .child(shot_text(self.title(cx).into_owned(), cx)),
                    ),
            )
            .child(
                div().text_color(secondary).child(shot_text(
                    if self.secure_storage() {
                        text!(strings, Core, "ui.load_error.secure_storage.line")
                    } else {
                        text!(strings, Core, "ui.load_error.startup.line")
                    }
                    .into_owned(),
                    cx,
                )),
            )
            .child(
                GpuiButton { kind: ButtonKind::Borderless, ..Default::default() }.element(
                    Control::new("startup-details", label, &self.details_button)
                        .tab_stop(!self.details_open),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| open(&(), window, cx),
                    cx,
                ),
            )
    }

    fn details(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> Div {
        let strings = self.strings.read(cx);
        let dismiss = cx.listener(|view, _: &(), window, cx| view.set_details(false, window, cx));
        let ok =
            GpuiButton { kind: ButtonKind::Primary, size: ButtonSize::Alert, ..Default::default() }
                .element(
                    Control::new(
                        "dismiss-startup-details",
                        text!(strings, Localizable, "OK"),
                        &self.dismiss_button,
                    ),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| dismiss(&(), window, cx),
                    cx,
                );
        div()
            .absolute()
            .inset_0()
            .on_action(cx.listener(|view, _: &ConfirmControl, window, cx| {
                view.set_details(false, window, cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    view.set_details(false, window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(GpuiAlert {
                theme,
                title: self.title(cx).into(),
                message: self.category_line(cx).into(),
                details: Some(GpuiErrorDetails {
                    causes: self.causes.clone().into(),
                    excerpt: None,
                    copy_label: text!(strings, Localizable, "Copy details").into(),
                    copy_focus: self.copy_button.clone(),
                }),
                actions: vec![ok],
                bundled_fonts: self.bundled_fonts,
                dimmed: true,
            })
    }

    fn text_style(&self, style: GpuiThemeTextStyle) -> Div {
        style.styled_div(self.bundled_fonts)
    }
}

impl Render for StartupFailure {
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        self.text_style(GpuiThemeTextStyle::BODY)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(ThemeSpace::EDGE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.notice(theme, cx))
            .when(self.details_open, |element| element.child(self.details(theme, cx)))
    }
}

pub(super) fn failure_glyph(theme: GpuiTheme) -> Div {
    let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(GpuiThemeIcon::SMALL.circle_symbol_size())
        .rounded_full()
        .border_1()
        .border_color(secondary)
        .text_size(GpuiThemeTextStyle::DETAIL.size)
        .text_color(secondary)
        .child("!")
}
