//! The grid over the real core and a library of six albums, which counts no
//! work.

use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_album_grid::AlbumGridHost;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::RecordingBugReporter;
use bae_gpui_bae_kit_services::{ImageStore, Library, LibraryHost, LibrarySessionHandle};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fixtures::RealLibraryFixture;
use gpui::{px, size, AnyView, TestAppContext};

use crate::{
    grid_fixture::{HEIGHT, WIDTH},
    grid_window::{open_grid, GridReads, OpeningGrid},
};

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test keeps its sort preferences in its own temporary folder"
)]
async fn the_grid_shows_the_librarys_albums(cx: &mut TestAppContext) {
    // The real core answers from its own threads.
    cx.executor().allow_parking();
    let fixture = RealLibraryFixture::six_albums().await.expect("prepare the real library");
    let host = fixture.host.clone();
    let opening = host.clone().opening();
    let handle = host
        .open_library(fixture.library_id.clone(), false, opening, &cx.executor())
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));
    let preferences = tempfile::tempdir().unwrap();
    let unanswered = UnansweredCount::default();
    let images = ImageStore::new(handle.clone(), cx.executor());
    let reads = GridReads {
        library: Rc::new(Library::new(handle.clone(), Arc::new(RecordingBugReporter::default()))),
        images: images.clone(),
        unanswered: unanswered.clone(),
        grouped: Rc::new(Cell::new(false)),
    };
    let OpeningGrid { slot, window, .. } = cx.update(|cx| {
        // The resize below changes the columns, which would move the cards.
        cx.set_reduce_motion(true);
        open_grid(
            reads,
            preferences.path(),
            |_, _| {
                AlbumGridHost::new(
                    |_, _, _| panic!("no card's menu is chosen from"),
                    |_, _, _, _| -> AnyView { panic!("no album opens") },
                    |error| panic!("{error}"),
                )
            },
            cx,
        )
    });
    let window = window.await.unwrap();
    let mut window = HarnessWindow::new(window.into(), cx);
    window.resize(size(px(WIDTH), px(HEIGHT)));
    window.activate_accessibility();

    // Each answer can start more reads, so this waits until none is owed.
    loop {
        cx.run_until_parked();
        let (revision, pending) = unanswered.snapshot();
        if pending == 0 {
            break;
        }
        unanswered.changed_since(revision).await;
    }
    assert_eq!(images.unanswered_images(), 0);

    let tree = window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    for title in ["Album 05", "Album 04"] {
        assert!(
            nodes.values().any(|node| node["aria"]["label"] == title),
            "no {title}: {tree}\n{}",
            fixture.log_tail()
        );
    }

    window.visual.update(|window, _| window.remove_window());
    cx.run_until_parked();
    drop(slot);
    LibrarySessionHandle::close_library(handle.as_ref(), None).expect("the library closes");
}
