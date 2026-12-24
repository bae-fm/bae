//! The About pane: the logo, the version and its revision, and the update
//! check.

use bae_gpui_bae_kit::{
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
    GpuiButton, Logo,
};
use gpui::{
    div, px, Context, FocusHandle, Global, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

/// What the running build says it is, which the program sets as it starts.
pub struct BuildStamp {
    pub version: &'static str,
    /// The commit the build is of, when the build names it.
    pub revision: Option<&'static str>,
}

impl Global for BuildStamp {}

pub(crate) struct GpuiSettingsAbout {
    parts: SettingsPaneParts,
    check_focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl GpuiSettingsAbout {
    pub(crate) fn new(parts: SettingsPaneParts, cx: &mut Context<Self>) -> Self {
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        Self { parts, check_focus: cx.focus_handle(), _subscriptions: subscriptions }
    }
}

impl Render for GpuiSettingsAbout {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let stamp = cx.global::<BuildStamp>();
        let version = text!(strings, Localizable, "Version %@", stamp.version).into_owned();
        let check = text!(strings, Localizable, "Check for updates…").into_owned();

        let logo = Logo { side: px(96.), bob: true, glow: false, theme }
            .element("settings-about-logo".into(), cx);
        let version = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shot_text(version, cx));
        let revision = stamp.revision.map(|revision| {
            GpuiThemeTextStyle::MONO
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shot_text(revision, cx))
        });
        // The updater is not connected, so the button is off.
        let check = GpuiButton::default().element(
            Control::new("settings-check-for-updates", check, &self.check_focus).enabled(false),
            theme,
            ButtonAction::Press,
            |_, _| (),
            cx,
        );
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .pt(ThemeSpace::PAGE + ThemeSpace::RELATED)
            .child(logo)
            .child(version)
            .children(revision)
            .child(check)
    }
}
