use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius,
        ThemeSize, ThemeSpace,
    },
    BridgeErrorCategory,
};
use bae_gpui_bae_kit_views::shot_elements::{shot_button, shot_overlay, shot_text};
use gpui::{
    div, prelude::FluentBuilder, px, App, ClipboardItem, Context, Div, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Render, Role, Stateful,
    StatefulInteractiveElement, Styled, Window,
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
        self.details_open = open;
        let focus = if open { &self.dismiss_button } else { &self.details_button };
        window.focus(focus, cx);
        cx.notify();
    }

    fn notice(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> Div {
        let strings = self.strings.read(cx);
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let label = text!(strings, Localizable, "Details");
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
            .child(if self.details_open {
                div()
                    .h(ThemeSize::HIT_TARGET)
                    .text_color(theme.accent())
                    .child(shot_text(label.into_owned(), cx))
                    .into_any_element()
            } else {
                shot_button(
                    button("startup-details", label.clone(), Some(&self.details_button), theme, cx)
                        .text_color(theme.accent())
                        .on_click(
                            cx.listener(|view, _, window, cx| view.set_details(true, window, cx)),
                        ),
                    &label,
                    Some(&self.details_button),
                    cx,
                )
            })
    }

    fn details(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> Div {
        let strings = self.strings.read(cx);
        let copy_label = text!(strings, Localizable, "Copy");
        let copy = shot_button(
            button("copy-startup-causes", copy_label.clone(), Some(&self.copy_button), theme, cx)
                .on_click(cx.listener(|view, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(view.causes.clone()));
                })),
            &copy_label,
            Some(&self.copy_button),
            cx,
        );
        let dismiss_label = text!(strings, Localizable, "OK");
        let dismiss = shot_button(
            button(
                "dismiss-startup-details",
                dismiss_label.clone(),
                Some(&self.dismiss_button),
                theme,
                cx,
            )
            .on_click(cx.listener(|view, _, window, cx| view.set_details(false, window, cx))),
            &dismiss_label,
            Some(&self.dismiss_button),
            cx,
        );
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(theme.color(GpuiThemeColor::SCRIM))
            .flex()
            .items_center()
            .justify_center()
            .p(ThemeSpace::EDGE)
            .child(shot_overlay(
                div()
                    .id("startup-details-alert")
                    .when(cfg!(test), |element| {
                        element.debug_selector(|| "startup-details-alert".into())
                    })
                    .role(Role::AlertDialog)
                    .aria_label(self.title(cx))
                    .w_full()
                    .max_w(px(420.))
                    .rounded(ThemeRadius::PANEL)
                    .bg(theme.surfaces().elevated)
                    .p(ThemeSpace::SECTION)
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::GROUP)
                    .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            view.set_details(false, window, cx);
                        }
                    }))
                    .child(
                        self.text_style(GpuiThemeTextStyle::HEADING)
                            .child(shot_text(self.title(cx).into_owned(), cx)),
                    )
                    .child(shot_text(self.category_line(cx), cx))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(ThemeSpace::RELATED)
                            .rounded(ThemeRadius::CONTROL)
                            .bg(theme.color(GpuiThemeColor::INSET_PANEL))
                            .p(ThemeSpace::RELATED)
                            .child(
                                self.text_style(GpuiThemeTextStyle::DETAIL)
                                    .flex_1()
                                    .min_w_0()
                                    .child(shot_text(self.causes.clone(), cx)),
                            )
                            .child(copy),
                    )
                    .child(div().flex().justify_end().child(dismiss)),
                cx,
            ))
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

pub(super) fn button(
    id: &'static str,
    label: Cow<'static, str>,
    focus: Option<&FocusHandle>,
    theme: GpuiTheme,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id(id)
        .when(cfg!(test), |element| element.debug_selector(|| id.into()))
        .flex_none()
        .h(ThemeSize::HIT_TARGET)
        .px(ThemeSpace::RELATED)
        .flex()
        .items_center()
        .rounded(ThemeRadius::CONTROL)
        .border_1()
        .border_color(gpui::transparent_black())
        .when_some(focus, |button, focus| {
            button
                .role(Role::Button)
                .track_focus(focus)
                .cursor_pointer()
                .hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)))
                .focus_visible(|style| style.border_color(theme.accent()))
        })
        .child(shot_text(label.into_owned(), cx))
}
