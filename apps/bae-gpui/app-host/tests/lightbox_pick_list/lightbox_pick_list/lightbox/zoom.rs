//! Zooming and panning the lightbox's picture.

use bae_gpui_bae_kit_services::{ImageContent, PictureTileKey};
use gpui::{point, px, Modifiers, MouseButton, PinchEvent, TestAppContext, TouchPhase};

use super::{beside_the_picture, presses, Stage, PAIR, PIXELS, WIDER};
use crate::{
    component_window::{apart, off_middle},
    lightbox_pick_list::picture,
    pictures::cover,
};

#[gpui::test]
async fn a_double_click_zooms_to_the_pictures_own_pixels_and_back(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    assert_eq!(stage.tile_reads(), Vec::<String>::new(), "opening reads no tiles");

    stage.double_click(fitted.center());
    let ImageContent::Picture(front) = cover("front", "1") else { panic!("a cover") };
    let tile = PictureTileKey { level: 0, x: 0, y: 0 };
    let reads = [format!("picture_tiles {front:?}"), format!("picture_tile {front:?}, {tile:?}")];
    assert_eq!(stage.tile_reads(), reads, "the levels, and the tile of the picture's own pixels");
    let zoomed = stage.bounds("lightbox-drawn");
    assert_eq!(zoomed.size.width, px(3000.), "a picture pixel for each of the screen's");
    assert!(apart(zoomed.center(), fitted.center()) < 1., "about the pointer: {zoomed:?}");

    stage.double_click(fitted.center());
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    assert_eq!(stage.tile_reads(), reads, "the second double-click reads nothing again");
    assert_eq!(stage.told().1, 0, "no press on the picture is a click beside it");
    stage.finish();
}

#[gpui::test]
async fn double_tap_goes_to_twice_the_fit(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    // Its own pixels reach less than twice the fitted size.
    stage.answer_tiles(600, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");

    stage.double_click(fitted.center());

    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 2.);
    stage.finish();
}

#[gpui::test]
async fn pinch_stops_at_twice_the_pictures_pixels(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let pointer = stage.bounds("lightbox-picture").center();
    // The first pinch reads the levels, which say how far the pinch goes.
    stage.pinch(pointer, 0.5, 4);

    stage.pinch(pointer, 100., 2);

    assert_eq!(stage.bounds("lightbox-drawn").size.width, px(6000.));
    stage.finish();
}

#[gpui::test]
async fn pinch_stops_at_twice_the_fit(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    // Its own pixels reach less than the fitted size.
    stage.answer_tiles(300, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    assert!(fitted.size.width > px(300.), "{fitted:?}");
    let pointer = fitted.center();
    // The first pinch reads the levels, which say how far the pinch goes.
    stage.pinch(pointer, 0.5, 4);

    stage.pinch(pointer, 100., 1);

    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 2.);
    stage.finish();
}

