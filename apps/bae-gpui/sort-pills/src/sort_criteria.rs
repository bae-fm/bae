use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayName,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeRadius, ThemeSize, ThemeSpace},
    BridgeSortDirection,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    focus::kept_focus,
    GpuiMenuItem, MenuEntry, Presentations,
};
use bae_gpui_services::{
    sort_criterion_choices::SortCriterionChoices, sort_criterion_representable::SortCriterionField,
};
use gpui::{
    div, AnyElement, App, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled,
    Window,
};

use crate::{
    sort_button::SortButton,
    sort_pill::{FieldAction, GpuiSortPill},
};

type Replace<F> = Rc<dyn Fn(F, F, &mut Window, &mut App)>;
type SetFieldDirection<F> = Rc<dyn Fn(F, BridgeSortDirection, &mut Window, &mut App)>;

/// One library mode's sort criteria as pills, with a + menu that appends an unused field;
/// precedence is the order the pills were added.
pub struct GpuiSortCriteria<F: SortCriterionField> {
    pub choices: SortCriterionChoices<F>,
    pub on_add: FieldAction<F>,
    /// Sorts by the second field where the first one was.
    pub on_replace: Replace<F>,
    pub on_set_direction: SetFieldDirection<F>,
    pub on_remove: FieldAction<F>,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
}

impl<F: SortCriterionField + DisplayName> GpuiSortCriteria<F> {
    pub fn element(
        self,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { choices, on_add, on_replace, on_set_direction, on_remove, stack, theme } = self;
        let can_remove = choices.can_remove();
        let pills: Vec<AnyElement> = choices
            .pills
            .into_iter()
            .map(|criterion| {
                let field = criterion.field;
                let replace = on_replace.clone();
                let set_direction = on_set_direction.clone();
                let remove = on_remove.clone();
                GpuiSortPill {
                    criterion,
                    can_remove,
                    on_set_field: Rc::new(move |with, window, cx| replace(field, with, window, cx)),
                    on_set_direction: Rc::new(move |direction, window, cx| {
                        set_direction(field, direction, window, cx)
                    }),
                    on_remove: Rc::new(move |window, cx| remove(field, window, cx)),
                    stack: stack.clone(),
                    theme,
                }
                .element(strings, window, cx)
            })
            .collect();
        let add = (!choices.available_fields.is_empty()).then(|| {
            let words = strings.read(cx);
            let label =
                SharedString::from(text!(words, Localizable, "Add sort criterion").into_owned());
            let entries = choices
                .available_fields
                .into_iter()
                .map(|field| {
                    let add = on_add.clone();
                    let title = SharedString::from(field.display_name(words).into_owned());
                    MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                        add(field, window, cx)
                    }))
                })
                .collect();
            let face = div()
                .size(ThemeSize::HIT_TARGET)
                .flex()
                .items_center()
                .justify_center()
                .rounded(ThemeRadius::CONTROL)
                .bg(theme.surfaces().control)
                .child(symbol(
                    "add.svg",
                    GpuiThemeIcon::MEDIUM.symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_SECONDARY),
                ));
            let id = ElementId::from("sort-add");
            let focus = kept_focus(id.clone(), window, cx);
            SortButton { control: Control::new(id, label.clone(), &focus), help: label, theme }
                .menu(face, entries, &stack, window, cx)
        });
        div()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .children(pills)
            .children(add)
            .into_any_element()
    }
}
