use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{
        GpuiThemeColor, GpuiThemeIcon, GpuiWindowTheme, ThemeOpacity, ThemeRadius, ThemeSpace,
    },
};
use bae_gpui_bae_kit_views::control::symbol;
use bae_gpui_form_fields::{EditorEvent, EditorOptions, TextEditor};
use gpui::{
    div, prelude::FluentBuilder, px, AppContext, Context, Entity, Focusable, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, SharedString, Styled, Subscription, Window,
};

/// The size a search field takes where it has the room.
pub(crate) const SEARCH_WIDTH: Pixels = px(300.);
pub(crate) const SEARCH_HEIGHT: Pixels = px(28.);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchFieldKind {
    Search,
    Filter,
    Inline,
}

pub struct GpuiSearchField {
    editor: Entity<TextEditor>,
    kind: SearchFieldKind,
    theme: Entity<GpuiWindowTheme>,
    direction: TextDirection,
    _observe: Subscription,
    _events: Subscription,
}

impl GpuiSearchField {
    pub fn new(
        kind: SearchFieldKind,
        options: EditorOptions,
        text: String,
        theme: Entity<GpuiWindowTheme>,
        direction: TextDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor_theme = theme.clone();
        let editor = cx.new(|cx| {
            let mut editor = TextEditor::new(options, text, editor_theme, window, cx);
            editor.set_escape_handler();
            editor.set_search(if kind == SearchFieldKind::Filter {
                GpuiThemeColor::TEXT_SECONDARY
            } else {
                GpuiThemeColor::TEXT_PRIMARY
            });
            editor
        });
        let observe = cx.observe(&editor, |_, _, cx| cx.notify());
        let events = cx.subscribe_in(&editor, window, |_, editor, event, _, cx| match event {
            EditorEvent::Edited { .. } => {
                cx.emit(SearchEvent::Edited(editor.read(cx).text().to_owned()))
            }
            EditorEvent::Escaped => cx.emit(SearchEvent::Escaped),
            EditorEvent::Submitted | EditorEvent::Blurred => {}
        });
        Self { editor, kind, theme, direction, _observe: observe, _events: events }
    }

    pub fn editor(&self) -> &Entity<TextEditor> {
        &self.editor
    }

    /// Take the field's name, shown while it is empty, and its reading direction, as the
    /// language changes.
    pub fn set_words(
        &mut self,
        words: SharedString,
        direction: TextDirection,
        cx: &mut Context<Self>,
    ) {
        self.direction = direction;
        self.editor.update(cx, |editor, cx| editor.set_words(words.clone(), words, cx));
        cx.notify();
    }
}

pub enum SearchEvent {
    Edited(String),
    Escaped,
}

impl gpui::EventEmitter<SearchEvent> for GpuiSearchField {}

impl Render for GpuiSearchField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let editor = self.editor.read(cx);
        let focus = editor.focus_handle(cx);
        let opacity = if editor.enabled() { 1. } else { ThemeOpacity::OFF };
        let is_search = self.kind == SearchFieldKind::Search;
        let is_filter = self.kind == SearchFieldKind::Filter;
        let icon_size = if is_search { GpuiThemeIcon::MEDIUM } else { GpuiThemeIcon::SMALL };
        let icon = symbol(
            "search.svg",
            icon_size.symbol_size(),
            theme.color(if is_filter {
                GpuiThemeColor::TEXT_SECONDARY
            } else {
                GpuiThemeColor::TEXT_TERTIARY
            }),
        )
        .opacity(opacity);
        self.direction
            .row(div())
            .items_center()
            .min_w_0()
            .gap(if is_filter { ThemeSpace::COMPACT } else { ThemeSpace::RELATED })
            .when(is_search, |view| {
                view.w_full()
                    .max_w(SEARCH_WIDTH)
                    .h(SEARCH_HEIGHT)
                    .rounded_full()
                    .bg(theme.surfaces().well)
                    .border_1()
                    .border_color(if focus.is_focused(window) {
                        theme.accent()
                    } else {
                        gpui::rgba(0)
                    })
                    .px(ThemeSpace::GROUP - px(1.))
            })
            .when(is_filter, |view| {
                view.w(px(160.))
                    .h(px(24.))
                    .rounded(ThemeRadius::ARTWORK)
                    .bg(theme.surfaces().field.opacity(opacity))
                    .px(ThemeSpace::RELATED)
            })
            .when(self.kind == SearchFieldKind::Inline, Styled::w_full)
            .when(editor.enabled(), |view| {
                view.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    focus.focus(window, cx);
                })
            })
            .child(icon)
            .child(div().flex_1().min_w_0().child(self.editor.clone()))
    }
}