#[gpui::test]
async fn a_zoomed_picture_pans_by_a_drag_and_a_wheel(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    stage.double_click(middle);
    let zoomed = stage.bounds("lightbox-drawn");

    stage.drag(middle, middle + point(px(30.), px(20.)));
    let dragged = stage.bounds("lightbox-drawn");
    assert!(apart(dragged.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{dragged:?}");

    stage.scroll(middle, point(px(-30.), px(-20.)), Modifiers::none(), 1);
    let scrolled = stage.bounds("lightbox-drawn");
    assert!(apart(scrolled.origin, zoomed.origin) < 1., "{scrolled:?}");
    stage.finish();
}

#[gpui::test]
async fn a_press_on_an_arrow_over_a_zoomed_picture_leaves_it_where_it_is(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    stage.double_click(middle);
    let zoomed = stage.bounds("lightbox-drawn");
    let arrow = stage.bounds("lightbox-next").center();
    assert!(stage.bounds("lightbox-picture").contains(&arrow), "the arrow lies over the picture");

    // The button stays down after the move, so that the arrow is not yet clicked.
    stage.input("Drag from the arrow", 3, "the press and the move", |window| {
        window.visual.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::none());
        let to = arrow + point(px(30.), px(20.));
        window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    });
    assert_eq!(stage.bounds("lightbox-drawn"), zoomed);
    stage.finish();
}

#[gpui::test]
async fn a_ctrl_wheel_zooms_about_the_pointer(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pointer = fitted.center();
    let control = Modifiers { control: true, ..Modifiers::none() };

    // 200 points of Ctrl-wheel zoom by a factor of e.
    stage.scroll(pointer, point(px(0.), px(200.)), control, 3);
    let zoomed = stage.bounds("lightbox-drawn");
    let times = zoomed.size.width / fitted.size.width;
    assert!((times - std::f32::consts::E).abs() < 0.01, "{times}");
    assert!(apart(zoomed.center(), pointer) < 1., "about the pointer: {zoomed:?}");

    stage.scroll(pointer, point(px(0.), px(-400.)), control, 1);
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    stage.finish();
}

#[gpui::test]
async fn a_pinch_zooms_about_the_pointer(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pointer = fitted.center();

    stage.pinch(pointer, 1., 3);
    let zoomed = stage.bounds("lightbox-drawn");
    assert_eq!(zoomed.size.width, fitted.size.width * 2.);
    assert!(apart(zoomed.center(), pointer) < 1., "about the pointer: {zoomed:?}");

    stage.pinch(pointer, -0.5, 1);
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    stage.finish();
}

#[gpui::test]
async fn a_drag_from_beside_the_picture_leaves_a_zoomed_picture_where_it_is(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    // Zoom no further than the stage stays beside it.
    stage.pinch(middle, 0.1, 3);
    let zoomed = stage.bounds("lightbox-drawn");

    // The button is still down after the moves, so that the press is not yet a click beside.
    stage.input("Drag from beside", 3, "the press and the moves", |window| {
        let beside = beside_the_picture();
        window.visual.simulate_mouse_down(beside, MouseButton::Left, Modifiers::none());
        for to in [middle, middle + point(px(30.), px(20.))] {
            window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        }
    });
    assert_eq!(stage.bounds("lightbox-drawn"), zoomed);
    stage.finish();
}

#[gpui::test]
async fn double_click_before_the_size_zooms_editor_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pressed = off_middle(fitted);
    let mut zoomed = None;
    let why = "two presses, two releases, the levels and the tile";
    stage.before_levels("Double-click before the levels", 6, why, |window| {
        presses(window, pressed);
        window.visual.run_until_parked();
        zoomed = window.visual.debug_bounds("lightbox-drawn");
    });

    let zoomed = zoomed.expect("a picture");
    assert_eq!(zoomed.size.width, fitted.size.width * 2.);
    assert!(apart(off_middle(zoomed), pressed) < 1., "{zoomed:?}");
    let grown = stage.bounds("lightbox-drawn");
    assert_eq!(grown.size.width, px(3000.));
    assert!(apart(off_middle(grown), pressed) < 1., "{grown:?}");
    stage.finish();
}

#[gpui::test]
async fn a_pan_before_the_levels_leaves_the_double_clicks_zoom_to_grow(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let middle = fitted.center();
    let (mut zoomed, mut dragged) = (None, None);
    let why = "the presses, the pan, the levels and the tile";
    stage.before_levels("Double-click and drag before the levels", 9, why, |window| {
        presses(window, middle);
        window.visual.run_until_parked();
        zoomed = window.visual.debug_bounds("lightbox-drawn");
        let to = middle + point(px(30.), px(20.));
        window.visual.simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
        window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        window.visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        window.visual.run_until_parked();
        dragged = window.visual.debug_bounds("lightbox-drawn");
    });
    let (zoomed, dragged) = (zoomed.expect("a picture"), dragged.expect("a picture"));
    assert_eq!(zoomed.size.width, fitted.size.width * 2.);
    assert!(apart(dragged.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{dragged:?}");
    assert_eq!(stage.bounds("lightbox-drawn").size.width, px(3000.));
    stage.finish();
}

#[gpui::test]
async fn the_levels_leave_a_zoom_past_their_limit(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    // A picture with few more pixels than the stage shows of it.
    stage.answer_tiles(600, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pointer = fitted.center();
    stage.before_levels(
        "Pinch before the levels",
        4,
        "the zoom, the levels and the tile",
        |window| {
            window.visual.simulate_event(PinchEvent {
                position: pointer,
                delta: 7.,
                modifiers: Modifiers::none(),
                phase: TouchPhase::Moved,
            });
        },
    );
    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 8.);

    stage.pinch(pointer, 0.5, 1);
    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 8.);
    stage.finish();
}

#[gpui::test]
async fn a_zoomed_picture_keeps_its_zoom_and_place_when_its_new_size_arrives(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    stage.answer("front", WIDER, Ok(picture(128, 128)));
    let middle = stage.bounds("lightbox-picture").center();
    stage.double_click(middle);
    stage.drag(middle, middle + point(px(-40.), px(-30.)));

    let (waiting, asked) = stage.widen(|window| window.visual.debug_bounds("lightbox-drawn"));

    assert_eq!(asked, 1);
    let waiting = waiting.expect("the picture stays");
    assert_eq!(waiting.size.width, px(3000.), "a picture pixel for each of the screen's");
    assert_eq!(stage.bounds("lightbox-drawn"), waiting);
    stage.finish();
}

#[gpui::test]
async fn another_picture_is_fitted(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front", "back"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    stage.double_click(fitted.center());

    stage.input("Press Right", 3, "the new name, its picture and the strip", |window| {
        window.shortcut("right");
    });
    assert_eq!(stage.bounds("lightbox-drawn"), stage.bounds("lightbox-picture"));
    stage.finish();
}
