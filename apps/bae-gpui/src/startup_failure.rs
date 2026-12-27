use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeErrorCategory,
};
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    WeakEntity, Window,
};

use bae_gpui_bae_kit_views::{
    error_details_opener, GpuiNotice, NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening,
    Presentations, WindowAction,
};

pub(super) struct StartupFailure {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    bundled_fonts: bool,
    category: Option<BridgeErrorCategory>,
    causes: String,
    details_button: FocusHandle,
    /// The window's stack, which shows the details. The window's view keeps the stack and this
    /// screen, so the screen holds the stack weakly.
    presentations: WeakEntity<Presentations>,
}

impl StartupFailure {
    pub(super) fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        bundled_fonts: bool,
        causes: String,
        presentations: WeakEntity<Presentations>,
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
            details_button: cx.focus_handle().tab_stop(true),
            presentations,
        }
    }

    pub(super) fn host_failure(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        category: Option<BridgeErrorCategory>,
        causes: String,
        presentations: WeakEntity<Presentations>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self { category, ..Self::new(strings, theme, true, causes, presentations, cx) }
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

    /// What the notice's Details does: show the causes in an alert under the category's line.
    pub(super) fn details(&self, cx: &App) -> Option<WindowAction> {
        let category = self.category_line(cx);
        let error = DisplayError {
            detail: Some(self.causes.clone()),
            offers_retry: false,
            ..DisplayError::new(category.clone())
        };
        error_details_opener(
            &error,
            self.title(cx).into_owned().into(),
            Some(category.into()),
            self.presentations.clone(),
            &self.strings,
        )
    }

    fn notice(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let details = self.details(cx);
        let strings = self.strings.read(cx);
        let line = if self.secure_storage() {
            text!(strings, Core, "ui.load_error.secure_storage.line")
        } else {
            text!(strings, Core, "ui.load_error.startup.line")
        };
        let heading = NoticeHeading::Titled {
            title: self.title(cx).into(),
            advice: Some(line.into()),
            listed: Vec::new(),
        };
        let mut notice = GpuiNotice::new(
            "startup",
            heading,
            StatusTone::Danger,
            NoticeLook::Centered(Default::default()),
        );
        notice.details = details.map(|open| NoticeDetails {
            opening: NoticeOpening::Button,
            focus: self.details_button.clone(),
            tab_stop: true,
            open,
        });
        notice.bundled_fonts = self.bundled_fonts;
        notice.element(theme, strings, cx)
    }

    fn text_style(&self, style: GpuiThemeTextStyle) -> Div {
        style.styled_div(self.bundled_fonts)
    }
}

impl Render for StartupFailure {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        self.text_style(GpuiThemeTextStyle::BODY)
            .size_full()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.notice(theme, cx))
    }
}
