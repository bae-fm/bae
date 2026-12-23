//! The import list's Found, Imported and Skipped tabs.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius, ThemeSpace},
    BridgeTriageTab, BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_views::{control::Control, shot_elements, StatusChip};
use gpui::{
    div, prelude::FluentBuilder, App, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

const ORDER: [BridgeTriageTab; 3] =
    [BridgeTriageTab::Pending, BridgeTriageTab::Done, BridgeTriageTab::Skipped];

type SelectTab = Rc<dyn Fn(BridgeTriageTab, &mut Window, &mut App)>;

/// The tabs above the candidate list, each named with its count from the list's count, which a
/// filter does not change.
#[derive(IntoElement)]
pub struct GpuiImportTabs {
    /// The tab the list shows.
    pub tab: BridgeTriageTab,
    /// None until the list's count arrives, and each count chip is empty until then.
    pub counts: Option<BridgeTriageTabCounts>,
    pub theme: GpuiTheme,
    pub strings: gpui::Entity<Strings>,
    /// Show the tab the person picks.
    pub on_select: SelectTab,
}

/// What assistive technology calls a tab: its name, then its count once the count has arrived.
pub fn tab_name(tab: BridgeTriageTab, count: Option<u32>, strings: &Strings) -> SharedString {
    let label = tab_label(tab, strings);
    match count {
        Some(count) => {
            let count = strings.integer(count.into());
            text!(strings, Localizable, "%@, %@", label.as_ref(), count.as_str())
                .into_owned()
                .into()
        }
        None => label,
    }
}

fn tab_label(tab: BridgeTriageTab, strings: &Strings) -> SharedString {
    match tab {
        BridgeTriageTab::Pending => text!(strings, Localizable, "Found"),
        BridgeTriageTab::Done => text!(strings, Localizable, "Imported"),
        BridgeTriageTab::Skipped => text!(strings, Localizable, "Skipped"),
    }
    .into_owned()
    .into()
}

fn count_in(tab: BridgeTriageTab, counts: BridgeTriageTabCounts) -> u32 {
    match tab {
        BridgeTriageTab::Pending => counts.pending,
        BridgeTriageTab::Done => counts.done,
        BridgeTriageTab::Skipped => counts.skipped,
    }
}

fn identifier(tab: BridgeTriageTab) -> &'static str {
    match tab {
        BridgeTriageTab::Pending => "import-tab-found",
        BridgeTriageTab::Done => "import-tab-imported",
        BridgeTriageTab::Skipped => "import-tab-skipped",
    }
}

impl RenderOnce for GpuiImportTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { tab: open, counts, theme, strings, on_select } = self;
        let focus = window
            .use_keyed_state("import-tabs-focus", cx, |_, cx| ORDER.map(|_| cx.focus_handle()));
        let stops = focus.read(cx).clone();
        let strings = strings.read(cx);
        let direction = TextDirection::translated(strings);
        let style = GpuiThemeTextStyle::STRONG;
        let tabs = ORDER
            .into_iter()
            .zip(&stops)
            .map(|(tab, focus)| {
                let chosen = tab == open;
                let count = counts.map(|counts| count_in(tab, counts));
                let name = tab_name(tab, count, strings);
                let control = Control::new(identifier(tab), name.clone(), focus).tab_stop(chosen);
                let chip = StatusChip {
                    label: count
                        .map(|count| strings.integer(count.into()))
                        .unwrap_or_default()
                        .into(),
                    tone: if chosen { StatusTone::Accent } else { StatusTone::Neutral },
                    icon: None,
                    solid: false,
                };
                let segment = direction
                    .row(style.styled_div(true))
                    .font(style.font_for(strings.locales().translation()))
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_center()
                    .gap(ThemeSpace::INLINE)
                    .px(ThemeSpace::RELATED)
                    .py(ThemeSpace::COMPACT)
                    .rounded(ThemeRadius::CONTROL)
                    .text_color(if chosen {
                        theme.accent()
                    } else {
                        theme.color(GpuiThemeColor::TEXT_SECONDARY)
                    })
                    .when(chosen, |segment| segment.bg(theme.accent().opacity(ThemeOpacity::TINT)))
                    .child(shot_elements::shot_text(tab_label(tab, strings), cx))
                    .child(chip.element(theme, strings, cx));
                let view = control.element(segment, Role::Tab, theme).aria_selected(chosen);
                let mut semantics = shot_elements::Semantics::new(shot_elements::Role::Tab, "Tab");
                semantics.label = Some(name.to_string());
                semantics.selected = Some(chosen);
                let on_select = on_select.clone();
                let segment =
                    control.action(view, false, move |window, cx| on_select(tab, window, cx));
                shot_elements::shot_button(segment, semantics, focus, cx)
            })
            .collect::<Vec<_>>();
        let rtl = direction.is_rtl();
        let list = direction
            .row(div())
            .id("import-tabs")
            .role(Role::TabList)
            .w_full()
            .gap(ThemeSpace::INLINE)
            .p(ThemeSpace::RELATED)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let step: isize = match event.keystroke.key.as_str() {
                    "left" if rtl => 1,
                    "right" if rtl => -1,
                    "left" => -1,
                    "right" => 1,
                    _ => return,
                };
                let Some(index) = stops.iter().position(|focus| focus.is_focused(window)) else {
                    return;
                };
                let next = (index as isize + step).rem_euclid(ORDER.len() as isize) as usize;
                window.focus(&stops[next], cx);
                on_select(ORDER[next], window, cx);
                cx.stop_propagation();
            })
            .children(tabs);
        let semantics = shot_elements::Semantics::new(shot_elements::Role::Other, "TabList");
        shot_elements::observed(list, semantics, cx)
    }
}
