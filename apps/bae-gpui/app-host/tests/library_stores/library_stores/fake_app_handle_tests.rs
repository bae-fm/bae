use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumHeadDetail, BridgeAlbumsList, BridgeAlbumsListRows,
    BridgeError, BridgeLibraryBrowseSection, BridgeSortCriterion, BridgeSortDirection,
    BridgeSortField, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGrouping, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, UnansweredCount};
use bae_gpui_fake_core::{
    fake_album_page, FakeAlbumBrowse, FakeBridgeHost, FakeLibrary, OwedAnswers,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

fn pull<V: Send + 'static>(
    source: Arc<PulledValues<V>>,
    line: OwedAnswers,
    cx: &TestAppContext,
) -> Result<V, bae_gpui_bae_kit::BridgeError> {
    struct Read<V> {
        subscription: ScreenSubscription,
        answer: Option<Result<V, bae_gpui_bae_kit::BridgeError>>,
    }

    let settling = cx.update(|cx| Settling::install(cx, line));
    let count = UnansweredCount::default();
    let read = cx.update(|cx| {
        cx.new(|cx| {
            let mut subscription = ScreenSubscription::default();
            subscription.start(
                source,
                &count,
                cx,
                |read: &mut Read<V>, answer| read.answer = Some(answer),
                |error| panic!("{error}"),
            );
            Read { subscription, answer: None }
        })
    });
    settling.wait(cx, |_| count.value()).unwrap();
    let answer = cx.update(|cx| {
        read.update(cx, |read, _| {
            drop(read.subscription.stop());
            read.answer.take().unwrap()
        })
    });
    settling.wait(cx, |_| count.value()).unwrap();
    answer
}

#[gpui::test]
fn the_albums_area_answers_its_rows(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeAlbumBrowse::new(
        line.clone(),
        |_| BridgeAlbumsListRows::Albums { rows: Vec::new() },
        Vec::new(),
    );
    let grid = fake.album_list(Vec::new(), AlbumGrouping { by_artist: false });
    let answer = pull((grid.view)(0, 0).unwrap().values, line, cx).unwrap();
    assert_eq!(answer.start, 0);
    assert!(answer.rows.is_empty());
}

#[gpui::test]
fn album_place_rejects_the_wrong_grid_rows(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeAlbumBrowse::new(
        line.clone(),
        |_| BridgeAlbumsListRows::Artists { rows: Vec::new() },
        Vec::new(),
    );
    let card = AlbumCard { album_id: "album-1".into(), section_id: None };
    let read = fake.album_place_reads(Vec::new(), AlbumGrouping { by_artist: false }, card);
    assert!(pull(read, line, cx).unwrap_err().to_string().contains("wrong row type"));
}

#[gpui::test]
fn album_place_follows_the_requested_artist_section(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let shared = BridgeAlbumAppearance {
        album: fake_album_page("album-1", "release-1").head.album,
        primary_release_unplayable: false,
        display_artist_line: None,
    };
    let sort = vec![BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let expected = sort.clone();
    let fake = FakeAlbumBrowse::new(
        line.clone(),
        move |list| {
            let rows = match list {
                BridgeAlbumsList::AlbumGrid { sort, group_by_artist: true } if sort == expected => {
                    vec![shared.clone(), shared.clone()]
                }
                _ => vec![shared.clone()],
            };
            BridgeAlbumsListRows::Albums { rows }
        },
        ["first", "second"]
            .into_iter()
            .enumerate()
            .map(|(position, id)| BridgeLibraryBrowseSection {
                id: id.into(),
                title: id.into(),
                image: None,
                first_position: position as u64,
                album_count: 1,
                artist_lines: vec![false],
            })
            .collect(),
    );
    let card = AlbumCard { album_id: "album-1".into(), section_id: Some("second".into()) };
    let read = fake.album_place_reads(sort, AlbumGrouping { by_artist: true }, card);
    let place = pull(read, line, cx).unwrap().unwrap();
    assert_eq!(place.position, 1);
    assert_eq!(place.section_id.as_deref(), Some("second"));
}

#[gpui::test]
fn refused_album_head_writes_arrive_in_order_and_reach_their_callers(cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    let line = host.line.clone();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let refusal = BridgeError::internal("The fixture refused the write");
    let mut fixture = FakeLibrary::new("library-1");
    fixture.config_edit = Err(refusal.clone());
    let handle = host.prepared(Arc::new(fixture)).open(false).unwrap();
    let library = Library::new(handle, Arc::new(RecordingBugReporter::default()));
    let writes = || {
        line.calls()
            .into_iter()
            .filter(|call| call.name == "set_album_head_detail")
            .map(|call| call.arguments)
            .collect::<Vec<_>>()
    };

    let executor = cx.foreground_executor().clone();
    let first =
        executor.spawn(library.set_album_head_detail(BridgeAlbumHeadDetail::Less, || false));
    let second =
        executor.spawn(library.set_album_head_detail(BridgeAlbumHeadDetail::More, || false));
    cx.run_until_parked();
    assert_eq!(writes(), ["Less"]);

    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(writes(), ["Less", "More"]);
    assert_eq!(executor.block_test(first), Err(refusal.clone()));
    assert_eq!(executor.block_test(second), Err(refusal));
}
