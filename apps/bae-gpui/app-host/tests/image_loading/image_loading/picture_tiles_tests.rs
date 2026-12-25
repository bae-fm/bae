use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgePictureTiles, BridgeRemoteImageSet, BridgeTileLevel,
};
use bae_gpui_bae_kit_services::{PictureTileGrid, PictureTileKey, PictureTileSource};
use bae_gpui_fake_core::FakeImages;
use gpui::{point, px, size, AppContext, Bounds, Entity, Pixels, TestAppContext};

use super::{png, Fixture};

pub(super) fn tiles() -> BridgePictureTiles {
    BridgePictureTiles {
        tile_edge: 512,
        levels: [(6000_u32, 4000_u32), (3000, 2000), (1500, 1000), (750, 500), (375, 250)]
            .into_iter()
            .map(|(width, height)| BridgeTileLevel {
                width,
                height,
                columns: width.div_ceil(512),
                rows: height.div_ceil(512),
            })
            .collect(),
    }
}

fn grid(tiles: &BridgePictureTiles) -> PictureTileGrid<'_> {
    PictureTileGrid { tiles, size: size(px(600.0), px(400.0)), copy_pixels: 1200 }
}

pub(super) fn area(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
}

pub(super) fn key(level: u32, x: u32, y: u32) -> PictureTileKey {
    PictureTileKey { level, x, y }
}

#[test]
fn level_matches_the_screens_pixels() {
    let tiles = tiles();
    let grid = grid(&tiles);
    assert_eq!(grid.level(2.0), 2);
    assert_eq!(grid.level(8.0), 0);
    assert_eq!(grid.level(4.0), 1);
    assert_eq!(grid.level(64.0), 0);
}

#[test]
fn levels_finer_than_the_copy() {
    let tiles = tiles();
    let grid = grid(&tiles);
    assert_eq!(grid.drawn_levels().collect::<Vec<_>>(), [2, 1, 0]);
    let sharp = PictureTileGrid { copy_pixels: 6000, ..grid };
    assert_eq!(sharp.drawn_levels().count(), 0);
}

#[test]
fn tile_rects() {
    let tiles = tiles();
    let grid = grid(&tiles);
    let first = grid.rect(key(0, 0, 0));
    assert_eq!(first.origin, point(px(0.0), px(0.0)));
    assert!((f32::from(first.size.width) - 51.2).abs() < 0.001);
    assert!((f32::from(first.size.height) - 51.2).abs() < 0.001);
    let last = grid.rect(key(0, 11, 7));
    assert!((f32::from(last.size.width) - 36.8).abs() < 0.001);
    assert!((f32::from(last.origin.x + last.size.width) - 600.0).abs() < 0.001);
    assert!((f32::from(last.origin.y + last.size.height) - 400.0).abs() < 0.001);
}

#[test]
fn keys_in_an_area() {
    let tiles = tiles();
    let grid = grid(&tiles);
    assert_eq!(
        grid.keys(0, area(50.0, 0.0, 60.0, 10.0)),
        [key(0, 0, 0), key(0, 1, 0), key(0, 2, 0)]
    );
    assert_eq!(grid.keys(4, area(-100.0, -100.0, 1000.0, 1000.0)), [key(4, 0, 0)]);
    assert!(grid.keys(0, area(700.0, 0.0, 10.0, 10.0)).is_empty());
}

pub(super) fn picture() -> BridgeCoverImageSource {
    BridgeCoverImageSource::Remote {
        image: BridgeRemoteImageSet {
            url: "https://images.example/front.png".into(),
            downscaled: Vec::new(),
        },
    }
}

pub(super) fn source(f: &Fixture, cx: &TestAppContext) -> Entity<PictureTileSource<FakeImages>> {
    let picture = picture();
    f.fake.answer_levels(&picture, Ok(tiles()));
    cx.update(|cx| cx.new(|_| PictureTileSource::new(picture, f.store.clone())))
}

pub(super) fn show_at_scale(
    source: &Entity<PictureTileSource<FakeImages>>,
    scale: f32,
    visible: Bounds<Pixels>,
    cx: &TestAppContext,
) {
    cx.update(|cx| {
        source.update(cx, |source, cx| {
            source.show(size(px(600.0), px(400.0)), 1200, scale, visible, cx);
        });
    });
}

