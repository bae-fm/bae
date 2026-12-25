use std::{path::PathBuf, sync::Arc};

use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
use bae_gpui_bae_kit_views::shot_elements::{
    observed, scroll_clip, shot_root, shot_slot, Role, Semantics,
};
use gpui::{
    canvas, div, img, point, px, rgb, AppContext, Context, InteractiveElement, IntoElement,
    ParentElement, Render, RenderImage, ScrollHandle, StatefulInteractiveElement, Styled, Window,
};

use super::*;
use crate::Shard;

struct Tiles {
    scroll: ScrollHandle,
    image: Arc<RenderImage>,
}

impl Render for Tiles {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let words = "Clipped words";
        let style = GpuiThemeTextStyle::BODY;
        let text = div()
            .h(px(24.))
            .flex_shrink_0()
            .font(style.font())
            .text_size(style.size)
            .text_color(rgb(0x181818))
            .child(words);
        let mut text_semantics = Semantics::new(Role::Text, "Label");
        text_semantics.label = Some(words.into());
        text_semantics.text = Some(gpui::TextStyle {
            color: rgb(0x181818).into(),
            font_family: style.family.into(),
            font_size: style.size.into(),
            font_weight: style.weight,
            ..Default::default()
        });
        let mut image_semantics = Semantics::new(Role::Image, "Image");
        image_semantics.label = Some("Tile".into());

        let mut button_semantics = Semantics::new(Role::Button, "Button");
        button_semantics.label = Some("Open tile".into());

        shot_root(
            div()
                .size_full()
                .bg(rgb(0xffffff))
                .rounded(px(8.))
                .p(px(10.))
                .flex()
                .gap(px(12.))
                .child(
                    div()
                        .relative()
                        .size(px(72.))
                        .child(
                            canvas(
                                |_, _, _| (),
                                |bounds, (), window, cx| {
                                    scroll_clip(bounds, window, cx);
                                },
                            )
                            .absolute()
                            .size_full(),
                        )
                        .child(
                            div()
                                .id("scroller")
                                .size_full()
                                .flex()
                                .flex_col()
                                .overflow_y_scroll()
                                .track_scroll(&self.scroll)
                                .child(div().h(px(24.)).flex_shrink_0())
                                .child(observed(text, text_semantics, cx))
                                .child(observed(
                                    img(self.image.clone()).size(px(24.)).flex_shrink_0(),
                                    image_semantics,
                                    cx,
                                ))
                                .child(div().h(px(80.)).flex_shrink_0()),
                        ),
                )
                .child(observed(
                    div().w(px(36.)).h(px(24.)).bg(rgb(0xdddddd)).shadow_md(),
                    button_semantics,
                    cx,
                )),
            cx,
        )
    }
}

fn tile_shot(renderer: &ShotRenderer) -> CapturedShot {
    let scroll = ScrollHandle::new();
    let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 50, 230, 255]));
    renderer
        .capture(
            "gpui.capture-test",
            BoardSize { width: 160., height: 100. },
            BaeShotLook::COMPONENT,
            |_, cx| {
                cx.new(|_| Tiles {
                    scroll: scroll.clone(),
                    image: Arc::new(RenderImage::new([image::Frame::new(image)])),
                })
            },
            |cx, window| {
                component_settle(cx, window)?;
                scroll.set_offset(point(px(0.), px(-32.)));
                Ok(())
            },
        )
        .unwrap()
}

#[test]
fn gpui_capture_matches_a_fresh_draw_at_two_x() {
    let renderer = ShotRenderer::new().unwrap();
    let first = tile_shot(&renderer);
    let second = tile_shot(&renderer);
    assert_eq!(first.pixels, second.pixels);
    assert_eq!(first.json, second.json);
    assert_eq!(first.pixels.dimensions(), (320, 200));
    assert_eq!(first.pixels.get_pixel(0, 0).0[3], 0);
    assert_eq!(first.pixels.get_pixel(32, 68).0, [230, 50, 10, 255]);
    assert_ne!(first.pixels.get_pixel(205, 70).0, [255, 255, 255, 255]);

    let json: serde_json::Value = serde_json::from_slice(&first.json).unwrap();
    assert_eq!(json["scale"], 2.0);
    assert_eq!(json["clips"][0], serde_json::json!({"x":10.0,"y":10.0,"width":72.0,"height":72.0}));
    let elements = json["elements"].as_array().unwrap();
    let text = elements.iter().find(|element| element["role"] == "text").unwrap();
    assert_eq!(text["label"], "Clipped words");
    assert_eq!(text["text"]["family"], "Inter Variable");
    assert_eq!(text["bounds"]["y"], 10.0);
    assert_eq!(text["bounds"]["height"], 16.0);
    assert!(elements
        .iter()
        .any(|element| { element["role"] == "button" && element["label"] == "Open tile" }));
}

