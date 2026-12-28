use std::sync::Arc;

use bae_gpui_app_host::answer::answer_of;
use bae_gpui_bae_kit::{BridgeError, BridgePictureFit, BridgePictureTurn};
use bae_gpui_bae_kit_services::{ImageFailure, ImageStore};
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use gpui::TestAppContext;

use super::{cover, png, Fixture};

#[gpui::test]
fn registers_before_yielding(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    let request = f.store.request(image, 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    assert_eq!(f.store.unanswered_images(), 1);
    assert!(f.line.calls().is_empty());
    drop(request);
    f.settle(cx);
    assert!(f.line.calls().is_empty());
}

#[gpui::test]
fn unanswered_images_counts_loads_under_way(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.line.hold("fetch_library_image_bytes");
    let requests = [
        f.store.request(cover("a", "v1"), 112, BridgePictureFit::Cover, BridgePictureTurn::Visible),
        f.store.request(cover("b", "v1"), 112, BridgePictureFit::Cover, BridgePictureTurn::Visible),
    ];
    cx.run_until_parked();
    assert_eq!(f.store.unanswered_images(), 2);
    assert_eq!(f.line.snapshot().pending_calls.len(), 2);
    drop(requests);
    f.settle(cx);
    assert_eq!(f.store.unanswered_images(), 0);
}

#[gpui::test]
async fn an_ask_counts_before_its_load_runs(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    assert_eq!(f.store.unanswered_images(), 0);
    let request = f.store.request(image, 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    assert_eq!(f.store.unanswered_images(), 1);
    assert!(f.line.calls().is_empty());
    cx.run_until_parked();
    assert!(f.line.hand_on_next());
    assert!(request.result().await.unwrap().is_some());
    assert_eq!(f.store.unanswered_images(), 1);
    drop(request);
    assert_eq!(f.store.unanswered_images(), 0);
    f.settle(cx);
}

#[gpui::test]
fn shared_load_counts_once_in_the_fake(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.line.hold("fetch_library_image_bytes");
    let image = cover("release", "v1");
    let first =
        f.store.request(image.clone(), 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    let second = f.store.request(image, 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    cx.run_until_parked();
    assert_eq!(f.line.snapshot().pending_calls.len(), 1);
    assert_eq!(f.store.unanswered_images(), 1);
    drop(first);
    assert_eq!(f.store.unanswered_images(), 1);
    drop(second);
    f.settle(cx);
    assert_eq!(f.store.unanswered_images(), 0);
}

/// A view can keep a request open after the library's store is gone.
#[gpui::test]
fn a_request_left_open_keeps_no_library(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let core = Arc::new(FakeImages::new(line.clone()));
    let store = ImageStore::new(core.clone(), cx.executor());
    line.hold("fetch_library_image_bytes");
    let image = cover("release", "v1");
    let request = store.request(image, 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    cx.run_until_parked();

    drop(store);
    cx.run_until_parked();

    assert_eq!(Arc::strong_count(&core), 1);
    let answer = answer_of(async move { request.result().await }, cx);
    cx.run_until_parked();
    let answer = answer.take().expect("the request answers once its store is gone");
    assert!(matches!(answer, Err(ImageFailure::Read(BridgeError::ShuttingDown))), "{answer:?}");
}
