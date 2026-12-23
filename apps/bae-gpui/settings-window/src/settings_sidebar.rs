//! The list of panes down the side of the Settings window.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::{control::Control, shot_elements, StatusChip};
use bae_gpui_services::settings_navigation::{SettingsNavigation, SettingsPage};
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, Entity, InteractiveElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

const WIDTH: f32 = 190.;

/// A chip a pane shows beside its title.
pub struct PaneStatus {
    pub page: SettingsPage,
    /// The chip's words.
    pub label: SharedString,
    /// What a screen reader hears for the chip, where its words draw a symbol.
    pub spoken: SharedString,
    pub tone: StatusTone,
}

/// The panes of the Settings window, the chosen one marked. The list is one
/// stop in the keyboard order, and the up and down arrows choose the pane
/// before and after, stopping at the ends.
pub struct GpuiSettingsSidebar {
    pub navigation: Entity<SettingsNavigation>,
    pub statuses: Vec<PaneStatus>,
    pub theme: GpuiTheme,
}

/// The words the sidebar and a pane's heading name `page` by.
pub(crate) fn page_title(page: SettingsPage, strings: &Strings) -> SharedString {
    match page {
        SettingsPage::Appearance => text!(strings, Localizable, "Appearance"),
        SettingsPage::Library => text!(strings, Localizable, "Library"),
        SettingsPage::Playback => text!(strings, Localizable, "Playback"),
        SettingsPage::Transfers => text!(strings, Localizable, "Transfers"),
        SettingsPage::Storage => text!(strings, Localizable, "Storage"),
        SettingsPage::Import => text!(strings, Localizable, "Import"),
        SettingsPage::SaveAs => text!(strings, Localizable, "Save as"),
        SettingsPage::Subsonic => text!(strings, Localizable, "Subsonic"),
        SettingsPage::Automation => text!(strings, Localizable, "Automation"),
        SettingsPage::About => text!(strings, Localizable, "About"),
    }
    .into_owned()
    .into()
}

impl GpuiSettingsSidebar {
    /// The width of the list's card.
    pub(crate) fn width() -> Pixels {
        px(WIDTH)
    }

    pub fn element(
        self,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { navigation, statuses, theme } = self;
        let focus = window.use_keyed_state("settings-panes-focus", cx, |_, cx| {
            SettingsPage::ORDER.map(|_| cx.focus_handle())
        });
        let stops = focus.read(cx).clone();
        let strings = strings.read(cx);
        let direction = TextDirection::translated(strings);
        let selected = navigation.read(cx).selected_page();
        let rows = SettingsPage::ORDER
            .into_iter()
            .zip(&stops)
            .enumerate()
            .map(|(index, (page, focus))| {
                let chosen = page == selected;
                let status = statuses.iter().find(|status| status.page == page);
                let title = page_title(page, strings);
                let name: SharedString = match status {
                    Some(status) => {
                        let spoken = status.spoken.as_ref();
                        text!(strings, Person, "%@, %@", title.as_ref(), spoken).into_owned().into()
                    }
                    None => title.clone(),
                };
                let control =
                    Control::new(("settings-pane", index), name.clone(), focus).tab_stop(chosen);
                let row = direction
                    .row(GpuiThemeTextStyle::BODY.styled_div(true))
                    .font(GpuiThemeTextStyle::BODY.font_for(strings.locales().translation()))
                    .items_center()
                    .justify_between()
                    .gap(ThemeSpace::RELATED)
                    .px(ThemeSpace::RELATED + ThemeSpace::LINE)
                    .py(ThemeSpace::INLINE + ThemeSpace::HAIRLINE)
                    .rounded(ThemeRadius::FIELD)
                    .text_color(theme.color(if chosen {
                        GpuiThemeColor::ON_FILL
                    } else {
                        GpuiThemeColor::TEXT_PRIMARY
                    }))
                    .when(chosen, |row| row.bg(theme.accent_colors().selection))
                    .child(shot_elements::shot_text(title, cx))
                    .children(status.map(|status| {
                        StatusChip {
                            label: status.label.clone(),
                            tone: status.tone,
                            icon: None,
                            solid: chosen,
                        }
                        .element(theme, strings, cx)
                    }));
                let view = control.element(row, Role::Tab, theme).aria_selected(chosen);
                let mut semantics =
                    shot_elements::Semantics::new(shot_elements::Role::Button, "Button");
                semantics.label = Some(name.to_string());
                semantics.selected = Some(chosen);
                let navigation = navigation.clone();
                let row = control.action(view, false, move |_, cx| {
                    navigation.update(cx, |navigation, cx| {
                        navigation.select(page);
                        cx.notify();
                    });
                });
                shot_elements::shot_button(row, semantics, focus, cx)
            })
            .collect::<Vec<_>>();
        let list_name = text!(strings, Localizable, "Settings panes").into_owned();
        let panel = div()
            .id("settings-panes")
            .role(Role::TabList)
            .aria_label(list_name.clone())
            .flex_none()
            .w(px(WIDTH))
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .p(ThemeSpace::RELATED)
            .rounded(ThemeRadius::CARD)
            .bg(theme.surfaces().surface)
            .shadow(vec![BoxShadow {
                color: theme.color(GpuiThemeColor::SHADOW).into(),
                offset: point(px(0.), px(1.)),
                blur_radius: px(4.),
                spread_radius: px(0.),
                inset: false,
            }])
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let step = match event.keystroke.key.as_str() {
                    "up" => -1,
                    "down" => 1,
                    _ => return,
                };
                let page = navigation.update(cx, |navigation, cx| {
                    navigation.step(step);
                    cx.notify();
                    navigation.selected_page()
                });
                let index = SettingsPage::ORDER
                    .iter()
                    .position(|listed| *listed == page)
                    .expect("The sidebar lists the selected Settings page");
                window.focus(&stops[index], cx);
                cx.stop_propagation();
            })
            .children(rows);
        let mut semantics = shot_elements::Semantics::new(shot_elements::Role::Other, "TabList");
        semantics.label = Some(list_name);
        shot_elements::observed(panel, semantics, cx)
    }
}
