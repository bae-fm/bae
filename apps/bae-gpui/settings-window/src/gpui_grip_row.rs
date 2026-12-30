//! A settings row the person drags by its grip to another place in its box, or moves with the up
//! and down arrow keys while the grip has the keyboard.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::{self, shown_text, Semantics},
    view_work_counter::ViewWorkCounter,
    GpuiRow, GpuiSwitch,
};
use gpui::{
    div, AccessibleAction, App, AppContext, Context, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

/// How the person asks to move a row from its grip.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowMove {
    /// The up arrow: one place up. The first row stays.
    Up,
    /// The down arrow: one place down. The last row stays.
    Down,
    /// A screen reader's press on the grip: the row's next place, the first after the last.
    Press,
}

/// A row with a grip before its name, a note and a switch.
pub struct GpuiGripRow {
    /// The row's name, which the row and its dragged copy show.
    pub title: SharedString,
    pub note: SharedString,
    /// The grip, whose label says that it moves the row.
    pub grip: Control,
    /// The switch, whose label names the row and what it is in.
    pub switch: Control,
    pub on: bool,
}

impl GpuiGripRow {
    /// The row. A drag of its grip carries `drag`, its grip hands `move_row` what the person asks
    /// of it, and its switch hands `set` the value the person turns it to.
    pub fn row<D: Clone + 'static>(
        self,
        drag: D,
        move_row: impl Fn(RowMove, &mut Window, &mut App) + 'static,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
        theme: GpuiTheme,
        cx: &App,
    ) -> GpuiRow {
        let Self { title, note, grip, switch, on } = self;
        let move_row = Rc::new(move_row);
        let (on_key, on_press) = (move_row.clone(), move_row);
        let focus = grip.focus.clone();
        let (dragged_title, dragged_note) = (title.clone(), note.clone());
        let color = theme.color(GpuiThemeColor::TEXT_TERTIARY);
        let view = grip
            .element(div(), Role::Button, theme)
            .flex()
            // The room round the glyph that a press and the focus ring take, which takes no
            // room in the row.
            .p(ThemeSpace::COMPACT)
            .m(-ThemeSpace::COMPACT)
            .rounded(ThemeRadius::CONTROL)
            .cursor_grab()
            .child(symbol("drag_handle.svg", GpuiThemeIcon::MEDIUM.symbol_size(), color))
            .on_key_down(move |event, window, cx| {
                let step = match event.keystroke.key.as_str() {
                    "up" => RowMove::Up,
                    "down" => RowMove::Down,
                    _ => return,
                };
                if focus.is_focused(window) && !event.keystroke.modifiers.modified() {
                    on_key(step, window, cx);
                    cx.stop_propagation();
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                on_press(RowMove::Press, window, cx)
            })
            .on_drag(drag, move |_, _, _, cx| {
                let (title, note) = (dragged_title.clone(), dragged_note.clone());
                cx.new(|_| DraggedRow { title, note, theme })
            });
        let mut row = GpuiRow::new(title);
        row.note = Some(note.into());
        let mut semantics = Semantics::new(shot_elements::Role::Button, "Button");
        semantics.label = Some(grip.label.to_string());
        row.lead = Some(grip.state(view).observed(semantics, cx));
        row.controls.push(GpuiSwitch { control: switch, on, theme }.on_change(set, cx));
        row
    }
}

/// The picture of a row that follows the pointer while the person drags it.
struct DraggedRow {
    title: SharedString,
    note: SharedString,
    theme: GpuiTheme,
}

impl Render for DraggedRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme;
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .p(ThemeSpace::GROUP)
            .rounded(ThemeRadius::CONTROL)
            .bg(theme.surfaces().surface)
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shown_text(self.title.clone(), cx)),
            )
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(self.note.clone(), cx)),
            )
    }
}
