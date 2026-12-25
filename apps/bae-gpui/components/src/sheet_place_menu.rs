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
    control::symbol, shot_elements::shown_text, GpuiMenuItem, MenuEntry, Presentations,
};
use gpui::{
    div, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window,
};

use crate::menu_pop_up::GpuiMenuPopUp;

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
    pub enabled: bool,
}

impl RenderOnce for GpuiSheetPlaceMenu {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let ignored = text!(strings, Core, "ui.import.sheet.ignored").into_owned();
        let value: SharedString = match &self.assigned {
            Some(assigned) => assigned.heading.heading_text(strings),
            None => ignored.clone(),
        }
        .into();
        let help = text!(strings, Core, "ui.import.sheet.place_help").into_owned();
        let label = text!(strings, Localizable, "Side or disc").into_owned();
        let direction = self.stack.read(cx).direction(cx);
        let theme = self.theme;
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let face = direction
            .row(GpuiThemeTextStyle::STRONG.styled_div(true))
            .items_center()
            .gap(ThemeSpace::INLINE)
            .px(ThemeSpace::COMPACT)
            .py(ThemeSpace::LINE)
            .rounded(ThemeRadius::CHIP)
            .bg(theme.color(GpuiThemeColor::HOVER))
            .text_color(primary)
            .child(shown_text(value.clone(), cx))
            .child(symbol("keyboard_arrow_down.svg", GpuiThemeIcon::BADGE.symbol_size(), primary));
        let lines = SheetPlaceLines { choices: self.choices, assigned: self.assigned, ignored };
        let (assign, strings) = (self.assign, self.strings);
        let pop_up = GpuiMenuPopUp {
            id: self.id,
            label: label.into(),
            value,
            help: help.into(),
            face,
            lit: theme.color(GpuiThemeColor::PRESSED),
            entries: Rc::new(move |cx| lines.entries(assign.clone(), strings.read(cx))),
            stack: self.stack,
            theme,
            enabled: self.enabled,
        };
        div().flex_none().child(pop_up)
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
