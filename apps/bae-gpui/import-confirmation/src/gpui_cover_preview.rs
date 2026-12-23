//! The cover gallery's large preview of the picture in view.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
        ThemeSpace,
    },
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    ButtonAction, ButtonKind, GpuiButton, WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask, SelectableText};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, FocusHandle, IntoElement, ParentElement,
    Pixels, Role, SharedString, Styled,
};

/// The height of the stage the picture fits.
const STAGE: Pixels = px(300.);

/// The keyboard focus of the preview's buttons.
pub struct CoverPreviewFocus {
    pub view: FocusHandle,
    pub previous: FocusHandle,
    pub next: FocusHandle,
    pub use_cover: FocusHandle,
}

/// The picture in view as large as the stage holds, in its own shape, with its name and source,
/// the steps to the pictures before and after it with its place among them all, and Use as
/// cover.
pub struct GpuiCoverPreview {
    pub name: SharedString,
    pub source: SharedString,
    /// The picture's place among all the pictures, from zero.
    pub position: u32,
    pub total: u32,
    /// The steps to the neighbouring pictures; none turns the step off.
    pub previous: Option<WindowAction>,
    pub next: Option<WindowAction>,
    /// None turns Use as cover off.
    pub use_cover: Option<WindowAction>,
    /// What pressing the picture does; none leaves the picture as no button.
    pub view: Option<WindowAction>,
    pub theme: GpuiTheme,
}

impl GpuiCoverPreview {
    /// How the preview draws its picture, in its own shape and at most `width` wide.
    pub fn artwork(theme: GpuiTheme, width: Pixels) -> Artwork {
        Artwork {
            own_shape: Some(width),
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(STAGE, theme)
        }
    }

    /// The preview around `picture`, drawn as [`GpuiCoverPreview::artwork`] says.
    pub fn element(
        self,
        picture: AnyElement,
        focus: &CoverPreviewFocus,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let theme = self.theme;
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let direction = TextDirection::translated(strings);
        let picture = match self.view {
            Some(view) => view_button(picture, view, &focus.view, theme, strings, cx),
            None => picture,
        };
        let caption = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .child(GpuiThemeTextStyle::HEADING.styled_div(true).child(SelectableText {
                id: "cover-preview-name".into(),
                text: self.name,
                cut: None,
                single_line: false,
                theme,
            }))
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(secondary)
                    .child(shot_text(self.source, cx)),
            );
        let place = text!(strings, Localizable, "%lld of %lld", self.position + 1, self.total);
        let steps = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(step_button(
                "cover-previous",
                text!(strings, Localizable, "Previous image").into_owned(),
                direction.back_symbol(),
                &focus.previous,
                self.previous,
                theme,
                cx,
            ))
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .font(GpuiThemeTextStyle::BODY.tabular_font())
                    .text_color(secondary)
                    .child(shot_text(place.into_owned(), cx)),
            )
            .child(step_button(
                "cover-next",
                text!(strings, Localizable, "Next image").into_owned(),
                direction.forward_symbol(),
                &focus.next,
                self.next,
                theme,
                cx,
            ));
        let use_cover = Control::new(
            "cover-use",
            text!(strings, Localizable, "Use as cover").into_owned(),
            &focus.use_cover,
        )
        .enabled(self.use_cover.is_some());
        let save = self.use_cover;
        let use_cover = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            use_cover,
            theme,
            ButtonAction::Default,
            move |window, cx| {
                if let Some(save) = &save {
                    save(window, cx);
                }
            },
            cx,
        );
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .child(div().w_full().h(STAGE).flex().items_center().justify_center().child(picture))
            .child(caption)
            .child(steps)
            .child(use_cover)
            .into_any_element()
    }
}

/// The picture as the button that views it, as large as the picture.
fn view_button(
    picture: AnyElement,
    view: WindowAction,
    focus: &FocusHandle,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let label = text!(strings, Localizable, "View in lightbox").into_owned();
    let control = Control::new("cover-view", label, focus);
    let button = control.element(
        div().flex().rounded(ThemeRadius::ARTWORK).child(picture),
        Role::Button,
        theme,
    );
    let mut semantics = Semantics::new(ShotRole::Button, "Button");
    semantics.label = Some(control.label.to_string());
    let button = control.action(button, false, move |window, cx| view(window, cx));
    shot_button(button, semantics, &control.focus, cx).into_any_element()
}

/// A step to a neighbouring picture: a plain button as large as its glyph.
fn step_button(
    id: &'static str,
    label: String,
    glyph: &'static str,
    focus: &FocusHandle,
    step: Option<WindowAction>,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    let control = Control::new(id, label, focus).enabled(step.is_some());
    let side = GpuiThemeIcon::MEDIUM.symbol_size();
    let view = div()
        .flex()
        .when(step.is_none(), |view| view.opacity(ThemeOpacity::OFF))
        .child(symbol(glyph, side, theme.color(GpuiThemeColor::TEXT_PRIMARY)));
    let mut semantics = Semantics::new(ShotRole::Button, "Button");
    semantics.label = Some(control.label.to_string());
    semantics.enabled = control.enabled;
    let button = control.element(view, Role::Button, theme);
    let button = control.action(button, false, move |window, cx| {
        if let Some(step) = &step {
            step(window, cx);
        }
    });
    shot_button(button, semantics, &control.focus, cx).into_any_element()
}
