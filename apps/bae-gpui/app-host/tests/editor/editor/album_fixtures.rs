//! An album picker over a fake form, with an album search whose answers a test gives.

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    BridgeAlbumLine, BridgeAlbumPick, BridgeAlbumSearchResult, BridgeCreditLine,
    BridgeCreditedName, BridgeDraftAlbum, BridgeListRows, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{album_search_rows, ReleaseFormChange};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_fake_core::{FakeReleaseEditSnapshot, PullQueue};
use bae_gpui_release_editing::{AlbumPickAction, AlbumSearchServices, GpuiAlbumPicker};
use gpui::{AppContext, Context};

use super::host::{opening, EditorHost};
use crate::component_window::ComponentWindow;

pub(super) const FOUND_TITLE: &str = "Album Title One";
/// The title of the album that the release's records name.
pub(super) const RECORDS_TITLE: &str = "Album Title Two";

fn artist_line(name: &str) -> BridgeCreditLine {
    BridgeCreditLine {
        names: vec![BridgeCreditedName { name: name.into(), join: None, link: None }],
    }
}

/// The library album the search finds.
pub(super) fn found() -> BridgeAlbumSearchResult {
    BridgeAlbumSearchResult {
        id: "album-1".into(),
        title: FOUND_TITLE.into(),
        year: Some(1991),
        artist_line: artist_line("Artist Name"),
        cover: None,
    }
}

/// A library album named by the release's records, with `artist` credited on it.
pub(super) fn untitled(artist: Option<&str>) -> BridgeDraftAlbum {
    let line = BridgeAlbumLine::Untitled { artist_line: artist.map(artist_line) };
    BridgeDraftAlbum::Named { album_id: "album".into(), line }
}

fn change(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    let ReleaseFormChange::Album(pick) = change else {
        panic!("the picker sends an album, not {change:?}");
    };
    form.filed_album = Some(match pick {
        BridgeAlbumPick::New => BridgeDraftAlbum::PickedNew,
        BridgeAlbumPick::Album { album_id } => {
            assert_eq!(*album_id, found().id);
            let line = BridgeAlbumLine::TitleAndPeople {
                title: found().title,
                artist_line: found().artist_line,
            };
            BridgeDraftAlbum::Picked { album_id: album_id.clone(), line }
        }
        BridgeAlbumPick::Records => {
            let line = BridgeAlbumLine::TitleAlone { title: RECORDS_TITLE.into() };
            BridgeDraftAlbum::Named { album_id: "records".into(), line }
        }
    });
}

pub(super) struct AlbumFixture {
    pub(super) window: ComponentWindow<EditorHost<GpuiAlbumPicker>>,
    /// Each text the picker read the albums of.
    pub(super) searched: Rc<RefCell<Vec<String>>>,
    /// The live read of each of those texts, which a test can answer again.
    pub(super) reads: Rc<RefCell<Vec<Arc<PullQueue<BridgeListRows>>>>>,
}

impl AlbumFixture {
    /// Press *Choose another album…*, type `text` and let the search read its albums.
    pub(super) fn search(&mut self, text: &str) {
        self.window.input.click("album-picker");
        self.window.app.settle().unwrap();
        self.window.input.click("menu-line-2");
        self.window.app.settle().unwrap();
        for character in text.chars() {
            self.window.input.type_text(&character.to_string());
        }
        self.window.app.cx.executor().advance_clock(Duration::from_millis(200));
        self.window.app.settle().unwrap();
    }
}

/// The picker of a release filed under `album`, whose library finds [`FOUND_TITLE`] under that
/// text.
pub(super) async fn open(album: BridgeDraftAlbum) -> AlbumFixture {
    let mut form = opening();
    form.filed_album = Some(album.clone());
    let searched: Rc<RefCell<Vec<String>>> = Rc::default();
    let asked = searched.clone();
    let reads: Rc<RefCell<Vec<Arc<PullQueue<BridgeListRows>>>>> = Rc::default();
    let opened = reads.clone();
    let window = EditorHost::open(
        form,
        change,
        move |setup, _, cx| {
            let answers = HashMap::from([(FOUND_TITLE.to_owned(), vec![found()])]);
            let line = setup.line.clone();
            let open = Rc::new(move |text: String| {
                let pages = PullQueue::new(&line, "subscribe_list_page");
                let rows = answers.get(&text).expect("the test answers the text").clone();
                pages.owe(Ok(BridgeListRows::SearchAlbums { rows }));
                asked.borrow_mut().push(text);
                opened.borrow_mut().push(pages.clone());
                let pages = PulledValues::map(pages, std::convert::identity);
                album_search_rows(pages, Arc::new(RecordingBugReporter::default()))
            });
            let services = AlbumSearchServices::new(
                open,
                setup.theme.clone(),
                cx.new(|_| crate::test_strings::strings_in("en-US")),
                setup.unanswered.clone(),
                Rc::new(|error| panic!("A read did not cancel: {error}")),
            );
            let writer = setup.writer.clone();
            let on_pick: AlbumPickAction = Rc::new(move |pick, window, cx| {
                drop(writer.send(move |_| ReleaseFormChange::Album(pick), window, cx));
            });
            GpuiAlbumPicker::new(album, services, setup.stack.clone(), on_pick, cx)
        },
        |picker, form, _, cx: &mut Context<GpuiAlbumPicker>| {
            let album = form.snapshot().filed_album.clone();
            picker.set_album(album.expect("the release files under an album"), cx)
        },
    )
    .await;
    AlbumFixture { window, searched, reads }
}
