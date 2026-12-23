use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, ROW_HEIGHT};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, InteractiveElement, ParentElement, Pixels,
    Role, SharedString, StatefulInteractiveElement, Styled,
};

/// How a field row names its field.
pub enum FieldRowLabel {
    /// Before the field, in a column `width` wide, on the field's first line.
    Shown { text: SharedString, width: Pixels },
    /// The row shows no name, and the field's text starts on the same edge as
    /// the other rows' names.
    Aligned,
    /// The row shows no name.
    Hidden,
}

/// A settings row whose content is a field, with room for a control after it.
pub struct GpuiFieldRow {
    pub label: FieldRowLabel,
    pub field: AnyElement,
    pub after: Option<AnyElement>,
}

impl GpuiFieldRow {
    pub fn element(self, direction: TextDirection, theme: GpuiTheme, cx: &App) -> Div {
        self.draw(false, direction, theme, cx)
    }

    /// The row, which has no space over or under it when it is `nested` under
    /// the row it explains.
    pub(crate) fn draw(
        self,
        nested: bool,
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &App,
    ) -> Div {
        let Self { label, field, after } = self;
        let aligned = matches!(label, FieldRowLabel::Aligned);
        let label = match label {
            FieldRowLabel::Shown { text, width } => Some(
                div()
                    .id(text.clone())
                    .role(Role::Label)
                    .aria_value(text.clone())
                    .flex_none()
                    .w(width)
                    .pt(ThemeSpace::RELATED)
                    .child(shot_text(text, cx)),
            ),
            FieldRowLabel::Aligned | FieldRowLabel::Hidden => None,
        };
        let field = div()
            .flex_1()
            .min_w_0()
            .when(aligned && !direction.is_rtl(), |field| field.ml(-ThemeSpace::FIELD_INSET))
            .when(aligned && direction.is_rtl(), |field| field.mr(-ThemeSpace::FIELD_INSET))
            .child(field);
        let content = direction
            .row(div())
            .flex_1()
            .min_w_0()
            .items_start()
            .gap(ThemeSpace::RELATED)
            .child(field)
            .children(after.map(|after| div().flex_none().child(after)));
        direction
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .w_full()
            .items_start()
            .gap(ThemeSpace::GROUP)
            .px(ThemeSpace::GROUP)
            .when(!nested, |row| row.min_h(ROW_HEIGHT).py(ThemeSpace::COMPACT))
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(label)
            .child(content)
    }
}
