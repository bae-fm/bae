//! Selecting and copying the text in the picture.

use std::time::Duration;

use bae_gpui_bae_kit::{theme::AccentChoice, BridgeArtworkUnreadable};
use bae_gpui_services::artwork::ReadLine;
use gpui::{
    point, px, size, Background, Bounds, ClipboardItem, DevicePixels, Modifiers, Pixels, Point,
    TestAppContext,
};

use super::{presses, Fixture, Stage, PIXELS};
use crate::{
    component_window::{apart, dark_theme},
    lightbox_pick_list::picture,
};

/// Two lines of text across the middle of a raster: "SIDE ONE" a quarter down it and "SIDE TWO"
/// half down it, each character a tenth of its width.
fn two_lines(width: u32, height: u32) -> Vec<ReadLine> {
    let line = |words: &str, top: u32| {
        let character = |at: u32, character: char| {
            let left = width * (at + 1) / 10;
            let right = width * (at + 2) / 10;
            let place = Bounds::new(
                point(DevicePixels(left as i32), DevicePixels(top as i32)),
                size(DevicePixels((right - left) as i32), DevicePixels(height as i32 / 8)),
            );
            (character, place)
        };
        words.chars().zip(0..).map(|(c, at)| character(at, c)).collect()
    };
    vec![line("SIDE ONE", height / 4), line("SIDE TWO", height / 2)]
}

/// The place in `shown`, the box a raster was read from, of the middle of the character `at` of
/// line `line` of [`two_lines`].
fn character(shown: Bounds<Pixels>, line: usize, at: usize) -> Point<Pixels> {
    let down = [0.25, 0.5][line] + 1. / 16.;
    let across = (at as f32 + 1.5) / 10.;
    shown.origin + point(shown.size.width * across, shown.size.height * down)
}

impl Stage {
    /// Drag from `from` to `to`, then press the copy shortcut and give what it copied.
    fn select(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        let window = &mut self.layer.component.input.visual;
        window.write_to_clipboard(ClipboardItem::new_string("Before".into()));
        self.drag(from, to);
        self.input("Copy", 1, "the clipboard changes and the window does not", |window| {
            window.shortcut("secondary-c");
        });
        let copied = self.layer.component.input.visual.read_from_clipboard();
        copied.and_then(|item| item.text()).expect("the clipboard holds text")
    }

    /// How many selection marks the window paints.
    fn marks(&mut self) -> usize {
        let fill =
            Background::from(dark_theme(AccentChoice::Mint).on_stage().accent().opacity(0.25));
        self.layer.component.input.visual.update(|window, _| {
            window.painted_quads().iter().filter(|quad| quad.background == fill).count()
        })
    }

    /// Let `time` pass, and settle what it starts.
    fn pass(&mut self, time: Duration) {
        self.layer.component.app.cx.executor().advance_clock(time);
        self.settle();
    }
}

#[gpui::test]
async fn a_drag_on_recognized_text_selects_it_and_copy_copies_it(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(&["front"], None).await;
    stage.text_reader().answer(|width, height| Ok(two_lines(width, height)));
    stage.change(Fixture::open);
    assert_eq!(stage.text_reader().rasters(), [(64, 64)], "the fitted copy is read");
    let fitted = stage.bounds("lightbox-picture");
    assert_eq!(stage.marks(), 0);

    let copied = stage.select(character(fitted, 0, 5), character(fitted, 0, 7));
    assert_eq!(copied, "ONE");
    assert_eq!(stage.marks(), 1);
    let copied = stage.select(character(fitted, 0, 5), character(fitted, 1, 3));
    assert_eq!(copied, "ONE\nSIDE");
    assert_eq!(stage.marks(), 2);
    assert_eq!(stage.told().1, 0, "a drag on text is not a click beside the picture");
    stage.finish();
}

