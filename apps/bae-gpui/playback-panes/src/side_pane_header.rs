//! The side pane's head: the Mac's `MacSidePaneHeader`.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    WindowAction,
};
use bae_gpui_components::{GpuiCloseButton, GpuiSegmentedControl, Segment};
use bae_gpui_services::ui_store::SidePaneTab;
use gpui::{
    div, AnyElement, App, FocusHandle, IntoElement, ParentElement, SharedString, Styled, Window,
};

/// Shows the tab the person picked.
pub type SelectSidePaneTab = Rc<dyn Fn(SidePaneTab, &mut Window, &mut App)>;

/// The tabs, in the control's order.
const TABS: [SidePaneTab; 3] = [SidePaneTab::Queue, SidePaneTab::Playlists, SidePaneTab::History];

fn id(tab: SidePaneTab) -> &'static str {
    match tab {
        SidePaneTab::Queue => "queue",
        SidePaneTab::Playlists => "playlists",
        SidePaneTab::History => "history",
    }
}

fn title(tab: SidePaneTab, strings: &Strings) -> SharedString {
    match tab {
        SidePaneTab::Queue => text!(strings, Localizable, "Queue").into(),
        SidePaneTab::Playlists => text!(strings, Localizable, "Playlists").into(),
        SidePaneTab::History => text!(strings, Localizable, "History").into(),
    }
}

/// The tabs centred, *Close* at the end, and the shown tab's `lead` at the start.
pub struct GpuiSidePaneHeader<'a> {
    pub tab: SidePaneTab,
    pub lead: Option<AnyElement>,
    pub select: SelectSidePaneTab,
    pub close: WindowAction,
    pub close_focus: &'a FocusHandle,
    pub theme: GpuiTheme,
}

impl GpuiSidePaneHeader<'_> {
    pub fn element(self, strings: &Strings, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self { tab, lead, select, close, close_focus, theme } = self;
        let direction = TextDirection::translated(strings);
        let tabs = GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "side-pane-tabs".into(),
                label: SharedString::default(),
                selected: Some(id(tab).into()),
                enabled: true,
                direction,
                theme,
            },
            segments: TABS
                .iter()
                .map(|&tab| Segment {
                    choice: Choice::new(id(tab), title(tab, strings)),
                    icon: None,
                })
                .collect(),
            fills_width: false,
        }
        .element(
            move |chosen, window, cx| {
                let tab = TABS.into_iter().find(|&tab| id(tab) == chosen.as_ref());
                select(tab.expect("the control gives one of its tabs"), window, cx);
            },
            window,
            cx,
        );
        let close = GpuiCloseButton::element(
            "side-pane-close",
            close_focus,
            theme,
            strings,
            move |window, cx| close(window, cx),
            cx,
        );
        // The sides share what the tabs leave, so the tabs sit in the middle.
        let side = || direction.row(div()).flex_1().min_w_0().items_center();
        direction
            .row(div())
            .flex_none()
            .items_center()
            .px(ThemeSpace::EDGE)
            .pt(ThemeSpace::EDGE)
            .pb(ThemeSpace::GROUP)
            .child(side().children(lead))
            .child(tabs)
            .child(side().justify_end().child(close))
            .into_any_element()
    }
}
