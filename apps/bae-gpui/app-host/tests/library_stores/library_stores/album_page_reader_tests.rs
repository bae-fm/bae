use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeAlbumDetailRequest, BridgeError,
};
use bae_gpui_bae_kit_services::{AlbumGone, AlbumPageReader};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{fake_album_page, FakeAlbums, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

fn request(release: &str) -> BridgeAlbumDetailRequest {
    BridgeAlbumDetailRequest {
        album_id: "album".into(),
        chosen_release_id: Some(release.into()),
        track_id: None,
    }
}

#[gpui::test]
fn discards_old_release_answers_and_retries_the_current_request(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
    let count = UnansweredCount::default();
    let reads = FakeAlbums::new(line.clone());
    let strings = cx.new(|_| {
        Strings::new(
            LocalePreferences { languages: vec!["en".into()], ..Default::default() }.resolve(),
            MessageBugs::new(|message| panic!("{message}")),
        )
    });
    let reader =
        cx.new(|_| AlbumPageReader::new(count.clone(), strings, |error| panic!("{error}")));
    let gone = Rc::new(Cell::new(0));
    let heard = gone.clone();
    cx.update(|cx| {
        cx.subscribe(&reader, move |_, _: &AlbumGone, _| heard.set(heard.get() + 1)).detach();
    });

    let old = request("old");
    let current = request("current");
    reader.update(cx, |reader, cx| reader.show(&reads, old.clone(), cx));
    reader.update(cx, |reader, cx| reader.show(&reads, current.clone(), cx));
    reads.answer_head(old.album_id.clone(), Some(fake_album_page("album", "old").head));
    reads.answer_release(old, Some(fake_album_page("album", "old").release));
    reads.answer_choices_and_tracks(&current, None);
    reads.answer_release(current.clone(), None);
    settling.wait(cx, |_| count.value()).unwrap();
    reader.read_with(cx, |reader, _| assert_eq!(reader.state().answer(), None));
    assert_eq!(gone.get(), 1, "the reads answered that there is no such album");

    assert_eq!(
        line.calls().iter().filter(|call| call.name == "subscribe_album_release").count(),
        1
    );

    reads.answer_release_failure(BridgeError::internal("The release read failed"));
    settling.wait(cx, |_| count.value()).unwrap();
    reader.read_with(cx, |reader, _| assert!(reader.state().error().is_some()));

    reader.update(cx, |reader, cx| reader.retry(&reads, cx));
    let page = fake_album_page("album", "current");
    reads.answer_head(current.album_id.clone(), Some(page.head.clone()));
    reads.answer_choices_and_tracks(&current, Some(&page));
    reads.answer_release(current, Some(page.release.clone()));
    settling.wait(cx, |_| count.value()).unwrap();
    reader.read_with(cx, |reader, _| {
        assert_eq!(reader.state().answer(), Some(Some(&page)));
        assert!(reader.state().error().is_none());
    });

    WorkBudget::discrete("Read an album without a window")
        .allow_draws(0, "The album reader has no window")
        .check(&work.take())
        .unwrap();
}
