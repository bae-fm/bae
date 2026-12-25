//! The title bar's Library and Import tabs.

use std::time::Duration;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
    },
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    css_shadow, leaf, line_width, shot_elements, tab_row_keys,
    view_work_counter::ViewWorkCounter,
    MotionSettings,
};
use bae_gpui_services::ui_store::{MainSection, UiStore};
use gpui::{
    div, px, size, Animation, AnimationExt, AnyElement, App, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

/// How long the raised fill takes to move from one tab to the other.
const FILL_FADE: Duration = Duration::from_millis(150);

const ORDER: [MainSection; 2] = [MainSection::Library, MainSection::Importing];

/// The main window's two sections as one tab group, pills in a well with the section showing
/// raised in it. A press shows its section.
pub struct GpuiSectionTabs {
    ui: Entity<UiStore>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: [FocusHandle; 2],
    /// The section the tabs show as chosen.
    section: MainSection,
    /// How many times it has changed, which starts each fade of the fill anew.
    switches: u64,
}

impl GpuiSectionTabs {
    pub fn new(
        ui: Entity<UiStore>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&ui, |tabs, ui, cx| {
            let section = ui.read(cx).active_section();
            if section != tabs.section {
                tabs.section = section;
                tabs.switches += 1;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let section = ui.read(cx).active_section();
        let focus = ORDER.map(|_| cx.focus_handle());
        Self { ui, theme, strings, focus, section, switches: 0 }
    }

    /// `tabs` as a view of their size, which GPUI draws again only when they change.
    pub(crate) fn cached(tabs: &Entity<Self>, window: &Window, cx: &App) -> AnyElement {
        let strings = tabs.read(cx).strings.read(cx);
        let style = GpuiThemeTextStyle::STRONG;
        let font = style.font_for(strings.locales().translation());
        let names = ORDER.iter().fold(px(0.), |width, section| {
            let name = Self::name(*section, strings);
            width + line_width(name, font.clone(), style.size, window) + ThemeSpace::EDGE * 2.
        });
        let line = style.line_height.expect("strong text has a line height");
        let room = size(
            names + ThemeSpace::INLINE * 2.,
            line + ThemeSpace::COMPACT * 2. + ThemeSpace::INLINE * 2.,
        );
        leaf(tabs.clone(), room)
    }

    fn name(section: MainSection, strings: &Strings) -> SharedString {
        match section {
            MainSection::Library => text!(strings, Localizable, "Library"),
            MainSection::Importing => text!(strings, Localizable, "Import"),
        }
        .into_owned()
        .into()
    }

    /// The raised face under a tab's name, which fades in on the section chosen and out on the
    /// one left.
    fn fill(&self, index: usize, theme: GpuiTheme, still: bool) -> Option<AnyElement> {
        let chosen = ORDER[index] == self.section;
        let fades = self.switches > 0 && !still;
        if !chosen && !fades {
            return None;
        }
        let fill = div()
            .absolute()
            .inset_0()
            // Concentric with the well around it.
            .rounded(ThemeRadius::CONTROL - ThemeSpace::INLINE)
            .bg(theme.surfaces().tile)
            .shadow(vec![css_shadow(theme.color(GpuiThemeColor::SHADOW), px(1.), px(1.5), px(0.))]);
        if !fades {
            return Some(fill.into_any_element());
        }
        let name = if chosen { "section-tab-fill-in" } else { "section-tab-fill-out" };
        Some(
            fill.with_animation(
                (name, self.switches),
                Animation::new(FILL_FADE),
                move |fill, delta| fill.opacity(if chosen { delta } else { 1. - delta }),
            )
            .into_any_element(),
        )
    }
}

impl Render for GpuiSectionTabs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let still = MotionSettings::for_window(window, cx).is_fixed() || cx.reduce_motion();
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let style = GpuiThemeTextStyle::STRONG;
        let tabs = ORDER
            .into_iter()
            .zip(&self.focus)
            .enumerate()
            .map(|(index, (section, focus))| {
                let chosen = section == self.section;
                let name = Self::name(section, strings);
                let id = match section {
                    MainSection::Library => "section-tab-library",
                    MainSection::Importing => "section-tab-importing",
                };
                let control = Control::new(id, name.clone(), focus).tab_stop(chosen);
                let pill = style
                    .styled_div(true)
                    .font(style.font_for(strings.locales().translation()))
                    .relative()
                    .px(ThemeSpace::EDGE)
                    .py(ThemeSpace::COMPACT)
                    .rounded(ThemeRadius::CONTROL - ThemeSpace::INLINE)
                    .text_color(theme.color(if chosen {
                        GpuiThemeColor::TEXT_PRIMARY
                    } else {
                        GpuiThemeColor::TEXT_SECONDARY
                    }))
                    .children(self.fill(index, theme, still))
                    .child(div().relative().child(shot_elements::shown_text(name.clone(), cx)));
                let view = control.element(pill, Role::Tab, theme).aria_selected(chosen);
                let mut semantics = shot_elements::Semantics::new(shot_elements::Role::Tab, "Tab");
                semantics.label = Some(name.to_string());
                semantics.selected = Some(chosen);
                let ui = self.ui.clone();
                let pill = control.action(view, OnReturn::PassOn, move |_, cx| {
                    ui.update(cx, |ui, cx| ui.switch_section(section, cx));
                });
                shot_elements::shot_button(pill, semantics, focus, cx)
            })
            .collect::<Vec<_>>();
        let ui = self.ui.clone();
        let list = direction
            .row(div())
            .id("section-tabs")
            .role(Role::TabList)
            .flex_none()
            .p(ThemeSpace::INLINE)
            .rounded(ThemeRadius::CONTROL)
            .bg(theme.surfaces().well)
            .on_key_down(tab_row_keys(
                self.focus.to_vec(),
                direction.is_rtl(),
                move |index, _, cx| {
                    ui.update(cx, |ui, cx| ui.switch_section(ORDER[index], cx));
                },
            ))
            .children(tabs);
        let semantics = shot_elements::Semantics::new(shot_elements::Role::Other, "TabList");
        shot_elements::observed(list, semantics, cx)
    }
}
