//! The thin ring and drop around a button with a control's fill.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeOpacity};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{
    div, AnyElement, App, AppContext, Background, Bounds, Context, Edges, FocusHandle, IntoElement,
    ParentElement, Render, Rgba, ScaledPixels, Styled, TestAppContext, Window, WindowAppearance,
};

use crate::painted_scene::{Painted, Painter, SCALE};

struct OneButton {
    focus: FocusHandle,
    draw: fn(Control, GpuiTheme, &App) -> AnyElement,
}

impl Render for OneButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let control = Control::new("button", "Button", &self.focus);
        div().p_4().flex().items_start().child((self.draw)(control, light(), cx))
    }
}

fn light() -> GpuiTheme {
    GpuiTheme::resolve(Default::default(), WindowAppearance::Light)
}

fn paint(draw: fn(Control, GpuiTheme, &App) -> AnyElement) -> Painted {
    paint_at(SCALE, draw)
}

/// [`paint`] in a window with `scale` pixels for each point.
fn paint_at(scale: f32, draw: fn(Control, GpuiTheme, &App) -> AnyElement) -> Painted {
    Painter::at_scale(scale)
        .paint(move |_, cx| cx.new(|cx| OneButton { focus: cx.focus_handle(), draw }))
}

fn text_button(button: GpuiButton, control: Control, theme: GpuiTheme, cx: &App) -> AnyElement {
    button.element(control, theme, ButtonAction::Press, |_, _| {}, cx)
}

fn icon_button(look: IconButtonLook, control: Control, theme: GpuiTheme, cx: &App) -> AnyElement {
    let button = GpuiIconButton {
        control,
        icon: "shuffle.svg",
        icon_size: GpuiThemeIcon::MEDIUM,
        help: None,
        value: None,
        look,
        theme,
    };
    button.element(ButtonAction::Press, |_, _| {}, cx)
}

fn control_fill() -> Rgba {
    light().surfaces().control
}

fn edge() -> Rgba {
    light().color(GpuiThemeColor::CONTROL_EDGE)
}

/// The quads that paint an outline in `color`, each shape once.
fn outlines(painted: &Painted, color: Rgba) -> Vec<(Bounds<ScaledPixels>, Edges<ScaledPixels>)> {
    let color: gpui::Hsla = color.into();
    let mut outlines = Vec::new();
    for quad in painted.quads.iter().filter(|quad| quad.border_color == color) {
        assert_eq!(quad.background, Background::default(), "an outline fills nothing");
        let outline = (quad.bounds, quad.border_widths);
        if !outlines.contains(&outline) {
            outlines.push(outline);
        }
    }
    outlines
}

/// Asserts that the face filled with `fill` has an outline in `color` around it, one of the
/// window's pixels wide, and a second one along its bottom, one pixel lower. Both are outside the face, so a
/// fill that shows what is under it shows no edge through it.
fn assert_edged(painted: Painted, fill: Rgba, color: Rgba) {
    let fill: Background = fill.into();
    let faces = painted.quads.iter().filter(|quad| quad.background == fill);
    let face = faces.map(|quad| quad.bounds).reduce(|face, part| face.union(&part));
    let face = face.unwrap_or_else(|| panic!("no face: {painted:?}"));
    // Half a point, which is one pixel in a window of one or two pixels for each point.
    let line = ScaledPixels(1.);
    let ring = face.dilate(line);
    let mut drop = ring;
    drop.origin.y += line;
    let bottom = Edges { bottom: line, ..Default::default() };
    assert_eq!(outlines(&painted, color), [(ring, Edges::all(line)), (drop, bottom)]);
}

#[gpui::test]
async fn a_secondary_button_has_the_ring_and_drop(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        text_button(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            control,
            theme,
            cx,
        )
    });
    assert_edged(painted, control_fill(), edge());
}

#[gpui::test]
async fn an_edge_stays_outside_the_face_at_one_pixel_a_point(_cx: &mut TestAppContext) {
    let painted = paint_at(1., |control, theme, cx| {
        text_button(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            control,
            theme,
            cx,
        )
    });
    assert_edged(painted, control_fill(), edge());
}

#[gpui::test]
async fn a_field_button_has_the_ring_and_drop(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        let button =
            GpuiButton::new(ButtonKind::FieldAction, ButtonSize::Regular, ButtonTone::Inherited);
        text_button(button, control, theme, cx)
    });
    assert_edged(painted, control_fill(), edge());
}

#[gpui::test]
async fn a_tinted_buttons_edge_stays_outside_its_tint(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        let button = GpuiButton {
            tinted: true,
            ..GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
        };
        text_button(button, control, theme, cx)
    });
    let tint = Rgba { a: 0.12, ..light().color(GpuiThemeColor::TEXT_PRIMARY) };
    assert_edged(painted, tint, edge());
}

#[gpui::test]
async fn a_disabled_buttons_edge_fades_and_stays_outside_its_face(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        text_button(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            control.enabled(false),
            theme,
            cx,
        )
    });
    let fill = control_fill().opacity(ThemeOpacity::OFF);
    assert_edged(painted, fill, edge().opacity(ThemeOpacity::OFF));
}

#[gpui::test]
async fn a_boxed_icon_button_has_the_ring_and_drop(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        icon_button(IconButtonLook::Boxed { small: false }, control, theme, cx)
    });
    assert_edged(painted, control_fill(), edge());
}

#[gpui::test]
async fn a_disabled_icon_buttons_edge_fades_with_it(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        let control = control.enabled(false);
        icon_button(IconButtonLook::Boxed { small: false }, control, theme, cx)
    });
    let fill = control_fill().opacity(ThemeOpacity::OFF);
    assert_edged(painted, fill, edge().opacity(ThemeOpacity::OFF));
}

#[gpui::test]
async fn a_push_icon_button_has_the_ring_and_drop(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| icon_button(IconButtonLook::Push, control, theme, cx));
    assert_edged(painted, control_fill(), edge());
}

#[gpui::test]
async fn a_back_button_has_the_ring_and_drop(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| icon_button(IconButtonLook::Back, control, theme, cx));
    assert_edged(painted, control_fill(), edge());
}

#[gpui::test]
async fn an_alerts_button_has_no_edge(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        let button =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Alert, ButtonTone::Inherited);
        text_button(button, control, theme, cx)
    });
    assert_eq!(outlines(&painted, edge()), []);
}

#[gpui::test]
async fn a_borderless_button_has_no_edge(_cx: &mut TestAppContext) {
    let painted = paint(|control, theme, cx| {
        let button =
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Inherited);
        text_button(button, control, theme, cx)
    });
    assert_eq!(outlines(&painted, edge()), []);
}
