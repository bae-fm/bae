//! Each add to the queue publishes how many tracks core added, which the Queue button's badge
//! shows.

use std::{cell::RefCell, num::NonZeroU32, rc::Rc, sync::Arc};

use bae_gpui_app_host::component_window::ComponentWindow;
use bae_gpui_app_host::{track_actions::TrackActionsFixture, FakeApp};
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeTrackList,
};
use bae_gpui_bae_kit_services::{PreparedLibrary, QueueItemsAdded};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_library_kit::QueueActions;
use gpui::{div, AppContext, Context, IntoElement, Render, TestAppContext, Window};

/// A window that draws nothing, which the track actions send from.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The counts published for an add to the queue, an add next and an insert, while core takes
/// `taken` tracks of each.
async fn published(taken: Option<NonZeroU32>) -> Vec<u32> {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut fake = FakeLibrary::new("tracks");
    fake.queue_add = Some(Ok(taken));
    let preset = fake.seed.as_ref().expect("a seeded library").saving.last_save_preset.clone();
    let handle = app.host.prepared(Arc::new(fake)).open(false).expect("the library opens");
    let counts = Rc::<RefCell<Vec<u32>>>::default();
    let added = counts.clone();
    let made = Rc::new(RefCell::new(None));
    let parts = made.clone();
    let mut window = ComponentWindow::open_in(app, move |window, cx| {
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let theme = GpuiWindowTheme::fixed(theme, cx);
        let strings = bae_gpui_test_support::test_strings::english().into_entity(cx);
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, theme.clone(), strings, true, window, cx));
        let fixture = TrackActionsFixture::new(handle, preset, stack, theme, window, cx);
        cx.subscribe(&fixture.playback_store, move |_, _, event: &QueueItemsAdded, _| {
            added.borrow_mut().push(event.0.get())
        })
        .detach();
        let queue = QueueActions::new(
            fixture.library.clone(),
            fixture.ui.clone(),
            fixture.strings.clone(),
            fixture.playback_store.clone(),
            fixture.drags.clone(),
            fixture.unanswered.clone(),
        );
        parts.replace(Some((fixture.actions.clone(), queue)));
        Blank
    })
    .await;
    let (actions, queue) = made.take().expect("the window made its actions");
    let tracks = || ["a", "b", "c"].map(str::to_owned).to_vec();
    window.update("Add to the queue", |_, window, cx| {
        actions.add_to_queue(BridgeTrackList::Release, tracks(), window, cx)
    });
    window.update("Play the same tracks next", |_, window, cx| {
        actions.add_next(BridgeTrackList::Release, tracks(), window, cx)
    });
    window.update("Insert the same tracks in the queue", |_, window, cx| {
        queue.insert_tracks(tracks(), 1, window, cx)
    });
    // The actions keep the library's playlist reads open.
    drop((actions, queue));
    window.finish();
    counts.take()
}

/// Adds of the same number of tracks each show their own badge.
#[gpui::test]
async fn add_counts_reach_the_badge(_cx: &mut TestAppContext) {
    assert_eq!(published(NonZeroU32::new(3)).await, [3, 3, 3]);
}

#[gpui::test]
async fn an_add_of_no_track_publishes_nothing(_cx: &mut TestAppContext) {
    assert_eq!(published(None).await, Vec::<u32>::new());
}
