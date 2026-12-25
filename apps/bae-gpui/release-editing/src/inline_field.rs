use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
};
use bae_gpui_components::{CommittedTextField, EditingCommitCommands};
use bae_gpui_form_fields::{EditorOptions, FieldChrome};
use bae_gpui_services::commit_fields::Stored;
use futures_util::future::Shared;
use gpui::{
    div, px, App, AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render, Styled,
    Task, Window,
};

/// The width of a field that fits its value while it has none, so there is something to click.
const EMPTY_WIDTH: Pixels = px(96.);

/// What one inline field is called and how it looks.
pub struct InlineFieldOptions {
    /// The editor's id, the name a screen reader calls the field, its placeholder and what it
    /// takes.
    pub editor: EditorOptions,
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
    strings: Entity<Strings>,
}

impl GpuiInlineField {
    /// `save` puts each write in the order of the form's writes and returns its answer.
    pub fn new(
        options: InlineFieldOptions,
        value: String,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        commands: &EditingCommitCommands,
        save: impl Fn(String, &mut Window, &mut App) -> Shared<Task<Stored>> + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let InlineFieldOptions { editor, large, quiet, fits_value, empty_mark } = options;
        let field = cx.new(|cx| {
            let mut field =
                CommittedTextField::queued(editor, value, strings.clone(), theme, save, window, cx);
            field.follow(commands, window, cx);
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
        Self { field, strings }
    }

    pub fn field(&self) -> &Entity<CommittedTextField> {
        &self.field
    }

    /// Takes the stored value, which the field shows once it is left and its writes have
    /// answered.
    pub fn set_value(&self, value: String, window: &Window, cx: &mut App) {
        self.field.update(cx, |field, cx| field.update_stored(value, window, cx));
    }

    /// Takes the field's name and placeholder in a new language.
    pub(crate) fn set_words(&self, label: String, placeholder: String, cx: &mut App) {
        let editor = self.field.read(cx).editor().clone();
        editor.update(cx, |editor, cx| editor.set_words(label.into(), placeholder.into(), cx));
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
        let field = div().flex().min_w_0();
        let direction = TextDirection::translated(self.strings.read(cx));
        direction.margin(field, -FieldChrome::INLINE_PULL, Pixels::ZERO).child(self.field.clone())
    }
}
