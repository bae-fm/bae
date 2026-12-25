use std::future;

use bae_gpui_bae_kit_services::AlbumCard;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_services::album_grid_selection::AlbumGridSelection;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

fn card(album: &str, section: &str) -> AlbumCard {
    AlbumCard { album_id: album.into(), section_id: Some(section.into()) }
}

#[gpui::test]
fn range_is_cores_answer(cx: &mut TestAppContext) {
    let (settling, work) = cx
        .update(|cx| (Settling::install(cx, OwedAnswers::default()), ViewWorkCounter::install(cx)));
    let count = UnansweredCount::default();
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        selection.extend(
            card("album-3", "artist-2"),
            |from, to| {
                assert_eq!(from, card("album-1", "artist-1"));
                assert_eq!(to, card("album-3", "artist-2"));
                future::ready(Ok(vec!["album-1".into(), "album-2".into(), "album-3".into()]))
            },
            &count,
            |error, _| panic!("{error}"),
            cx,
        );
    });
    settling.wait(cx, |_| count.value()).unwrap();
    selection.read_with(cx, |selection, _| {
        assert_eq!(selection.targets("album-1"), ["album-1", "album-2", "album-3"]);
        assert_eq!(selection.anchor(), Some(&card("album-1", "artist-1")));
    });
    WorkBudget::discrete("Pick an album range without a window")
        .allow_draws(0, "The selection model has no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn click_cancels_the_range_read(cx: &mut TestAppContext) {
    let (settling, work) = cx
        .update(|cx| (Settling::install(cx, OwedAnswers::default()), ViewWorkCounter::install(cx)));
    let count = UnansweredCount::default();
    let selection = cx.new(|_| AlbumGridSelection::default());
    let (send, receive) = async_channel::bounded(1);
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        selection.extend(
            card("album-3", "artist-1"),
            |_, _| async move { Ok(receive.recv().await.unwrap()) },
            &count,
            |error, _| panic!("{error}"),
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(count.value(), 1);
    selection.update(cx, |selection, cx| {
        selection.set(card("album-2", "artist-1"), true, cx);
    });
    assert!(matches!(
        send.try_send(vec!["album-3".into()]),
        Ok(()) | Err(async_channel::TrySendError::Closed(_))
    ));
    settling.wait(cx, |_| count.value()).unwrap();
    selection.read_with(cx, |selection, _| {
        assert_eq!(selection.targets("album-1"), ["album-1", "album-2"]);
        assert_eq!(selection.anchor(), Some(&card("album-2", "artist-1")));
    });
    WorkBudget::discrete("Cancel an album range without a window")
        .allow_draws(0, "The selection model has no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn prune_removes_only_missing(cx: &mut TestAppContext) {
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        selection.set(card("album-2", "artist-1"), true, cx);
        selection.set(card("album-3", "artist-1"), true, cx);
        selection.remove_missing(&["album-2".into()], cx);
        assert!(selection.ids().iter().eq(["album-1", "album-3"]));
        assert_eq!(selection.anchor(), Some(&card("album-3", "artist-1")));
        selection.remove_missing(&["album-3".into()], cx);
        assert!(selection.ids().iter().eq(["album-1"]));
        assert_eq!(selection.anchor(), None);
    });
}

#[gpui::test]
fn membership_commands_are_idempotent(cx: &mut TestAppContext) {
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        selection.set(card("album-1", "artist-2"), true, cx);
        assert_eq!(selection.ids().len(), 1);
        assert_eq!(selection.anchor(), Some(&card("album-1", "artist-2")));
        selection.set(card("album-2", "artist-1"), true, cx);
        assert!(selection.ids().iter().eq(["album-1", "album-2"]));
        assert_eq!(selection.anchor(), Some(&card("album-2", "artist-1")));
        selection.set(card("album-1", "artist-2"), false, cx);
        selection.set(card("album-1", "artist-2"), false, cx);
        assert!(selection.ids().iter().eq(["album-2"]));
        assert_eq!(selection.anchor(), Some(&card("album-1", "artist-2")));
    });
}

#[gpui::test]
fn no_anchor_selects_target(cx: &mut TestAppContext) {
    let count = UnansweredCount::default();
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        let target = card("album-1", "artist-2");
        selection.extend(
            target.clone(),
            |_, _| -> future::Ready<_> { panic!("A range requires an anchor") },
            &count,
            |error, _| panic!("{error}"),
            cx,
        );
        assert_eq!(selection.ids().len(), 1);
        assert!(selection.ids().contains("album-1"));
        assert_eq!(selection.anchor(), Some(&target));
    });
}

#[gpui::test]
fn failed_range_read_reports(cx: &mut TestAppContext) {
    use bae_gpui_bae_kit::BridgeError;
    use std::{cell::RefCell, rc::Rc};

    let settling = cx.update(|cx| Settling::install(cx, OwedAnswers::default()));
    let count = UnansweredCount::default();
    let reported = Rc::new(RefCell::new(Vec::new()));
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        let reported = reported.clone();
        selection.extend(
            card("album-2", "artist-1"),
            |_, _| future::ready(Err(BridgeError::internal("The album range failed"))),
            &count,
            move |error, _| reported.borrow_mut().push(error),
            cx,
        );
    });
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(*reported.borrow(), [BridgeError::internal("The album range failed")]);
    selection.read_with(cx, |selection, _| assert_eq!(selection.targets("album-1"), ["album-1"]));
}

#[gpui::test]
fn clear_empties(cx: &mut TestAppContext) {
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        selection.clear(cx);
        assert!(selection.ids().is_empty());
        assert_eq!(selection.anchor(), None);
    });
}

#[gpui::test]
fn targets_the_selection(cx: &mut TestAppContext) {
    menu_targets("album-2", &["album-1", "album-2"], true, cx);
}

#[gpui::test]
fn targets_non_member(cx: &mut TestAppContext) {
    menu_targets("album-3", &["album-3"], true, cx);
}

#[gpui::test]
fn targets_single_selection(cx: &mut TestAppContext) {
    menu_targets("album-1", &["album-1"], false, cx);
}

fn menu_targets(card_id: &str, expected: &[&str], picks_two: bool, cx: &mut TestAppContext) {
    let selection = cx.new(|_| AlbumGridSelection::default());
    selection.update(cx, |selection, cx| {
        selection.set(card("album-1", "artist-1"), true, cx);
        if picks_two {
            selection.set(card("album-2", "artist-1"), true, cx);
        }
        assert_eq!(selection.targets(card_id), expected);
    });
}
