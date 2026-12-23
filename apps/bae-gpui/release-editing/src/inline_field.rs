use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle};
use bae_gpui_components::{CommittedTextField, EditingCommitCommands};
use bae_gpui_form_fields::{EditorOptions, FieldChrome, InputKind};
use futures_util::future::Shared;
use gpui::{
    div, px, App, AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render,
    SharedString, Styled, Task, Window,
};

/// The width of a field that fits its value while it has none, so there is something to click.
const EMPTY_WIDTH: Pixels = px(96.);

/// What one inline field is called and how it looks.
pub struct InlineFieldOptions {
    pub id: SharedString,
    /// What a screen reader calls the field.
    pub label: SharedString,
    pub placeholder: SharedString,
    /// The album title's size.
    pub large: bool,
    /// The value in the tertiary color.
    pub quiet: bool,
    /// As wide as its value, up to the width its column gives it, instead of that width.
    pub fits_value: bool,
    /// The placeholder marks that there is no value, and goes while the field has the focus.
    pub empty_mark: bool,
}

/// Text that a person edits where it stands. It sends what they typed when they leave it,
/// press Return or stop typing.
pub struct GpuiInlineField {
    field: Entity<CommittedTextField>,
}

impl GpuiInlineField {
    /// `save` puts each write in the order of the form's writes and returns its answer.
    pub fn new(
        options: InlineFieldOptions,
        value: String,
        theme: GpuiTheme,
        commands: &EditingCommitCommands,
        save: impl Fn(String, &mut Window, &mut App) -> Shared<Task<()>> + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let InlineFieldOptions { id, label, placeholder, large, quiet, fits_value, empty_mark } =
            options;
        let editor = EditorOptions { id, label, placeholder, input: InputKind::Text };
        let field = cx.new(|cx| {
            let field = CommittedTextField::queued(editor, value, theme, save, window, cx);
            field.editor().update(cx, |editor, _| {
                editor.set_chrome(FieldChrome::Inline);
                if large {
                    editor.set_text_style(GpuiThemeTextStyle::TITLE);
                }
                if quiet {
                    editor.set_text_color(GpuiThemeColor::TEXT_TERTIARY);
                }
                if fits_value {
                    editor.set_fits_value(EMPTY_WIDTH);
                }
                if empty_mark {
                    editor.set_empty_mark();
                }
            });
            field
        });
        commands.include(&field);
        Self { field }
    }

    pub fn field(&self) -> &Entity<CommittedTextField> {
        &self.field
    }

    /// Takes the stored value, which the field shows once it is left.
    pub fn set_value(&self, value: String, window: &Window, cx: &mut App) {
        self.field.update(cx, |field, cx| field.update_stored(value, window, cx));
    }

    pub fn set_enabled(&self, enabled: bool, window: &mut Window, cx: &mut App) {
        let editor = self.field.read(cx).editor().clone();
        editor.update(cx, |editor, cx| editor.set_enabled(enabled, window, cx));
    }
}

impl Render for GpuiInlineField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        // The field reaches out by the room beside its words, which keeps them on the
        // column's edge.
        div().flex().min_w_0().ml(-FieldChrome::INLINE_PULL).child(self.field.clone())
    }
}
