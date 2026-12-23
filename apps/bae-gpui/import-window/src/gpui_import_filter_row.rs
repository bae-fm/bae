//! The import list's filter row: the filter field, then the controls at its end.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace,
    },
    BridgeNarrowedCount,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
};
use bae_gpui_components::{
    GpuiIconButton, GpuiSearchField, IconButtonLook, SearchEvent, SearchFieldKind,
};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use gpui::{
    div, prelude::FluentBuilder, px, AnyView, App, AppContext, Context, Entity, FocusHandle,
    Focusable, FontFeatures, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    Render, SharedString, Styled, Window,
};

const HEIGHT: Pixels = px(36.);

type FilterEdit = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// The filter field with the narrowed count, then `trailing`. A press anywhere else on the row
/// puts the caret in the field.
pub struct GpuiImportFilterRow {
    field: Entity<GpuiSearchField>,
    /// The count for the filter the field has; `None` while nothing narrows the list, and while
    /// core has not counted under this filter.
    narrowed: Option<BridgeNarrowedCount>,
    trailing: AnyView,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// Takes each text the person types or clears.
    on_edit: FilterEdit,
    clear: FocusHandle,
}

impl GpuiImportFilterRow {
    pub fn new(
        text: String,
        narrowed: Option<BridgeNarrowedCount>,
        trailing: AnyView,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        on_edit: FilterEdit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let words = Self::words(&strings, cx);
        let direction = TextDirection::translated(strings.read(cx));
        let field_theme = theme.clone();
        let field = cx.new(|cx| {
            let options = EditorOptions {
                id: "import-filter".into(),
                label: words.clone(),
                placeholder: words,
                input: InputKind::Text,
            };
            GpuiSearchField::new(
                SearchFieldKind::Inline,
                options,
                text,
                field_theme,
                direction,
                window,
                cx,
            )
        });
        cx.subscribe_in(&field, window, |row, _, event, window, cx| {
            if let SearchEvent::Edited(text) = event {
                (row.on_edit)(text.clone(), window, cx);
            }
        })
        .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |row, strings, cx| {
            let words = Self::words(&strings, cx);
            let direction = TextDirection::translated(strings.read(cx));
            row.field.update(cx, |field, cx| field.set_words(words, direction, cx));
            cx.notify();
        })
        .detach();
        Self { field, narrowed, trailing, theme, strings, on_edit, clear: cx.focus_handle() }
    }

    fn words(strings: &Entity<Strings>, cx: &App) -> SharedString {
        text!(strings.read(cx), Localizable, "Filter").into_owned().into()
    }

    /// Show the filter's stored text and the count core gives for it.
    pub fn show(
        &mut self,
        text: String,
        narrowed: Option<BridgeNarrowedCount>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = self.field.read(cx).editor().clone();
        editor.update(cx, |editor, cx| editor.set_text(text, window, cx));
        if self.narrowed != narrowed {
            self.narrowed = narrowed;
            cx.notify();
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.field.read(cx).editor().clone();
        editor.update(cx, |editor, cx| editor.set_text(String::new(), window, cx));
        // The button leaves with the text, so the caret goes back to the field.
        editor.focus_handle(cx).focus(window, cx);
        (self.on_edit)(String::new(), window, cx);
    }

    fn clear_button(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let label = text!(self.strings.read(cx), Localizable, "Clear filter").into_owned();
        let row = cx.weak_entity();
        GpuiIconButton {
            control: Control::new("import-filter-clear", label, &self.clear),
            icon: "cancel.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Hover { active: false, faint: true },
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| {
                // The press reaches a button that the window still draws.
                row.update(cx, |row, cx| row.clear(window, cx))
                    .expect("a drawn button's row lives");
            },
            cx,
        )
    }
}

impl Render for GpuiImportFilterRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let editor = self.field.read(cx).editor().clone();
        let typed = !editor.read(cx).text().is_empty();
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        // The count keeps its width while its digits change.
        let mut tabular = GpuiThemeTextStyle::DETAIL.font_for(strings.locales().translation());
        tabular.features = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
        let narrowed = self.narrowed.map(|narrowed| {
            text!(
                strings,
                Localizable,
                "%@ of %@",
                strings.integer(narrowed.shown.into()).as_str(),
                strings.integer(narrowed.total.into()).as_str()
            )
            .into_owned()
        });
        let clear = typed.then(|| self.clear_button(theme, cx));
        let focus = editor.focus_handle(cx);
        direction
            .row(div())
            .id("import-filter-row")
            .w_full()
            .h(HEIGHT)
            .flex_none()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::GROUP)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                focus.focus(window, cx);
            })
            .child(div().flex_1().min_w_0().child(self.field.clone()))
            .when_some(narrowed, |row, narrowed| {
                row.child(
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .flex_none()
                        .font(tabular)
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shot_text(SharedString::from(narrowed), cx)),
                )
            })
            .children(clear)
            // The controls at the end keep their own presses.
            .child(
                div()
                    .id("import-filter-trailing")
                    .flex_none()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(self.trailing.clone()),
            )
    }
}
