//! The About pane: the logo, the version and its revision, the update check,
//! and the notice about Discogs' API.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_discogs_api_notice, text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, view_work_counter::ViewWorkCounter, ButtonAction,
    ButtonKind, ButtonSize, ButtonTone, FloatingLogo, GpuiButton, LogoSlot, WindowAction,
};
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Pixels, Render,
    Styled, Subscription, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

/// The widest the notice about Discogs' API runs before it wraps.
const NOTICE_WIDTH: Pixels = px(420.);

/// What the running build says it is.
#[derive(Clone, Copy)]
pub struct BuildStamp {
    pub version: &'static str,
    /// The commit the build is of, when the build names it.
    pub revision: Option<&'static str>,
}

pub(crate) struct GpuiSettingsAbout {
    parts: SettingsPaneParts,
    build: BuildStamp,
    /// Where the pane leaves room for the logo that `logo` draws.
    logo_slot: Rc<LogoSlot>,
    logo: Entity<FloatingLogo>,
    /// Checks for an update, none in a build that has no updates.
    check_for_updates: Option<WindowAction>,
    check_focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl GpuiSettingsAbout {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        build: BuildStamp,
        check_for_updates: Option<WindowAction>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        let logo_slot = Rc::new(LogoSlot::default());
        let logo =
            cx.new(|cx| FloatingLogo::new(logo_slot.clone(), false, parts.theme.clone(), cx));
        Self {
            parts,
            build,
            logo_slot,
            logo,
            check_for_updates,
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
        let version = text!(strings, Localizable, "Version %@", self.build.version).into_owned();
        let check = text!(strings, Localizable, "Check for updates…").into_owned();

        self.logo_slot.clear();
        let logo = self.logo_slot.element(px(96.), cx);
        let version = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(version, cx));
        let revision = self.build.revision.map(|revision| {
            GpuiThemeTextStyle::MONO
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shown_text(revision, cx))
        });
        let action = self.check_for_updates.clone();
        let check =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("settings-check-for-updates", check, &self.check_focus)
                        .enabled(action.is_some()),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        if let Some(action) = &action {
                            action(window, cx);
                        }
                    },
                    cx,
                );
        let about = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(logo)
            .child(version)
            .children(revision)
            .child(check);
        let notice = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .max_w(NOTICE_WIDTH)
            .text_center()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(bridge_discogs_api_notice(), cx));
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::PAGE)
            .pt(ThemeSpace::PAGE + ThemeSpace::RELATED)
            .child(about)
            .child(notice)
    }
}
