use std::{cell::RefCell, future, rc::Rc};

use bae_gpui_bae_kit::{BridgeError, BridgeTrackList};
use bae_gpui_bae_kit_services::{PickedTracks, TrackListReads};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeTrackLists, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn sets_membership(cx: &mut TestAppContext) {
    let picked = cx.new(|_| PickedTracks::default());
    picked.update(cx, |picked, cx| {
        picked.set("b".into(), true, cx);
        picked.set("d".into(), true, cx);
        assert_eq!(picked.targets("b"), ["b", "d"]);
        picked.set("b".into(), false, cx);
        assert_eq!(picked.ids().iter().cloned().collect::<Vec<_>>(), ["d"]);
    });
}

#[gpui::test]
fn extends_over_the_range(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let picked = cx.new(|_| PickedTracks::default());
    let reads = FakeTrackLists {
        line: line.clone(),
        range: Ok(vec!["b".into(), "c".into(), "d".into()]),
        ordered: Err(BridgeError::internal("The test did not request ordering")),
        resolved: Err(BridgeError::internal("The test did not resolve a drag")),
    };
    picked.update(cx, |picked, cx| {
        picked.set("b".into(), true, cx);
        picked.extend(
            "d".into(),
            |from, to| reads.track_ids_between(BridgeTrackList::Release, from, to),
            &count,
            |error, _| panic!("{error}"),
            cx,
        );
    });
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(count.value(), 0);
    assert_eq!(line.calls(), [RecordedCall::new("track_ids_between", "Release, b, d")]);
    picked.read_with(cx, |picked, _| {
        assert_eq!(picked.targets("b"), ["b", "c", "d"]);
        assert_eq!(picked.anchor().map(String::as_str), Some("b"));
    });
}

#[gpui::test]
fn extends_with_no_anchor(cx: &mut TestAppContext) {
    let picked = cx.new(|_| PickedTracks::default());
    let count = UnansweredCount::default();
    picked.update(cx, |picked, cx| {
        picked.extend(
            "c".into(),
            |_, _| -> future::Ready<_> { panic!("A range requires an anchor") },
            &count,
            |error, _| panic!("{error}"),
            cx,
        );
        assert_eq!(picked.ids().iter().cloned().collect::<Vec<_>>(), ["c"]);
        assert_eq!(picked.anchor().map(String::as_str), Some("c"));
        assert_eq!(count.value(), 0);
    });
}

#[gpui::test]
fn failed_range_read_picks_nothing(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line));
    let count = UnansweredCount::default();
    let picked = cx.new(|_| PickedTracks::default());
    let reported = Rc::new(RefCell::new(Vec::new()));
    picked.update(cx, |picked, cx| {
        picked.set("b".into(), true, cx);
        let reported = reported.clone();
        picked.extend(
            "d".into(),
            |_, _| future::ready(Err(BridgeError::internal("The range failed"))),
            &count,
            move |error, _| reported.borrow_mut().push(error),
            cx,
        );
    });
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(*reported.borrow(), [BridgeError::internal("The range failed")]);
    picked.read_with(cx, |picked, _| assert_eq!(picked.targets("b"), ["b"]));
}

#[gpui::test]
fn clear_cancels_the_range_read(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line));
    let count = UnansweredCount::default();
    let picked = cx.new(|_| PickedTracks::default());
    picked.update(cx, |picked, cx| {
        picked.set("b".into(), true, cx);
        picked.extend(
            "d".into(),
            |_, _| future::pending(),
            &count,
            |error, _| panic!("{error}"),
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(count.value(), 1);
    picked.update(cx, PickedTracks::clear);
    settling.wait(cx, |_| count.value()).unwrap();
    picked.read_with(cx, |picked, _| assert!(picked.ids().is_empty()));
}

#[gpui::test]
fn clears(cx: &mut TestAppContext) {
    let picked = cx.new(|_| PickedTracks::default());
    picked.update(cx, |picked, cx| {
        picked.set("a".into(), true, cx);
        picked.clear(cx);
        assert!(picked.ids().is_empty());
        assert_eq!(picked.anchor(), None);
    });
}

#[gpui::test]
fn menu_targets(cx: &mut TestAppContext) {
    let picked = cx.new(|_| PickedTracks::default());
    picked.update(cx, |picked, cx| {
        picked.set("a".into(), true, cx);
        assert_eq!(picked.targets("a"), ["a"]);
        picked.set("c".into(), true, cx);
        assert_eq!(picked.targets("c"), ["a", "c"]);
        assert_eq!(picked.targets("b"), ["b"]);
        assert_eq!(picked.ids().iter().cloned().collect::<Vec<_>>(), ["a", "c"]);
    });
}
