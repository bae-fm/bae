use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, AnyElement, App, Entity, Focusable, IntoElement, ParentElement, Pixels, Styled, Window,
};

use crate::{FieldColumn, GpuiTextField};

/// An S3 key's two fields, as every S3 key sheet asks for it: the access key ID and the secret.
/// The caller reads what the person typed from the two editors.
pub struct GpuiS3KeyFields {
    pub access_key: Entity<TextEditor>,
    pub secret_key: Entity<TextEditor>,
}

impl GpuiS3KeyFields {
    /// The width of the column that names each field.
    pub const LABEL_WIDTH: Pixels = px(120.);

    /// The fields as they show on a sheet of their own, holding what was typed before. The field
    /// the person types in next takes the focus: the ID while it is empty, else the secret.
    pub fn new(
        access_key: String,
        secret_key: String,
        strings: &Strings,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id_is_empty = access_key.is_empty();
        let fields = Self::unfocused(access_key, secret_key, strings, theme, window, cx);
        let first = if id_is_empty { &fields.access_key } else { &fields.secret_key };
        first.focus_handle(cx).focus(window, cx);
        fields
    }

    /// The fields for a form that has others before them, which takes no focus.
    pub fn unfocused(
        access_key: String,
        secret_key: String,
        strings: &Strings,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let mut field = |id: &'static str, label: String, input, value| {
            let options =
                EditorOptions { id: id.into(), label: label.into(), placeholder: "".into(), input };
            BoxedField::editor(options, value, theme.clone(), window, cx)
        };
        let access_key = field(
            "s3-access-key-id",
            text!(strings, Localizable, "Access key ID").into_owned(),
            InputKind::Text,
            access_key,
        );
        let secret_key = field(
            "s3-secret-access-key",
            text!(strings, Localizable, "Secret access key").into_owned(),
            InputKind::Secret,
            secret_key,
        );
        Self { access_key, secret_key }
    }

    /// The fields under `above`, what the sheet says about the key it was given, such as why S3
    /// storage refused it.
    pub fn element(
        &self,
        above: Option<AnyElement>,
        strings: &Strings,
        direction: TextDirection,
        theme: GpuiTheme,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let row = |label: String, editor: &Entity<TextEditor>| GpuiTextField {
            label: Some(label.into()),
            editor: editor.clone(),
            note: None,
        };
        let rows = vec![
            row(text!(strings, Localizable, "Access key ID").into_owned(), &self.access_key),
            row(text!(strings, Localizable, "Secret access key").into_owned(), &self.secret_key),
        ];
        let spacing = ThemeSpace::RELATED + ThemeSpace::LINE;
        div().w_full().flex().flex_col().gap(spacing).children(above).child(FieldColumn::element(
            rows,
            Some(Self::LABEL_WIDTH),
            spacing,
            false,
            direction,
            theme,
            window,
            cx,
        ))
    }
}