pub(super) fn show(
    source: &Entity<PictureTileSource<FakeImages>>,
    visible: Bounds<Pixels>,
    cx: &TestAppContext,
) {
    show_at_scale(source, 8.0, visible, cx);
}

#[gpui::test]
fn reads_keep_the_app_unsettled(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.fake.answer_tile(&picture(), key(2, 0, 0), Ok(png()));
    let tiles = |cx: &TestAppContext| source.read_with(cx, |source, _| source.tiles().count());
    show_at_scale(&source, 2.1, area(0.0, 0.0, 10.0, 10.0), cx);
    // The levels' read has yet to run.
    assert_eq!(f.store.unanswered_images(), 1);
    cx.run_until_parked();
    assert_eq!((f.store.unanswered_images(), f.line.snapshot().images_owed), (1, 1));
    assert!(f.line.hand_on_next());
    cx.run_until_parked();
    assert_eq!((f.store.unanswered_images(), f.line.snapshot().images_owed), (1, 1));
    assert!(f.line.hand_on_next());
    // A picture worker decodes the tile, and the app stays unsettled until the
    // tile is drawn.
    f.settle(cx);
    assert_eq!((tiles(cx), f.store.unanswered_images()), (1, 0));
}

#[gpui::test]
fn leaving_tiles_stop_their_reads(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.line.hold("picture_tile");
    let visible = area(0.0, 0.0, 90.0, 10.0);
    show_at_scale(&source, 2.0, visible, cx);
    cx.run_until_parked();
    assert!(f.line.calls().is_empty());
    show(&source, visible, cx);
    cx.run_until_parked();
    assert!(f.line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(f.line.snapshot().pending_calls.len(), 2);
    show(&source, area(0.0, 0.0, 10.0, 10.0), cx);
    cx.run_until_parked();
    let calls = f.line.snapshot().pending_calls;
    assert_eq!(calls.len(), 1);
    assert!(calls[0].arguments.contains("x: 0"));
    drop(source);
    f.settle(cx);
    assert!(f.line.snapshot().pending_calls.is_empty());
}

#[gpui::test]
fn arrived_tiles_are_kept(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.fake.answer_tile(&picture(), key(2, 0, 0), Ok(png()));
    f.fake.answer_tile(&picture(), key(0, 0, 0), Ok(png()));
    let left = area(0.0, 0.0, 10.0, 10.0);
    show_at_scale(&source, 2.1, left, cx);
    f.settle(cx);
    assert_eq!(source.read_with(cx, |source, _| source.tiles().count()), 1);

    f.line.hold("picture_tile");
    show(&source, left, cx);
    cx.run_until_parked();
    assert_eq!(source.read_with(cx, |source, _| source.tiles().count()), 1);
    f.line.release("picture_tile");
    f.settle(cx);
    assert_eq!(source.read_with(cx, |source, _| source.tiles().count()), 2);
    show(&source, left, cx);
    f.settle(cx);
    assert_eq!(f.line.calls().iter().filter(|call| call.name == "picture_tile").count(), 2);
}

#[gpui::test]
fn tiles_on_screen_outlast_memory_pressure(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    for x in [0, 1] {
        f.fake.answer_tile(&picture(), key(0, x, 0), Ok(png()));
    }
    let left = area(0.0, 0.0, 10.0, 10.0);
    show(&source, area(0.0, 0.0, 90.0, 10.0), cx);
    f.settle(cx);
    assert_eq!(source.read_with(cx, |source, _| source.tiles().count()), 2);
    show(&source, left, cx);
    source.update(cx, |source, _| source.release_offscreen());
    // The tile that stays is the one on screen, at the picture's left edge.
    let left_edges = source.read_with(cx, |source, _| {
        source.tiles().map(|(rect, _)| rect.origin.x).collect::<Vec<_>>()
    });
    assert_eq!(left_edges, [px(0.0)]);
    show(&source, area(0.0, 0.0, 90.0, 10.0), cx);
    f.settle(cx);
    let calls = f.line.calls();
    let reads: Vec<_> = calls.iter().filter(|call| call.name == "picture_tile").collect();
    assert_eq!(reads.len(), 3);
    // The third read is of the released tile, so the source kept the one on screen.
    assert!(reads[2].arguments.ends_with(&format!("{:?}", key(0, 1, 0))), "{}", reads[2]);
}