#[gpui::test]
async fn a_zoomed_picture_is_read_once_it_rests_and_its_tiles_are_here(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(&["front"], None).await;
    stage.text_reader().answer(|width, height| Ok(two_lines(width, height)));
    stage.change(Fixture::open);
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    let (line, reader) = (stage.layer.component.app.host.line.clone(), stage.text_reader());
    let why = "two presses, two releases, the levels, the rest, the tile and the reading";
    stage.input("Double-click before the tile is here", 8, why, |window| {
        line.hold("picture_tile");
        presses(window, middle);
        window.visual.run_until_parked();
        // The levels arrive and grow the picture, while the tile stays held.
        while line.hand_on_next() {
            window.visual.run_until_parked();
        }
        let grown = window.visual.debug_bounds("lightbox-drawn").expect("a picture");
        assert_eq!(grown.size.width, px(3000.));
        window.visual.executor().advance_clock(Duration::from_millis(300));
        window.visual.run_until_parked();
        assert_eq!(reader.rasters(), [(64, 64)], "a rested picture waits for its tiles");
        line.release("picture_tile");
    });
    let shown = stage.bounds("lightbox-picture");
    let screen = (f32::from(shown.size.width) as u32, f32::from(shown.size.height) as u32);
    assert_eq!(stage.text_reader().rasters(), [(64, 64), screen], "what is on screen is read");

    stage.scroll(middle, point(px(-30.), px(-20.)), Modifiers::none(), 1);
    stage.pass(Duration::from_millis(200));
    stage.scroll(middle, point(px(-30.), px(-20.)), Modifiers::none(), 1);
    stage.pass(Duration::from_millis(200));
    assert_eq!(stage.text_reader().rasters().len(), 2, "the rest counts from the last pan");
    stage.pass(Duration::from_millis(100));
    assert_eq!(stage.text_reader().rasters(), [(64, 64), screen, screen]);

    let zoomed = stage.bounds("lightbox-drawn");
    let copied = stage.select(character(shown, 0, 0), character(shown, 0, 3));
    assert_eq!(copied, "SIDE");
    assert_eq!(stage.bounds("lightbox-drawn"), zoomed, "a drag on text pans nothing");

    let beside = character(shown, 1, 0) + point(px(0.), shown.size.height / 4.);
    stage.drag(beside, beside + point(px(30.), px(20.)));
    let panned = stage.bounds("lightbox-drawn");
    assert!(apart(panned.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{panned:?}");
    stage.finish();
}

#[gpui::test]
async fn a_picture_whose_text_cannot_be_read_has_none_to_select(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(&["front"], None).await;
    stage.text_reader().answer(|_, _| {
        Err(BridgeArtworkUnreadable::Unreadable { detail: "a test failed the read".to_owned() })
    });
    stage.change(Fixture::open);
    let bugs = stage.bugs();
    assert_eq!(bugs.len(), 1, "{bugs:?}");
    assert!(bugs[0].contains("a test failed the read"), "{bugs:?}");
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    stage.double_click(fitted.center());
    let zoomed = stage.bounds("lightbox-drawn");

    let from = character(fitted, 0, 0);
    stage.drag(from, from + point(px(30.), px(20.)));
    let dragged = stage.bounds("lightbox-drawn");
    assert!(apart(dragged.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{dragged:?}");
    assert!(stage.has("lightbox-picture") && !stage.has("lightbox-retry"));
    stage.finish();
}

#[gpui::test]
async fn a_zoomed_screen_that_cannot_be_read_has_no_text_to_select(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(&["front"], None).await;
    stage.text_reader().answer(|width, height| match (width, height) {
        (64, 64) => Ok(two_lines(width, height)),
        _ => {
            Err(BridgeArtworkUnreadable::Unreadable { detail: "a test failed the read".to_owned() })
        }
    });
    stage.change(Fixture::open);
    let fitted = stage.bounds("lightbox-picture");
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    stage.double_click(fitted.center());
    // Until the screen is read, the fitted copy's text stands in the zoomed picture.
    let zoomed = stage.bounds("lightbox-drawn");
    let (from, to) = (character(zoomed, 1, 3), character(zoomed, 1, 4));
    assert_eq!(stage.select(from, to), "E ");
    assert_eq!(stage.marks(), 1);
    assert_eq!(stage.text_reader().rasters().len(), 1);

    stage.pass(Duration::from_millis(300));
    assert_eq!(stage.text_reader().rasters().len(), 2, "what is on screen is read");
    assert_eq!(stage.bugs().len(), 1);
    assert_eq!(stage.marks(), 0, "the selection goes with the text");

    stage.drag(from, from + point(px(30.), px(20.)));
    let dragged = stage.bounds("lightbox-drawn");
    assert!(apart(dragged.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{dragged:?}");
    stage.finish();
}
