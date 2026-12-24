//! The About pane: the logo, the version and its revision, and the update
//! check.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
    FloatingLogo, GpuiButton, LogoSlot,
};
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, Global, IntoElement, ParentElement, Render, Styled,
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
    /// Where the pane leaves room for the logo that `logo` draws.
    logo_slot: Rc<LogoSlot>,
    logo: Entity<FloatingLogo>,
    check_focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl GpuiSettingsAbout {
    pub(crate) fn new(parts: SettingsPaneParts, cx: &mut Context<Self>) -> Self {
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        let logo_slot = Rc::new(LogoSlot::default());
        let logo =
            cx.new(|cx| FloatingLogo::new(logo_slot.clone(), false, parts.theme.clone(), cx));
        Self {
            parts,
            logo_slot,
            logo,
            check_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// The logo that floats in the pane, which the window draws over it.
    pub(crate) fn logo(&self) -> Entity<FloatingLogo> {
        self.logo.clone()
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

        self.logo_slot.clear();
        let logo = self.logo_slot.element(px(96.), cx);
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
