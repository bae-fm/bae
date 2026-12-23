//! The place pop-up of a CUE sheet's caption: which of the release's sides and discs the sheet's
//! tracks are on, each named by its heading, or Ignored.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::HeadingText,
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeSheetPlace, BridgeSheetSideChoice,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    GpuiMenuItem, MenuEntry, MenuKind, MenuOpener, MenuPlacement, MenuRequest, Presentations,
};
use gpui::{
    div, App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    StatefulInteractiveElement, Styled, Window,
};

/// Sends the place the person picks.
type Assign = Rc<dyn Fn(BridgeSheetPlace, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GpuiSheetPlaceMenu {
    pub id: ElementId,
    /// The sides and discs the pop-up offers, in order.
    pub choices: Vec<BridgeSheetSideChoice>,
    /// The side or disc the sheet is on; `None` where the sheet is ignored, or an import leaves
    /// its tracks out.
    pub assigned: Option<BridgeSheetSideChoice>,
    pub assign: Assign,
    pub stack: Entity<Presentations>,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiSheetPlaceMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window.use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle());
        let strings = self.strings.read(cx);
        let ignored = text!(strings, Core, "ui.import.sheet.ignored").into_owned();
        let value = match &self.assigned {
            Some(assigned) => assigned.heading.heading_text(strings),
            None => ignored.clone(),
        };
        let help = text!(strings, Core, "ui.import.sheet.place_help").into_owned();
        let label = text!(strings, Localizable, "Side or disc").into_owned();
        let direction = self.stack.read(cx).direction(cx);
        let control = Control::new(self.id, label, focus.read(cx));
        let opener = MenuOpener::of(&control.id, &self.stack, window, cx);
        let expanded = opener.is_open(cx);
        let theme = self.theme;
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let pressed = theme.color(GpuiThemeColor::PRESSED);
        let face = direction
            .row(GpuiThemeTextStyle::STRONG.styled_div(true))
            .items_center()
            .gap(ThemeSpace::INLINE)
            .px(ThemeSpace::COMPACT)
            .py(ThemeSpace::LINE)
            .rounded(ThemeRadius::CHIP)
            .bg(theme.color(GpuiThemeColor::HOVER))
            .text_color(primary)
            .child(shot_text(value.clone(), cx))
            .child(symbol("keyboard_arrow_down.svg", GpuiThemeIcon::BADGE.symbol_size(), primary));
        let view = control
            .element(face, Role::ComboBox, theme)
            .hover(move |style| style.bg(pressed))
            .tooltip(help_tip(help.into(), theme))
            .aria_value(value.clone())
            .aria_expanded(expanded);
        let mut semantics = Semantics::new(ShotRole::Popup, "combobox");
        semantics.label = Some(control.label.to_string());
        semantics.value = Some(value);
        let record = opener.anchor().record();
        let entries = SheetPlaceLines { choices: self.choices, assigned: self.assigned, ignored };
        let assign = self.assign;
        let strings = self.strings;
        let button = control.action(view, false, move |window, cx| {
            let lines = entries.entries(assign.clone(), strings.read(cx));
            opener.open(
                |button, _| MenuRequest {
                    entries: lines,
                    kind: MenuKind::Menu,
                    placement: MenuPlacement::Below(button),
                    highlighted: None,
                },
                window,
                cx,
            );
        });
        div()
            .relative()
            .flex()
            .flex_none()
            .child(shot_button(button.menu(true), semantics, &control.focus, cx))
            .child(record)
    }
}

/// What the pop-up's menu lists.
struct SheetPlaceLines {
    choices: Vec<BridgeSheetSideChoice>,
    assigned: Option<BridgeSheetSideChoice>,
    ignored: String,
}

impl SheetPlaceLines {
    fn entries(&self, assign: Assign, strings: &Strings) -> Vec<MenuEntry> {
        let mut entries: Vec<MenuEntry> = self
            .choices
            .iter()
            .map(|choice| {
                let assign = assign.clone();
                let side = choice.side;
                let item = GpuiMenuItem::new(choice.heading.heading_text(strings), move |w, cx| {
                    assign(BridgeSheetPlace::On { side }, w, cx)
                });
                let on = self.assigned.as_ref().is_some_and(|assigned| assigned.side == side);
                MenuEntry::Item(item.checked(on))
            })
            .collect();
        if !self.choices.is_empty() {
            entries.push(MenuEntry::Divider);
        }
        let item = GpuiMenuItem::new(self.ignored.clone(), move |window, cx| {
            assign(BridgeSheetPlace::Ignored, window, cx)
        });
        entries.push(MenuEntry::Item(item.checked(self.assigned.is_none())));
        entries
    }
}
