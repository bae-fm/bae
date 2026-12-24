use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_host::{test_strings::english, track_actions::TrackActionsFixture};
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeAlbumDetailRequest, BridgeAlbumRating, BridgeError, BridgeRatingTarget,
};
use bae_gpui_bae_kit_services::{AlbumPageReader, PendingHeart, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{
    fake_album_page, FakeAlbumCommands, FakeAlbums, FakeBridgeHost, FakeLibrary, OwedAnswers,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext, WindowAppearance};

#[gpui::test]
fn a_target_keeps_one_pending_heart_until_the_write_returns(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let failure = BridgeError::internal("The heart write failed");
    let writes = FakeAlbumCommands {
        line: line.clone(),
        write: Some(Err(failure.clone())),
        suggested_name: None,
    };
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let reported = Rc::new(RefCell::new(Vec::new()));
    let pending = cx.new(|_| PendingHeart::default());
    let target = BridgeRatingTarget::Album { id: "album-1".into() };
    pending.update(cx, |pending, cx| {
        let reported = reported.clone();
        pending.choose(
            target.clone(),
            true,
            &writes,
            &count,
            move |error, _| reported.borrow_mut().push(error),
            cx,
        );
        pending.choose(
            target.clone(),
            false,
            &writes,
            &count,
            |_, _| panic!("A second write started before the first returned"),
            cx,
        );
        assert_eq!(pending.choice(&target), Some(true));
        assert_eq!(count.value(), 1);
    });
    settling.wait(cx, |_| 0).unwrap();
    pending.read_with(cx, |pending, _| assert_eq!(pending.choice(&target), None));
    assert_eq!(*reported.borrow(), [failure]);
    assert_eq!(line.calls().iter().filter(|call| call.name == "set_hearted").count(), 1);
    assert_eq!(count.value(), 0);
}

#[gpui::test]
fn a_saved_heart_is_drawn_once(cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    let line = host.line.clone();
    let mut library = FakeLibrary::new("tracks");
    library.album_writes.write = Some(Ok(()));
    let preset = library.seed.as_ref().unwrap().saving.last_save_preset.clone();
    let handle = host.prepared(Arc::new(library)).open(false).unwrap();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let window = cx.add_empty_window();
    let fixture = window.update(|window, cx| {
        let theme = GpuiWindowTheme::fixed(
            GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
            cx,
        );
        let strings = cx.new(|_| english());
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, theme.clone(), strings, true, window, cx));
        TrackActionsFixture::new(handle, preset, stack, theme, window, cx)
    });
    let count = fixture.unanswered.clone();
    let reads = Arc::new(FakeAlbums::new(line.clone()));
    let reader = window.new(|_| {
        AlbumPageReader::new(count.clone(), fixture.strings.clone(), |error| panic!("{error}"))
    });
    let request = BridgeAlbumDetailRequest {
        album_id: "album".into(),
        chosen_release_id: None,
        track_id: None,
    };
    reader.update(window, |reader, cx| reader.show(&*reads, request.clone(), cx));
    let page = fake_album_page("album", "release");
    reads.answer_head(request.album_id.clone(), Some(page.head.clone()));
    reads.answer_release(request.clone(), Some(page.release.clone()));
    reads.answer_choices_and_tracks(&request, Some(&page));
    settling.wait(window, |_| count.value()).unwrap();

    // The heart that the album page's header draws.
    let drawn_heart = |cx: &TestAppContext| {
        cx.read(|cx| {
            let answer = reader.read(cx).state().answer().flatten().expect("the album is read");
            match fixture.actions.shown_album_rating("album", &answer.head.rating, cx) {
                BridgeAlbumRating::Heart { hearted, .. } => hearted,
                rating => panic!("the album is rated by heart, not {rating:?}"),
            }
        })
    };
    assert!(!drawn_heart(window));

    let mut hearted = page.head;
    hearted.rating = BridgeAlbumRating::Heart { hearted: true, hearters: None };
    let answers = reads.clone();
    line.change_on_next_write("set_hearted", move || {
        answers.answer_head(request.album_id, Some(hearted));
    });
    window.update(|window, cx| fixture.actions.set_album_hearted("album", true, window, cx));
    let drawn = line.drawn_at_each_answer(|| {
        window.run_until_parked();
        drawn_heart(window)
    });
    assert!(drawn.iter().all(|hearted| *hearted), "{drawn:?}");
    assert_eq!(line.calls().iter().filter(|call| call.name == "set_hearted").count(), 1);
    assert_eq!(count.value(), 0);
}
