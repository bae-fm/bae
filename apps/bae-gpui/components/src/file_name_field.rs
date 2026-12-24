//! A name pattern's field with its name over it, an example of a name it makes under it, and the
//! values it can add.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    GpuiErrorLine, WindowAction,
};
use gpui::{
    div, px, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled,
};

/// What the field says of its pattern.
pub enum FileNameNote {
    /// An example of a name that the pattern makes.
    Preview(SharedString),
    /// Why the pattern can't make a name.
    Error(SharedString),
}

/// A value that the pattern lacks, which its button adds.
pub struct FileNameAdd {
    pub control: Control,
    pub add: WindowAction,
}

pub struct GpuiFileNameField {
    /// Names the field in its window.
    pub id: &'static str,
    pub label: SharedString,
    /// The field that the person types in.
    pub field: AnyElement,
    pub note: FileNameNote,
    /// The values the pattern lacks, none when it has all of them.
    pub add: Vec<FileNameAdd>,
}

impl GpuiFileNameField {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let Self { id, label, field, note, add } = self;
        let direction = TextDirection::translated(strings);
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let note = match note {
            FileNameNote::Error(error) => {
                GpuiErrorLine::element((ElementId::from(id), "error"), error, theme, cx)
                    .into_any_element()
            }
            FileNameNote::Preview(name) => {
                let words: SharedString =
                    text!(strings, Localizable, "Preview: %@", name.as_ref()).into_owned().into();
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .id((ElementId::from(id), "preview"))
                    .role(Role::Label)
                    .aria_value(words.clone())
                    .text_color(secondary)
                    .child(shot_text(words, cx))
                    .into_any_element()
            }
        };
        let add = (!add.is_empty()).then(|| {
            let words: SharedString = text!(strings, Localizable, "Add:").into_owned().into();
            let row = direction
                .row(GpuiThemeTextStyle::DETAIL.styled_div(true))
                .flex_wrap()
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .text_color(secondary)
                .child(
                    div()
                        .id((ElementId::from(id), "add"))
                        .role(Role::Label)
                        .aria_value(words.clone())
                        .child(shot_text(words, cx)),
                );
            row.children(add.into_iter().map(|value| chip_button(value, theme, cx)))
        });
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shot_text(label, cx)),
            )
            .child(field)
            .child(note)
            .children(add)
            .into_any_element()
    }
}

/// The button of one value to add, drawn as a chip with a dashed edge.
fn chip_button(value: FileNameAdd, theme: GpuiTheme, cx: &App) -> AnyElement {
    let FileNameAdd { control, add } = value;
    let label = control.label.clone();
    let view = div()
        // The edge takes a point of the padding on each side, as the board draws it.
        .px(ThemeSpace::COMPACT - px(1.))
        .py(ThemeSpace::HAIRLINE - px(1.))
        .rounded(ThemeRadius::CHIP)
        .border_1()
        .border_dashed()
        .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .child(label.clone());
    let view = control.element(view, Role::Button, theme);
    let mut semantics = Semantics::new(ShotRole::Button, "button");
    semantics.label = Some(label.to_string());
    let focus = control.focus.clone();
    let button = control.action(view, OnReturn::PassOn, move |window, cx| add(window, cx));
    shot_button(button, semantics, &focus, cx)
}
