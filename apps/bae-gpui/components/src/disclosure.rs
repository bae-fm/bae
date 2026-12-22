use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::{shot_button, Role as ShotRole, Semantics},
    GpuiItem,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    settings_box::{row_content, row_separator},
    BoxRow, GpuiBox,
};

/// A settings group whose caller controls when its children appear.
pub struct GpuiDisclosure {
    pub control: Control,
    pub group_focus: FocusHandle,
    pub label: AnyElement,
    pub expanded: bool,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl GpuiDisclosure {
    pub fn element(
        self,
        strings: &Strings,
        children: impl FnOnce() -> Vec<AnyElement>,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if !self.expanded
            && self.control.enabled
            && self.group_focus.contains_focused(window, cx)
            && !self.control.focus.is_focused(window)
        {
            self.control.focus.focus(window, cx);
        }

        let glyph = if self.expanded {
            "keyboard_arrow_down.svg"
        } else if self.direction.is_rtl() {
            "chevron_left.svg"
        } else {
            "chevron_right.svg"
        };
        let mut item = GpuiItem::new(self.label);
        item.lead = Some(
            symbol(
                glyph,
                GpuiThemeIcon::SMALL.symbol_size(),
                self.theme.color(GpuiThemeColor::TEXT_SECONDARY),
            )
            .into_any_element(),
        );
        let row = row_content().child(item.element(self.theme, self.direction).w_full());
        let action_label = if self.expanded {
            text!(strings, Core, "ui.gpui.disclosure.collapse")
        } else {
            text!(strings, Core, "ui.gpui.disclosure.expand")
        };
        let header = self
            .control
            .element(row, Role::Button, self.theme)
            .aria_expanded(self.expanded)
            .aria_description(action_label.into_owned());
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(self.control.label.to_string());
        semantics.enabled = self.control.enabled;
        semantics.value = Some(if self.expanded { "expanded" } else { "collapsed" }.into());
        let header = shot_button(
            self.control
                .action(header, true, move |window, cx| on_change(!self.expanded, window, cx)),
            semantics,
            &self.control.focus,
            cx,
        );
        let indent = ThemeSpace::GROUP + ThemeSize::LEAD + ThemeSpace::RELATED;
        let mut rows = vec![BoxRow::Control(header)];
        if self.expanded {
            let mut content = div();
            for (index, child) in children().into_iter().enumerate() {
                if index > 0 {
                    content = content.child(row_separator(self.theme, window));
                }
                content = content.child(child);
            }
            let content = content
                .when(self.direction.is_rtl(), |content| content.pr(indent).pl(ThemeSpace::GROUP))
                .when(!self.direction.is_rtl(), |content| content.pl(indent).pr(ThemeSpace::GROUP));
            rows.push(BoxRow::Control(content.into_any_element()));
        }
        GpuiBox { rows, empty: None }
            .element(self.theme, window, cx)
            .track_focus(&self.group_focus)
            .into_any_element()
    }
}
