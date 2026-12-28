use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, Presentations, WindowAction,
};
use bae_gpui_bae_kit_views::{NoticeLook, NoticeRow};
use bae_gpui_components::{
    FieldColumn, GpuiProgressContainer, GpuiStep, GpuiStepActions, GpuiTextField,
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, App, Entity, Focusable, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window,
};

use crate::failure_notice::FailureNotice;

/// The width of the name's field column.
const FIELD_WIDTH: Pixels = px(400.);

/// The field for the person's name, which takes the keys. It reports Escape.
pub(crate) fn name_editor(
    id: &'static str,
    theme: Entity<GpuiWindowTheme>,
    strings: &Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextEditor> {
    let strings_entity = strings.clone();
    let strings = strings.read(cx);
    let options = EditorOptions {
        id: id.into(),
        label: text!(strings, Localizable, "Your name").into_owned().into(),
        placeholder: text!(strings, Localizable, "Appears on your profile, ratings and playlists")
            .into_owned()
            .into(),
        input: InputKind::Text,
    };
    let name = BoxedField::editor(options, String::new(), strings_entity, theme, window, cx);
    name.update(cx, |name, _| name.set_escape_handler());
    window.focus(&name.focus_handle(cx), cx);
    name
}

/// A step that asks the person's name before it goes on, with Cancel.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeNameStep {
    pub title: SharedString,
    pub title_selector: &'static str,
    pub name: Entity<TextEditor>,
    /// The button that goes on, and the id it is pressed by.
    pub confirm_id: &'static str,
    pub confirm_label: SharedString,
    pub can_confirm: bool,
    pub can_cancel: bool,
    pub progress: Option<Entity<GpuiProgressContainer>>,
    pub error: Option<BridgeError>,
    pub cancel: WindowAction,
    pub confirm: WindowAction,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeNameStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let direction = TextDirection::translated(strings);
        let field = GpuiTextField {
            label: Some(text!(strings, Localizable, "Your name").into_owned().into()),
            editor: self.name.clone(),
            note: None,
        };
        let column = div().w(FIELD_WIDTH).child(FieldColumn::element(
            vec![field],
            None,
            ThemeSpace::RELATED,
            false,
            direction,
            theme,
            window,
            cx,
        ));
        let error = self.error.and_then(|error| {
            FailureNotice {
                id: "welcome-name-failure",
                title: None,
                error: &error,
                button: None,
                look: NoticeLook::Filled(NoticeRow::default()),
            }
            .element(&self.stack, theme, &self.strings, window, cx)
        });
        let cancel_focus = kept_focus("welcome-cancel", window, cx);
        let confirm_focus = kept_focus(self.confirm_id, window, cx);
        let (cancel, confirm) = (self.cancel, self.confirm);
        let actions = GpuiStepActions::element([
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Neutral)
                .element(
                    Control::new("welcome-cancel", cancel_label, &cancel_focus)
                        .enabled(self.can_cancel),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                ),
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(self.confirm_id, self.confirm_label, &confirm_focus)
                        .enabled(self.can_confirm),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| confirm(window, cx),
                    cx,
                ),
        ]);
        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::SECTION)
            .child(column)
            .children(self.progress)
            .children(error)
            .child(actions);
        GpuiStep { title: self.title, text: None, theme }
            .element(self.title_selector, [content.into_any_element()])
    }
}
