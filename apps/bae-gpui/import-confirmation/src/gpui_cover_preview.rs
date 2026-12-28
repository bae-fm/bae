//! The cover gallery's large preview of the picture in view.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control, OnReturn},
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, WindowAction,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiContentUnavailable, GpuiDiscogsDataNotice, GpuiIconButton,
    IconButtonLook, SelectableText,
};
use gpui::{
    div, px, AnyElement, App, FocusHandle, IntoElement, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled,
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

/// What the presses that step to the neighbouring pictures do.
pub struct CoverSteps {
    pub previous: WindowAction,
    pub next: WindowAction,
}

/// What the preview says under the picture's name about where the picture is from.
pub enum CoverPreviewSource {
    /// The name of the picture's source.
    Name(SharedString),
    /// The notice of a picture from Discogs, in the place of its source's name.
    DiscogsDataNotice(GpuiDiscogsDataNotice),
}

/// The picture in view as large as the stage holds, in its own shape, with its name and source,
/// the steps to the pictures before and after it with its place among them all, and Use as
/// cover.
pub struct GpuiCoverPreview {
    pub name: SharedString,
    pub source: CoverPreviewSource,
    /// The picture's place among all the pictures, from zero.
    pub position: u32,
    pub total: u32,
    /// The steps to the neighbouring pictures; none turns both off.
    pub steps: Option<CoverSteps>,
    /// None turns Use as cover off.
    pub use_cover: Option<WindowAction>,
    /// What pressing the picture does.
    pub view: WindowAction,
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

    /// The preview where there is no picture: the gallery's words for that over Use as cover,
    /// off.
    pub fn empty(focus: &FocusHandle, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let title = text!(strings, Localizable, "No cover art available").into_owned();
        let unavailable = GpuiContentUnavailable {
            title: title.into(),
            description: None,
            actions: vec![use_cover_button(None, focus, theme, strings, cx)],
        };
        unavailable.element(theme, cx).into_any_element()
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
        let picture = view_button(picture, self.view, &focus.view, theme, strings, cx);
        let source = match self.source {
            CoverPreviewSource::Name(name) => GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(secondary)
                .child(shown_text(name, cx))
                .into_any_element(),
            CoverPreviewSource::DiscogsDataNotice(notice) => notice.into_any_element(),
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
            .child(source);
        let place = text!(strings, Localizable, "%lld of %lld", self.position + 1, self.total);
        let (previous, next) = match self.steps {
            Some(steps) => (Some(steps.previous), Some(steps.next)),
            None => (None, None),
        };
        let steps = div()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(step_button(
                "cover-previous",
                text!(strings, Localizable, "Previous image").into_owned(),
                direction.back_symbol(),
                &focus.previous,
                previous,
                theme,
                cx,
            ))
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .font(GpuiThemeTextStyle::BODY.tabular_font())
                    .text_color(secondary)
                    .child(shown_text(place.into_owned(), cx)),
            )
            .child(step_button(
                "cover-next",
                text!(strings, Localizable, "Next image").into_owned(),
                direction.forward_symbol(),
                &focus.next,
                next,
                theme,
                cx,
            ));
        let use_cover = use_cover_button(self.use_cover, &focus.use_cover, theme, strings, cx);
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

/// Use as cover, off where there is no `save`.
fn use_cover_button(
    save: Option<WindowAction>,
    focus: &FocusHandle,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let label = text!(strings, Localizable, "Use as cover").into_owned();
    let control = Control::new("cover-use", label, focus).enabled(save.is_some());
    GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited).element(
        control,
        theme,
        ButtonAction::Default,
        move |window, cx| {
            if let Some(save) = &save {
                save(window, cx);
            }
        },
        cx,
    )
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
    let button = control
        .element(div().flex().rounded(ThemeRadius::ARTWORK).child(picture), Role::Button, theme)
        .tooltip(help_tip(control.label.clone(), theme));
    let mut semantics = Semantics::new(ShotRole::Button, "Button");
    semantics.label = Some(control.label.to_string());
    let button = control.action(button, OnReturn::PassOn, move |window, cx| view(window, cx));
    shot_button(button, semantics, &control.focus, cx).into_any_element()
}

/// A step to a neighbouring picture: a button as large as its glyph, off where there is no
/// `step`.
fn step_button(
    id: &'static str,
    label: String,
    icon: &'static str,
    focus: &FocusHandle,
    step: Option<WindowAction>,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    GpuiIconButton {
        control: Control::new(id, label, focus).enabled(step.is_some()),
        icon,
        icon_size: GpuiThemeIcon::MEDIUM,
        help: None,
        value: None,
        look: IconButtonLook::Glyph { muted: false },
        theme,
    }
    .element(
        ButtonAction::Press,
        move |window, cx| {
            if let Some(step) = &step {
                step(window, cx);
            }
        },
        cx,
    )
}
