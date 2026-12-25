use std::{cell::RefCell, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{self, shot_button, shown_text, Semantics},
    GpuiPopover, WindowAction,
};
use bae_gpui_form_fields::{
    AddEntryLabel, BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor,
};
use gpui::{
    canvas, div, list, px, AnyElement, App, Entity, FocusHandle, InteractiveElement, IntoElement,
    ListAlignment, ListSizingBehavior, ListState, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::GpuiSearchSection;

type FoundRow = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;
type RowsInView = Rc<dyn Fn(Range<usize>, &mut App)>;

/// The dropdown for picking several things and adding new ones: the rows of what is picked, the
/// rows the person may pick instead, a Search heading over the search field, what the search found,
/// a line saying what the search could not ask, and an Add row last. The caller shows it in a
/// popover under the control that opens it, `WIDTH` wide, and gives the popover's keys to `query`.
/// The dropdown is no taller than a popover shows: the rows over the search scroll to fit.
pub struct GpuiPickList {
    /// The search field. The caller searches for what the person types in it.
    pub query: Entity<TextEditor>,
    /// The found rows. The caller splices it where rows arrive and leave, so that the rows in view
    /// stay where they are, and resets it for a new search, which then shows from its first row.
    pub found: ListState,
    found_in_view: Rc<RefCell<Range<usize>>>,
    add_focus: FocusHandle,
    on_add: WindowAction,
    _return_key: Subscription,
}

/// What a pick list shows, but for its search field. Each row is one the caller draws.
pub struct PickListContent {
    pub picked: Vec<AnyElement>,
    /// The rows the person may pick instead, with their headings.
    pub suggested: Vec<AnyElement>,
    /// Draws the row at an index of `GpuiPickList::found`. The list asks for those in view.
    pub found_row: FoundRow,
    /// Told which found rows are in view, each time a layout changes them.
    pub found_in_view: RowsInView,
    /// What the search could not ask.
    pub note: Option<SharedString>,
    /// The Add row's words. The row is absent without them.
    pub add: Option<SharedString>,
}

impl GpuiPickList {
    pub const WIDTH: Pixels = px(360.);
    /// The tallest the found rows draw before they scroll.
    pub const FOUND_HEIGHT: Pixels = px(280.);

    /// `on_add` runs on the Add row's click and on Return in the search field. The caller does
    /// nothing while it has nothing to add.
    pub fn new(
        placeholder: SharedString,
        field_label: SharedString,
        on_add: impl Fn(&mut Window, &mut App) + 'static,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let options = EditorOptions {
            id: "pick-list-search".into(),
            label: field_label,
            placeholder,
            input: InputKind::Text,
        };
        let query = BoxedField::editor(options, String::new(), strings, theme, window, cx);
        query.update(cx, |editor, _| editor.set_submit_handler());
        let on_add: WindowAction = Rc::new(on_add);
        let add = on_add.clone();
        let return_key = window.subscribe(&query, cx, move |_, event: &EditorEvent, window, cx| {
            if matches!(event, EditorEvent::Submitted) {
                add(window, cx);
            }
        });
        Self {
            query,
            // The list sizes itself to the rows it has laid out, and it lays out as many as
            // were last in view and this much more: enough to fill it after showing none.
            found: ListState::new(0, ListAlignment::Top, Self::FOUND_HEIGHT),
            found_in_view: Rc::default(),
            add_focus: cx.focus_handle(),
            on_add,
            _return_key: return_key,
        }
    }

    pub fn element(
        &self,
        content: PickListContent,
        strings: &Strings,
        theme: GpuiTheme,
        cx: &App,
    ) -> impl IntoElement {
        let note = content.note.map(|note| {
            GpuiThemeTextStyle::BODY
                .styled_div(true)
                .p(ThemeSpace::RELATED)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(note, cx))
        });
        let add = content.add.map(|words| self.add_row(words, theme, cx));
        // The rows over the search scroll when the dropdown would be taller than its popover
        // shows, so the search and the Add row stay in it.
        let over_search =
            div().id("pick-list-chosen").min_h_0().overflow_y_scroll().child(
                div().flex().flex_col().children(content.picked).children(content.suggested),
            );
        div()
            .w(Self::WIDTH)
            .max_h(GpuiPopover::BODY_HEIGHT)
            .flex()
            .flex_col()
            .p(ThemeSpace::RELATED)
            .child(over_search)
            .child(
                GpuiSearchSection(text!(strings, Localizable, "Search").into_owned().into())
                    .element(theme, cx),
            )
            .child(div().px(ThemeSpace::RELATED).child(self.query.clone()))
            .child(self.found_rows(content.found_row, content.found_in_view))
            .children(note)
            .children(add)
    }

    fn found_rows(&self, mut row: FoundRow, report: RowsInView) -> impl IntoElement {
        let state = self.found.clone();
        // The dropdown's width less its padding.
        let row_width = Self::WIDTH - ThemeSpace::RELATED * 2.;
        let reported = self.found_in_view.clone();
        // Drawn after the list, so it reads where this layout put the rows.
        let in_view = canvas(
            move |_, window, cx| {
                let rows = rows_in_view(&state);
                if !rows.is_empty() && *reported.borrow() != rows {
                    *reported.borrow_mut() = rows.clone();
                    window.defer(cx, move |_, cx| report(rows, cx));
                }
            },
            |_, (), _, _| (),
        )
        .absolute()
        .size_0();
        div()
            .flex_none()
            .w_full()
            .relative()
            .child(
                // The list measures each row with no width to fit, so each row takes the
                // list's: a wrapping row would else count as one line, and be cut off.
                list(self.found.clone(), move |index, window, cx| {
                    div().w(row_width).child(row(index, window, cx)).into_any_element()
                })
                .with_sizing_behavior(ListSizingBehavior::Infer)
                .w_full()
                .max_h(Self::FOUND_HEIGHT),
            )
            .child(in_view)
    }

    fn add_row(&self, words: SharedString, theme: GpuiTheme, cx: &App) -> impl IntoElement {
        let control = Control::new("pick-list-add", words.clone(), &self.add_focus);
        let view = control.element(
            div().child(AddEntryLabel::element(words.clone(), theme, cx)),
            Role::Button,
            theme,
        );
        let on_add = self.on_add.clone();
        let button = control.action(view, OnReturn::PassOn, move |window, cx| on_add(window, cx));
        let mut semantics = Semantics::new(shot_elements::Role::Button, "Button");
        semantics.label = Some(words.to_string());
        div().flex().px(ThemeSpace::RELATED).pt(ThemeSpace::RELATED).child(shot_button(
            button,
            semantics,
            &control.focus,
            cx,
        ))
    }
}

/// The rows any part of which the list shows.
fn rows_in_view(list: &ListState) -> Range<usize> {
    let view = list.viewport_bounds();
    let first = list.logical_scroll_top().item_ix;
    let shown = (first..list.item_count())
        .take_while(|row| {
            list.bounds_for_item(*row).is_some_and(|bounds| bounds.top() < view.bottom())
        })
        .count();
    first..first + shown
}
