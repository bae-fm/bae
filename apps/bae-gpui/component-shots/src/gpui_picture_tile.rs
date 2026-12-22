use std::sync::Arc;

use crate::scenes::{board_picture, component, preview, ComponentDraw};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::{Artwork, ArtworkMask, PictureTile, PictureTileChip};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, size, AnyElement, App, DevicePixels, Pixels, RenderImage, SvgSize, Window};

enum Portrait {
    Original,
    Variant9,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.picture-tile.square", |window, cx| {
        draw(Portrait::Original, false, false, None, false, window, cx)
    }),
    component("gpui.component.picture-tile.round", |window, cx| {
        draw(Portrait::Original, true, false, None, false, window, cx)
    }),
    component("gpui.component.picture-tile.main", |window, cx| {
        draw(Portrait::Original, true, false, Some(PictureTileChip::Main), false, window, cx)
    }),
    component("gpui.component.picture-tile.kept-chip", |window, cx| {
        draw(Portrait::Original, false, false, Some(PictureTileChip::Kept), false, window, cx)
    }),
    component("gpui.component.picture-tile.selected", |window, cx| {
        draw(Portrait::Original, false, true, None, false, window, cx)
    }),
    component("gpui.component.picture-tile.button", |window, cx| {
        draw(Portrait::Original, false, false, None, true, window, cx)
    }),
    component("gpui.component.picture-tile.another-picture", |window, cx| {
        draw(Portrait::Variant9, false, false, None, false, window, cx)
    }),
];

fn draw(
    portrait: Portrait,
    round: bool,
    selected: bool,
    chip: Option<PictureTileChip>,
    button: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let mut artwork = Artwork { selected, ..Artwork::square(px(72.), look.theme()) };
    if round {
        artwork.mask = ArtworkMask::Round;
    }
    let image = match portrait {
        Portrait::Original => board_picture("Juno Vale", artwork.side, window, cx),
        Portrait::Variant9 => variant_9(artwork.side, window, cx),
    };
    let tile = PictureTile { artwork, chip };
    let tile = if button {
        tile.button(
            Control::new("source-picture", "Discogs", &cx.focus_handle()),
            |style| style.face(Some(image), None, cx),
            |_, _| {},
            &look.strings(),
            cx,
        )
    } else {
        tile.element(|style| style.face(Some(image), None, cx), &look.strings(), cx)
    };
    preview(tile)
}

fn variant_9(side: Pixels, window: &mut Window, cx: &mut App) -> Arc<RenderImage> {
    // The preview uses CSS hue-rotate(-20deg) saturate(1.2) brightness(1.05).
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 512 512">
        <defs>
            <filter id="variant" x="0" y="0" width="1" height="1" color-interpolation-filters="sRGB">
                <feColorMatrix type="hueRotate" values="-20"/>
                <feColorMatrix type="saturate" values="1.2"/>
                <feComponentTransfer>
                    <feFuncR type="linear" slope="1.05"/>
                    <feFuncG type="linear" slope="1.05"/>
                    <feFuncB type="linear" slope="1.05"/>
                </feComponentTransfer>
            </filter>
        </defs>
        <image xlink:href="design/system/assets/Artwork/Juno Vale.jpg" width="512" height="512" filter="url(#variant)"/>
    </svg>"##;
    let pixels = DevicePixels::from(ImageStore::<()>::pixel_width(
        side.into(),
        window.scale_factor(),
    ) as i32);
    let image = window.use_keyed_state("juno-vale-variant-9", cx, |_, cx| {
        let renderer = cx.svg_renderer();
        let picture = renderer.parse_svg(svg).expect("the board picture variant is valid SVG");
        let image = renderer
            .render_parsed(&picture, SvgSize::ExactSize(size(pixels, pixels)))
            .expect("the board picture variant renders");
        let (pixels, _) = image.as_bytes(0).unwrap().as_chunks::<4>();
        assert!(
            pixels.iter().any(|pixel| pixel[3] != 0),
            "Bazel stages the portrait for the board picture variant"
        );
        image
    });
    image.read(cx).clone()
}
