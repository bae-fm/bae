use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_services::LightboxFailure;
use gpui::{AppContext, TestAppContext};

use super::{
    blank_png,
    picture_tiles_tests::{area, key, picture, show, show_at_scale, source, tiles},
    png, Fixture,
};

#[gpui::test]
fn failed_tiles_are_shown_once(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.fake.answer_tile(&picture(), key(0, 0, 0), Err(BridgeError::internal("no tile")));
    f.fake.answer_tile(&picture(), key(0, 1, 0), Ok(png()));
    show(&source, area(0.0, 0.0, 90.0, 10.0), cx);
    f.settle(cx);
    let before = f.line.calls();
    show(&source, area(120.0, 0.0, 10.0, 10.0), cx);
    f.settle(cx);
    assert_eq!(f.line.calls(), before);
    source.read_with(cx, |source, _| {
        assert!(matches!(source.failure(), Some(LightboxFailure::Read(BridgeError::Diagnostic {
            detail, ..
        })) if detail == "no tile"));
    });
}

#[gpui::test]
fn failures_are_told_with_their_cause(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.fake.answer_tile(&picture(), key(0, 0, 0), Err(BridgeError::internal("no tile")));
    show(&source, area(0.0, 0.0, 10.0, 10.0), cx);
    f.settle(cx);
    source.read_with(cx, |source, _| {
        let failure = source.failure().unwrap();
        assert!(matches!(failure, LightboxFailure::Read(BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, detail, .. }) if detail == "no tile"));
        assert!(!failure.offers_retry());
    });
    let fresh = cx.new(|_| {
        let store = f.store.clone();
        bae_gpui_bae_kit_services::PictureTileSource::new(picture(), store, f.report_bug())
    });
    f.fake.answer_tile(&picture(), key(0, 0, 0), Ok(vec![1, 2, 3]));
    show(&fresh, area(0.0, 0.0, 10.0, 10.0), cx);
    f.settle(cx);
    fresh.read_with(cx, |source, _| {
        let failure = source.failure().unwrap();
        assert!(matches!(failure, LightboxFailure::Undecodable(cause) if !cause.is_empty()));
        assert!(!failure.offers_retry());
    });
}

#[gpui::test]
fn cancelled_reads_do_not_fail(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.fake.answer_tile(&picture(), key(0, 0, 0), Err(BridgeError::internal("discarded")));
    f.fake.answer_tile(&picture(), key(0, 1, 0), Ok(png()));
    f.line.hold("picture_tile");
    show(&source, area(0.0, 0.0, 10.0, 10.0), cx);
    cx.run_until_parked();
    assert!(f.line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(f.line.snapshot().pending_calls.len(), 1);
    show(&source, area(60.0, 0.0, 10.0, 10.0), cx);
    f.line.release("picture_tile");
    f.settle(cx);
    source.read_with(cx, |source, _| {
        assert!(source.failure().is_none());
        assert_eq!(source.tiles().count(), 1);
    });
}

#[gpui::test]
fn cancelled_levels_reads_do_not_fail(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    f.fake.answer_levels(&picture(), Err(BridgeError::internal("discarded")));
    let visible = area(0.0, 0.0, 10.0, 10.0);
    f.line.hold("picture_tiles");
    show(&source, visible, cx);
    cx.run_until_parked();
    assert_eq!(f.line.snapshot().pending_calls.len(), 1);
    show_at_scale(&source, 2.0, visible, cx);
    f.settle(cx);
    assert!(source.read_with(cx, |source, _| source.failure().is_none()));
    f.fake.answer_levels(&picture(), Ok(tiles()));
    f.fake.answer_tile(&picture(), key(0, 0, 0), Ok(png()));
    f.line.release("picture_tiles");
    show(&source, visible, cx);
    f.settle(cx);
    source.read_with(cx, |source, _| {
        assert!(source.failure().is_none());
        assert_eq!(source.tiles().count(), 1);
    });
}

#[gpui::test]
fn a_tile_too_large_to_keep_off_screen_is_read_again(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let source = source(&f, cx);
    // 4097 pixels a side decode to more than the 64 MiB of tiles kept off screen.
    f.fake.answer_tile(&picture(), key(0, 0, 0), Ok(blank_png(4097, 4097)));
    let visible = area(0.0, 0.0, 10.0, 10.0);
    show(&source, visible, cx);
    f.settle(cx);
    // At this scale the fitted copy is as sharp as the screen, so the tile leaves it.
    show_at_scale(&source, 2.0, visible, cx);
    f.settle(cx);
    // Any tile shows that the source asks core again.
    f.fake.answer_tile(&picture(), key(0, 0, 0), Ok(png()));
    show(&source, visible, cx);
    f.settle(cx);
    source.read_with(cx, |source, _| assert_eq!(source.tiles().count(), 1));
    assert_eq!(f.line.call_count("picture_tile"), 2);
    let bugs = f.bugs.borrow();
    assert!(
        matches!(&bugs[..], [bug] if bug.starts_with("A picture tile is too large")),
        "{bugs:?}"
    );
}
