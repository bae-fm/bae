//! A box edge that layout puts halfway between two device pixels snaps to the far one, as the
//! browser that draws the boards snaps it, so the app's boxes start on the boards' pixels.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeIcon};
use bae_gpui_bae_kit_views::{control::Control, view_work_counter::ViewWorkCounter, ButtonAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{
    black, div, point, px, size, AppContext, Context, FocusHandle, IntoElement, ParentElement,
    Render, ScaledPixels, Styled, Window, WindowAppearance,
};

use crate::painted_scene::Painter;

/// Four black tiles that share a row 601 points wide, as the tiles of a person's page do.
struct Shelf;

impl Render for Shelf {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let tiles = (0..4).map(|_| div().flex_1().h_full().bg(black()));
        div().flex().w(px(601.)).h(px(10.)).gap(px(12.)).children(tiles)
    }
}

#[test]
fn a_share_of_a_row_that_starts_between_two_pixels_starts_on_the_far_one() {
    let painted = Painter::new().paint_sized(size(px(700.), px(100.)), |_, cx| cx.new(|_| Shelf));
    let starts: Vec<f32> = painted.quads.iter().map(|quad| quad.bounds.origin.x.as_f32()).collect();
    // Each tile is 282.5 pixels wide, so they start at 0, 306.5, 613 and 919.5.
    assert_eq!(starts, [0., 307., 613., 920.]);
}

struct Shuffle {
    focus: FocusHandle,
}

impl Render for Shuffle {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let button = GpuiIconButton {
            control: Control::new("shuffle", "Shuffle", &self.focus),
            icon: "shuffle.svg",
            icon_size: GpuiThemeIcon::LARGE,
            help: None,
            value: None,
            look: IconButtonLook::Hover { active: false, faint: false },
            theme: GpuiTheme::resolve(Default::default(), WindowAppearance::Dark),
        }
        .element(ButtonAction::Press, |_, _| {}, cx);
        div().flex().items_start().child(button)
    }
}

#[test]
fn an_icon_buttons_glyph_with_half_a_pixel_to_spare_starts_on_the_far_one() {
    let painted = Painter::new().paint(|_, cx| cx.new(|cx| Shuffle { focus: cx.focus_handle() }));
    // The glyph is 53 pixels in a box of 52 inside the button's 2 pixel border: it starts at 1.5.
    let starts: Vec<_> = painted.sprites.iter().map(|glyph| glyph.bounds.origin).collect();
    assert_eq!(starts, [point(ScaledPixels(2.), ScaledPixels(2.))]);
}