/// Three 72 by 40 slots when `slotted`: one inside the window, one that runs
/// past its right edge and one wholly past it.
struct Slots {
    slotted: bool,
}

#[expect(
    clippy::disallowed_methods,
    reason = "the test puts each slot at a place measured from the window's left"
)]
impl Render for Slots {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slots = self.slotted.then(|| {
            [(10., 10.), (140., 60.), (200., 10.)].map(|(x, y)| {
                let slot = div().w(px(72.)).h(px(40.)).border_1();
                div().absolute().left(px(x)).top(px(y)).child(shot_slot(slot, cx))
            })
        });
        shot_root(div().size_full().relative().children(slots.into_iter().flatten()), cx)
    }
}

fn slots_of(renderer: &ShotRenderer, slotted: bool) -> Option<serde_json::Value> {
    let shot = renderer
        .capture(
            "gpui.capture-test",
            BoardSize { width: 160., height: 100. },
            BaeShotLook::COMPONENT,
            |_, cx| cx.new(|_| Slots { slotted }),
            component_settle,
        )
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&shot.json).unwrap();
    json.get("slots").cloned()
}

#[test]
fn a_shot_states_the_box_of_each_slot() {
    let renderer = ShotRenderer::new().unwrap();
    assert_eq!(
        slots_of(&renderer, true),
        Some(serde_json::json!([
            {"x":10.0,"y":10.0,"width":72.0,"height":40.0},
            {"x":140.0,"y":60.0,"width":72.0,"height":40.0},
        ]))
    );
    assert_eq!(slots_of(&renderer, false), None);
}

struct PanicsInPaint;

impl Render for PanicsInPaint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        canvas(|_, _, _| (), |_, (), _, _| panic!("the paint panicked")).size_full()
    }
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the test reads back its own output directory")]
fn gpui_capture_takes_the_scenes_after_failed_ones() {
    let output = PathBuf::from(std::env::var_os("TEST_TMPDIR").unwrap()).join("failed-scenes");
    std::fs::create_dir(&output).unwrap();
    let scenes = ["gpui.test.a-error", "gpui.test.b-panic", "gpui.test.c-drawn"]
        .map(|name| Scene { name, draw: () });
    let plan = CapturePlan::new(
        &scenes,
        "gpui.test.",
        "gpui.test.a-error@160x100;gpui.test.b-panic@160x100;gpui.test.c-drawn@160x100",
        Shard::new(0, 1).unwrap(),
    )
    .unwrap();
    let renderer = ShotRenderer::new().unwrap();

    let error = plan
        .take_shots(&output, |scene, size| match scene.name {
            "gpui.test.a-error" => Err(io::Error::other("the draw failed").into()),
            "gpui.test.b-panic" => renderer.capture(
                scene.name,
                size,
                BaeShotLook::COMPONENT,
                |_, cx| cx.new(|_| PanicsInPaint),
                component_settle,
            ),
            _ => Ok(tile_shot(&renderer)),
        })
        .unwrap_err()
        .to_string();

    assert_eq!(
        error,
        "scene capture failed:\n\
         gpui.test.a-error: the draw failed\n\
         gpui.test.b-panic: panicked: the paint panicked"
    );
    let mut files: Vec<_> = std::fs::read_dir(&output)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            "gpui.test.a-error@gpui.failed",
            "gpui.test.b-panic@gpui.failed",
            "gpui.test.c-drawn@gpui.json",
            "gpui.test.c-drawn@gpui.png",
        ]
    );
    let reason =
        |name: &str| std::fs::read_to_string(output.join(format!("{name}@gpui.failed"))).unwrap();
    assert_eq!(reason("gpui.test.a-error"), "the draw failed");
    assert_eq!(reason("gpui.test.b-panic"), "panicked: the paint panicked");
}
