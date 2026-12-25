use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_grid::{AlbumOrder, AlbumPlaceReads, AlbumPlaceRequest};
use bae_gpui_bae_kit::{BridgeAlbumPlace, BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGrouping};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

type Reads = Rc<RefCell<Vec<(String, Arc<PullQueue<Option<BridgeAlbumPlace>>>)>>>;

use std::sync::Arc;

fn request(album: &str) -> AlbumPlaceRequest {
    AlbumPlaceRequest {
        order: AlbumOrder { sort: Vec::new(), grouping: AlbumGrouping::default() },
        card: AlbumCard { album_id: album.into(), section_id: None },
    }
}

fn place(position: u64) -> BridgeAlbumPlace {
    BridgeAlbumPlace { position, section_id: None }
}

struct Places {
    settling: Settling,
    count: UnansweredCount,
    opened: Reads,
    reads: Entity<AlbumPlaceReads>,
}

impl Places {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let opened = Reads::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let reads = {
            let opened = opened.clone();
            let count = count.clone();
            cx.new(|_| {
                AlbumPlaceReads::new(
                    move |request| {
                        let read = PullQueue::new(&line, "subscribe_album_place");
                        opened.borrow_mut().push((request.card.album_id.clone(), read.clone()));
                        PulledValues::map(read, std::convert::identity)
                    },
                    count,
                    |error| panic!("{error}"),
                )
            })
        };
        Self { settling, count, opened, reads }
    }

    fn follow(&self, cx: &mut TestAppContext, albums: &[&str]) {
        let wanted: Vec<_> = albums.iter().map(|album| request(album)).collect();
        self.reads.update(cx, |reads, cx| reads.follow(&wanted, cx));
        cx.run_until_parked();
    }

    fn answer(&self, cx: &mut TestAppContext, answer: Result<BridgeAlbumPlace, BridgeError>) {
        let read = self.opened.borrow().last().expect("a read is open").1.clone();
        read.owe(answer.map(Some));
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    /// The position of the latest answer for `album`, or its failure.
    fn latest(
        &self,
        cx: &mut TestAppContext,
        album: &str,
    ) -> Option<Result<Option<u64>, BridgeError>> {
        self.reads.read_with(cx, |reads, _| {
            reads
                .answer(&request(album))
                .cloned()
                .map(|answer| answer.map(|place| place.map(|place| place.position)))
        })
    }

    fn finish(self, cx: &mut TestAppContext) {
        self.follow(cx, &[]);
        cx.run_until_parked();
    }
}

#[gpui::test]
fn two_follows_share_one_read(cx: &mut TestAppContext) {
    let places = Places::new(cx);
    places.follow(cx, &["a", "a"]);
    assert_eq!(places.opened.borrow().len(), 1);
    places.answer(cx, Ok(place(3)));
    assert_eq!(places.latest(cx, "a"), Some(Ok(Some(3))));
    places.finish(cx);
}

#[gpui::test]
fn a_joining_follow_takes_the_last_answer(cx: &mut TestAppContext) {
    let places = Places::new(cx);
    places.follow(cx, &["a"]);
    places.answer(cx, Ok(place(3)));
    places.follow(cx, &["a", "a"]);
    assert_eq!(places.opened.borrow().len(), 1);
    assert_eq!(places.latest(cx, "a"), Some(Ok(Some(3))));
    places.finish(cx);
}

#[gpui::test]
fn a_follow_after_the_last_starts_a_new_read(cx: &mut TestAppContext) {
    let places = Places::new(cx);
    places.follow(cx, &["a"]);
    places.answer(cx, Ok(place(3)));
    places.follow(cx, &[]);
    places.follow(cx, &["a"]);
    assert_eq!(places.opened.borrow().len(), 2);
    assert_eq!(places.latest(cx, "a"), None);
    places.finish(cx);
}

mod an_ended_follow_leaves_the_latest_answer {
    use super::*;

    #[gpui::test]
    fn of_an_album_that_nobody_follows(cx: &mut TestAppContext) {
        let places = Places::new(cx);
        places.follow(cx, &["a"]);
        places.answer(cx, Ok(place(3)));
        places.follow(cx, &[]);
        assert_eq!(places.latest(cx, "a"), None);
        places.finish(cx);
    }

    #[gpui::test]
    fn of_an_album_that_another_follows(cx: &mut TestAppContext) {
        let places = Places::new(cx);
        places.follow(cx, &["a", "a"]);
        places.answer(cx, Ok(place(3)));
        places.follow(cx, &["a"]);
        assert_eq!(places.opened.borrow().len(), 1);
        assert_eq!(places.latest(cx, "a"), Some(Ok(Some(3))));
        places.finish(cx);
    }
}

#[gpui::test]
fn a_joining_follow_takes_the_last_failure(cx: &mut TestAppContext) {
    let places = Places::new(cx);
    let failures = Rc::new(RefCell::new(Vec::new()));
    let seen = failures.clone();
    cx.update(|cx| {
        cx.subscribe(&places.reads, move |_, error: &BridgeError, _| {
            seen.borrow_mut().push(error.clone());
        })
        .detach();
    });
    places.follow(cx, &["a"]);
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    places.answer(cx, Err(failure.clone()));
    places.follow(cx, &["a", "a"]);
    assert_eq!(places.latest(cx, "a"), Some(Err(failure.clone())));
    assert_eq!(*failures.borrow(), [failure]);
    places.finish(cx);
}
