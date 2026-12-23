use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayName,
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeSortDirection,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    GpuiMenuItem, MenuEntry, Presentations,
};
use bae_gpui_services::{
    sort_criterion_choices::SortCriterionPill, sort_criterion_representable::SortCriterionField,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, SharedString, Styled, Window,
};

use crate::sort_button::SortButton;

/// What runs on the field the person chose.
pub(crate) type FieldAction<F> = Rc<dyn Fn(F, &mut Window, &mut App)>;
type SetDirection = Rc<dyn Fn(BridgeSortDirection, &mut Window, &mut App)>;
type Remove = Rc<dyn Fn(&mut Window, &mut App)>;

/// One sort criterion as a pill: a field menu that points it at another field, an arrow that
/// flips its direction, and an × that removes it. A field another pill sorts by shows disabled
/// in the menu.
pub struct GpuiSortPill<F: SortCriterionField> {
    pub criterion: SortCriterionPill<F>,
    pub can_remove: bool,
    pub on_set_field: FieldAction<F>,
    pub on_set_direction: SetDirection,
    pub on_remove: Remove,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
}

/// The focus of the button `id`, kept between draws.
pub(crate) fn focus_of(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle()).read(cx).clone()
}

/// What a pill says, read from the strings before its buttons take the window.
struct PillWords<F> {
    name: SharedString,
    /// Every field the pill's menu lists, with its name.
    fields: Vec<(F, SharedString)>,
    change_field: SharedString,
    goes: SharedString,
    flips_to: SharedString,
    remove: SharedString,
}

impl<F: SortCriterionField + DisplayName> PillWords<F> {
    fn new(field: F, direction: BridgeSortDirection, strings: &Strings) -> Self {
        let owned = |words: Cow<'_, str>| SharedString::from(words.into_owned());
        let (goes, flips_to) = match direction {
            BridgeSortDirection::Ascending => (
                text!(strings, Localizable, "Ascending"),
                text!(strings, Localizable, "Sort descending"),
            ),
            BridgeSortDirection::Descending => (
                text!(strings, Localizable, "Descending"),
                text!(strings, Localizable, "Sort ascending"),
            ),
        };
        Self {
            name: owned(field.display_name(strings)),
            fields: F::FIELDS
                .iter()
                .map(|&(choice, _)| (choice, owned(choice.display_name(strings))))
                .collect(),
            change_field: owned(text!(strings, Localizable, "Change sort field")),
            goes: owned(goes),
            flips_to: owned(flips_to),
            remove: owned(text!(strings, Localizable, "Remove sort criterion")),
        }
    }
}

impl<F: SortCriterionField + DisplayName> GpuiSortPill<F> {
    pub fn element(
        self,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { criterion, can_remove, on_set_field, on_set_direction, on_remove, stack, theme } =
            self;
        let SortCriterionPill { field, direction, taken_fields } = criterion;
        let words = PillWords::new(field, direction, strings.read(cx));
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let glyph = |path, icon: GpuiThemeIcon| {
            div().flex().child(symbol(path, icon.symbol_size(), secondary))
        };
        // Each button is told apart by the field its pill sorts by.
        let id =
            |part: &str| ElementId::from(SharedString::from(format!("{part}-{}", field.name())));

        let entries = words
            .fields
            .into_iter()
            .map(|(choice, title)| {
                let choose = on_set_field.clone();
                MenuEntry::Item(
                    GpuiMenuItem::new(title, move |window, cx| choose(choice, window, cx))
                        .checked(choice == field)
                        .enabled(!taken_fields.contains(&choice)),
                )
            })
            .collect();
        let face = GpuiThemeTextStyle::STRONG
            .styled_div(true)
            .flex()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .pr(ThemeSpace::LINE)
            .child(words.name.clone())
            .child(glyph("expand_more.svg", GpuiThemeIcon::BADGE));
        let field_id = id("sort-field");
        let focus = focus_of(&field_id, window, cx);
        let field_menu = SortButton {
            control: Control::new(field_id, words.name, &focus),
            help: words.change_field,
            theme,
        }
        .menu(face, entries, &stack, window, cx);

        let (arrow, flipped) = match direction {
            BridgeSortDirection::Ascending => ("arrow_upward.svg", BridgeSortDirection::Descending),
            BridgeSortDirection::Descending => {
                ("arrow_downward.svg", BridgeSortDirection::Ascending)
            }
        };
        let direction_id = id("sort-direction");
        let focus = focus_of(&direction_id, window, cx);
        let arrow_button = SortButton {
            control: Control::new(direction_id, words.goes, &focus),
            help: words.flips_to,
            theme,
        }
        .press(
            glyph(arrow, GpuiThemeIcon::SMALL),
            move |window, cx| on_set_direction(flipped, window, cx),
            cx,
        );

        let remove = can_remove.then(|| {
            let remove_id = id("sort-remove");
            let focus = focus_of(&remove_id, window, cx);
            SortButton {
                control: Control::new(remove_id, words.remove.clone(), &focus),
                help: words.remove,
                theme,
            }
            .press(
                glyph("close.svg", GpuiThemeIcon::BADGE),
                move |window, cx| on_remove(window, cx),
                cx,
            )
        });

        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .flex_none()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::COMPACT)
            .rounded(ThemeRadius::CONTROL)
            .bg(theme.surfaces().control)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .debug_selector(move || format!("sort-pill-{}", field.name()))
            .child(field_menu)
            .child(arrow_button)
            .when_some(remove, |pill, remove| pill.child(remove))
            .into_any_element()
    }
}
