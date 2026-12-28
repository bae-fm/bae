use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeCoverImageSource, BridgePictureTurn, CancellableTaskSlot};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{WorkBudget, RETARGETED_COVER_DELIVERY_DRAWS};
use gpui::{
    div, img, AppContext, Context, Entity, IntoElement, ParentElement, Render, TestAppContext,
    Window, WindowOptions,
};

use super::{blank_png, cover, png, Picture};

#[derive(Default)]
struct Leaf {
    load: CancellableTaskSlot,
    picture: Option<Picture>,
}

impl Leaf {
    /// Has `leaf` ask `store` for `content` and show the picture the load answers.
    fn ask(
        leaf: &Entity<Self>,
        store: &ImageStore<FakeImages>,
        content: ImageContent,
        turn: BridgePictureTurn,
        cx: &mut TestAppContext,
    ) {
        leaf.update(cx, |leaf, cx| {
            leaf.load.replace(|| {
                store.request(content, 112, BridgePictureFit::Cover, turn).present(
                    cx,
                    |leaf, result, cx| {
                        leaf.picture = result.unwrap();
                        cx.notify();
                    },
                )
            });
        });
    }
}

impl Render for Leaf {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().children(self.picture.clone().map(img))
    }
}

struct Covers {
    first: Entity<Leaf>,
    second: Entity<Leaf>,
}

impl Render for Covers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::root(div().child(self.first.clone()).child(self.second.clone()), cx)
    }
}

#[gpui::test]
async fn concurrent_requests_share_load(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = Arc::new(FakeImages::new(line.clone()));
    let embedded =
        BridgeCoverImageSource::Embedded { candidate_key: vec![1], hash: "shared".into() };
    fake.answer_picture(embedded.clone(), 112, BridgePictureFit::Cover, Ok(png()));
    let new_cover = cover("new", "v1");
    fake.answer_image(&new_cover, 112, BridgePictureFit::Cover, Ok(Some(png())));
    line.hold("picture");

    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
    let store = ImageStore::new(fake.clone(), cx.executor());
    let first = cx.new(|_| Leaf::default());
    let second = cx.new(|_| Leaf::default());
    let covers = Covers { first: first.clone(), second: second.clone() };
    let _window = cx
        .update(|cx| cx.open_window(WindowOptions::default(), move |_, cx| cx.new(|_| covers)))
        .await
        .unwrap();
    settling.wait(cx, |_| 0).unwrap();
    work.take();

    for (leaf, turn) in
        [(&first, BridgePictureTurn::Visible), (&second, BridgePictureTurn::Focused)]
    {
        Leaf::ask(leaf, &store, embedded.clone().into(), turn, cx);
    }
    cx.run_until_parked();
    assert_eq!(
        fake.picture_turn(&embedded, 112, BridgePictureFit::Cover),
        BridgePictureTurn::Focused
    );
    assert_eq!(line.call_count("picture"), 1);
    assert_eq!(store.unanswered_images(), 1);

    first.update(cx, |leaf, _| leaf.load.cancel());
    Leaf::ask(&second, &store, new_cover, BridgePictureTurn::Visible, cx);
    settling.wait(cx, |_| store.unanswered_images()).unwrap();
    let presented = second.read_with(cx, |leaf, _| leaf.picture.clone().unwrap());
    assert_eq!(presented.as_bytes(0), Some(&[0, 0, 255, 255][..]));
    assert!(first.read_with(cx, |leaf, _| leaf.picture.is_none()));

    line.release("picture");
    settling.wait(cx, |_| store.unanswered_images()).unwrap();
    assert_eq!(second.read_with(cx, |leaf, _| leaf.picture.clone()), Some(presented));
    WorkBudget::discrete("Retarget a held cover")
        .allow_draws(RETARGETED_COVER_DELIVERY_DRAWS, "The visible answer updates the leaf")
        .allow_renders(std::any::type_name::<Leaf>(), 1, "The leaf receives an image")
        .check(&work.take())
        .unwrap();

    let both = cover("both", "v1");
    fake.answer_image(&both, 112, BridgePictureFit::Cover, Ok(Some(png())));
    let reads = || line.call_count("fetch_library_image_bytes");
    let before = reads();
    line.hold("fetch_library_image_bytes");
    for leaf in [&first, &second] {
        Leaf::ask(leaf, &store, both.clone(), BridgePictureTurn::Visible, cx);
    }
    cx.run_until_parked();
    line.release("fetch_library_image_bytes");
    settling.wait(cx, |_| store.unanswered_images()).unwrap();
    let [left, right] =
        [&first, &second].map(|leaf| leaf.read_with(cx, |leaf, _| leaf.picture.clone().unwrap()));
    assert!(Arc::ptr_eq(&left, &right));
    assert_eq!(reads() - before, 1);
}

use bae_gpui_bae_kit::{
    BridgeError, BridgeFileVersion, BridgeGallerySource, BridgePictureFit, BridgeRemoteImageSet,
    ImageLoader,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageFailure};

use super::Fixture;

#[gpui::test]
fn cached_image_round_trip(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    assert!(f.store.cached_image(&image, 112, BridgePictureFit::Cover).is_none());
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    let loaded = f.load(image.clone(), 112, cx).unwrap().unwrap();
    assert!(Arc::ptr_eq(
        &f.store.cached_image(&image, 112, BridgePictureFit::Cover).unwrap(),
        &loaded
    ));
    assert!(Arc::ptr_eq(&f.load(image, 112, cx).unwrap().unwrap(), &loaded));
    assert_eq!(f.line.calls().len(), 1);
}

#[gpui::test]
fn cancelled_cached_presentation_does_not_run(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    f.load(image.clone(), 112, cx).unwrap().unwrap();
    let leaf = cx.new(|_| Leaf::default());
    leaf.update(cx, |leaf, cx| {
        leaf.load.replace(|| {
            f.store
                .request(image, 112, BridgePictureFit::Cover, BridgePictureTurn::Visible)
                .present(cx, |_, _, _| {
                    panic!("The cancelled cache answer reached the leaf");
                })
        });
        leaf.load.cancel();
    });
    f.settle(cx);
    assert_eq!(f.line.calls().len(), 1);
}

#[gpui::test]
fn cached_image_keys_on_pixel_size(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    f.fake.answer_image(&image, 56, BridgePictureFit::Cover, Ok(Some(png())));
    let retina = f.load(image.clone(), 112, cx).unwrap().unwrap();
    let standard = f.load(image, 56, cx).unwrap().unwrap();
    assert_ne!(retina.id, standard.id);
    assert_eq!(f.line.calls().len(), 2);
}

#[gpui::test]
fn remote_art_is_fetched_for_the_slots_pixel_size(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = BridgeCoverImageSource::Remote {
        image: BridgeRemoteImageSet {
            url: "https://images.example/front.png".into(),
            downscaled: Vec::new(),
        },
    }
    .into();
    f.fake.answer_image(&image, 249, BridgePictureFit::Cover, Ok(Some(png())));
    let pixels = ImageStore::<FakeImages>::pixel_width(124.5, 2.0);
    assert!(f.load(image, pixels, cx).unwrap().is_some());
    assert_eq!(f.line.calls()[0].name, "fetch_remote_image_bytes");
}

fn local(modified_at_ns: i64) -> ImageContent {
    BridgeCoverImageSource::Local {
        file: BridgeFileVersion {
            path: b"candidate.png".to_vec(),
            size: png().len() as u64,
            modified_at_ns,
        },
    }
    .into()
}

#[gpui::test]
fn import_pictures_ask_core_for_the_slots_pixels(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = local(1_000);
    f.fake.answer_image(&image, 384, BridgePictureFit::Cover, Ok(Some(png())));
    assert!(f
        .load(image.clone(), ImageStore::<FakeImages>::pixel_width(192.0, 2.0), cx)
        .unwrap()
        .is_some());
    assert_eq!(f.line.calls()[0].name, "picture");

    f.line.hold("picture");
    let pixels = ImageStore::<FakeImages>::pixel_width(90.0, 2.0);
    let source = image.tiled_source().unwrap().clone();
    let warm = f.store.warm(image, pixels, BridgePictureFit::Cover);
    cx.run_until_parked();
    assert_eq!(
        f.fake.picture_turn(&source, pixels, BridgePictureFit::Cover),
        BridgePictureTurn::Prefetch
    );
    drop(warm);
    f.settle(cx);
}

#[gpui::test]
fn a_cropped_picture_is_asked_for_once_with_its_fit(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = local(1_000);
    f.fake.answer_image(&image, 192, BridgePictureFit::Cover, Ok(Some(blank_png(230, 192))));

    let cropped = f.load(image, 192, cx).unwrap().unwrap();

    assert_eq!((cropped.size(0).width.0, cropped.size(0).height.0), (230, 192));
    assert_eq!(f.line.calls().len(), 1);
}

#[gpui::test]
fn absent_library_image_resolves_to_nil(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(None));
    assert_eq!(f.load(image, 112, cx).unwrap(), None);
}

#[gpui::test]
fn last_cancelled_request_cancels_the_fetch(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    f.line.hold("fetch_library_image_bytes");
    let request = f.store.request(
        cover("release", "v1"),
        112,
        BridgePictureFit::Cover,
        BridgePictureTurn::Visible,
    );
    cx.run_until_parked();
    assert_eq!(f.line.snapshot().pending_calls.len(), 1);
    drop(request);
    f.settle(cx);
    assert!(f.line.snapshot().pending_calls.is_empty());
}

#[gpui::test]
fn cancelled_request_leaves_the_shared_fetch_running(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    f.line.hold("fetch_library_image_bytes");
    let dropped =
        f.store.request(image.clone(), 112, BridgePictureFit::Cover, BridgePictureTurn::Focused);
    let waiting =
        f.store.request(image.clone(), 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    cx.run_until_parked();
    drop(dropped);
    cx.run_until_parked();
    assert_eq!(f.line.snapshot().pending_calls.len(), 1);
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    f.line.release("fetch_library_image_bytes");
    assert!(f.await_request(waiting, cx).unwrap().is_some());
    assert_eq!(f.line.calls().len(), 1);
}

#[gpui::test]
fn failed_load_is_asked_again(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    f.fake.answer_image(
        &image,
        112,
        BridgePictureFit::Cover,
        Err(BridgeError::internal("image read failed")),
    );
    assert!(matches!(f.load(image.clone(), 112, cx), Err(ImageFailure::Read(_))));
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    assert!(f.load(image, 112, cx).unwrap().is_some());
    assert_eq!(f.line.calls().len(), 2);
}

#[gpui::test]
fn a_load_asks_the_highest_turn_of_its_requests(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = local(1_000);
    f.line.hold("picture");
    let first =
        f.store.request(image.clone(), 112, BridgePictureFit::Cover, BridgePictureTurn::Prefetch);
    let second =
        f.store.request(image.clone(), 112, BridgePictureFit::Cover, BridgePictureTurn::Visible);
    cx.run_until_parked();
    let source = image.tiled_source().unwrap();
    assert_eq!(
        f.fake.picture_turn(source, 112, BridgePictureFit::Cover),
        BridgePictureTurn::Visible
    );
    first.set_turn(BridgePictureTurn::Focused);
    assert_eq!(
        f.fake.picture_turn(source, 112, BridgePictureFit::Cover),
        BridgePictureTurn::Focused
    );
    first.set_turn(BridgePictureTurn::Prefetch);
    assert_eq!(
        f.fake.picture_turn(source, 112, BridgePictureFit::Cover),
        BridgePictureTurn::Visible
    );
    first.set_turn(BridgePictureTurn::Focused);
    drop(first);
    assert_eq!(
        f.fake.picture_turn(source, 112, BridgePictureFit::Cover),
        BridgePictureTurn::Visible
    );
    drop(second);
    f.settle(cx);
}

#[gpui::test]
fn version_bump_misses(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let first = cover("release", "v1");
    let next = cover("release", "v2");
    f.fake.answer_image(&first, 112, BridgePictureFit::Cover, Ok(Some(png())));
    f.fake.answer_image(&next, 112, BridgePictureFit::Cover, Ok(Some(png())));
    let before = f.load(first, 112, cx).unwrap().unwrap();
    assert!(f.store.cached_image(&next, 112, BridgePictureFit::Cover).is_none());
    assert_ne!(f.load(next, 112, cx).unwrap().unwrap().id, before.id);
    assert_eq!(f.line.calls().len(), 2);
}

#[gpui::test]
fn cover_slot_keys_on_its_version(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let first = cover("release", "v1");
    f.fake.answer_image(&first, 112, BridgePictureFit::Cover, Ok(Some(png())));
    let saved = f.load(first.clone(), 112, cx).unwrap().unwrap();
    let slot = |content: ImageContent| {
        let ImageContent::Picture(BridgeCoverImageSource::Library { image }) = content else {
            panic!("expected a library cover");
        };
        BridgeCoverImageSource::ReleaseImage {
            release_id: image.id.clone(),
            source: BridgeGallerySource::Cover { image },
        }
        .into()
    };
    assert_eq!(f.load(slot(first), 112, cx).unwrap().unwrap().id, saved.id);
    let second = slot(cover("release", "v2"));
    f.fake.answer_image(&second, 112, BridgePictureFit::Cover, Ok(Some(png())));
    assert_ne!(f.load(second, 112, cx).unwrap().unwrap().id, saved.id);
    assert_eq!(f.line.calls().len(), 2);
}

#[gpui::test]
fn unchanged_local_file_hits_the_cache(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = local(1_000);
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    let loaded = f.load(image.clone(), 112, cx).unwrap();
    assert_eq!(f.load(image, 112, cx).unwrap(), loaded);
    assert_eq!(f.line.calls().len(), 1);
}

#[gpui::test]
fn changed_modification_time_misses_the_cache(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    for time in [1_000, 1_001] {
        let image = local(time);
        assert!(f.store.cached_image(&image, 112, BridgePictureFit::Cover).is_none());
        f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
        f.load(image, 112, cx).unwrap().unwrap();
    }
    assert_eq!(f.line.calls().len(), 2);
}

#[gpui::test]
fn embedded_cover_is_fetched_once_per_hash(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = |candidate_key, hash: &str| {
        BridgeCoverImageSource::Embedded { candidate_key: vec![candidate_key], hash: hash.into() }
            .into()
    };
    f.fake.answer_image(&image(1, "shared"), 112, BridgePictureFit::Cover, Ok(Some(png())));
    let first = f.load(image(1, "shared"), 112, cx).unwrap();
    assert_eq!(f.load(image(2, "shared"), 112, cx).unwrap(), first);
    assert_eq!(f.line.calls().len(), 1);
    assert!(f.store.cached_image(&image(1, "other"), 112, BridgePictureFit::Cover).is_none());
}

#[test]
fn stores_images_by_key_and_computes_decoded_byte_cost() {
    let red = ImageLoader::decode(&png(), 112, BridgePictureFit::Cover).unwrap();
    assert_eq!(ImageLoader::decoded_byte_cost(&red), Some(4));
    assert_eq!(ImageLoader::byte_cost(1024, 768), Some(3_145_728));
    assert_eq!(ImageLoader::byte_cost(u32::MAX, u32::MAX), None);
}

use bae_gpui_bae_kit::ImageDecodeQueue;
use bae_gpui_bae_kit_services::ImageRequest;
use std::{
    sync::{
        mpsc::{self, Receiver},
        Condvar, Mutex,
    },
    thread,
    time::Duration,
};

struct HoldDecodes {
    release: Arc<(Mutex<Option<usize>>, Condvar)>,
    started: Receiver<(thread::ThreadId, BridgePictureTurn)>,
}

impl HoldDecodes {
    fn install(f: &Fixture) -> Self {
        let (send, started) = mpsc::channel();
        let release = Arc::new((Mutex::new(Some(0)), Condvar::new()));
        let gate = release.clone();
        f.store.observe_decodes(move |turn| {
            if send.send((thread::current().id(), turn)).is_err() {
                return;
            }
            let (permits, changed) = &*gate;
            let mut permits =
                changed.wait_while(permits.lock().unwrap(), |permits| *permits == Some(0)).unwrap();
            if let Some(permits) = permits.as_mut() {
                *permits -= 1;
            }
        });
        Self { release, started }
    }

    fn next(&self) -> (thread::ThreadId, BridgePictureTurn) {
        self.started.recv_timeout(Duration::from_secs(5)).expect("a decode starts")
    }

    fn allow_one(&self) {
        let (permits, changed) = &*self.release;
        *permits.lock().unwrap().as_mut().unwrap() += 1;
        changed.notify_one();
    }
}

impl Drop for HoldDecodes {
    fn drop(&mut self) {
        let (permits, changed) = &*self.release;
        *permits.lock().unwrap() = None;
        changed.notify_all();
    }
}

fn queue(
    f: &Fixture,
    image: ImageContent,
    turn: BridgePictureTurn,
    cx: &TestAppContext,
) -> ImageRequest {
    f.fake.answer_image(&image, 112, BridgePictureFit::Cover, Ok(Some(png())));
    let request = f.store.request(image, 112, BridgePictureFit::Cover, turn);
    cx.run_until_parked();
    assert!(f.line.hand_on_next());
    cx.run_until_parked();
    request
}

fn check_worker(content: ImageContent, cx: &TestAppContext) {
    let f = Fixture::new(cx);
    let gate = HoldDecodes::install(&f);
    let request = queue(&f, content, BridgePictureTurn::Visible, cx);
    let (worker, _) = gate.next();
    assert_ne!(worker, thread::current().id());
    gate.allow_one();
    assert!(f.await_request(request, cx).unwrap().is_some());
    assert!(gate.started.try_recv().is_err(), "one request runs one decode");
}

#[gpui::test]
fn decodes_run_on_the_decode_queue(cx: &mut TestAppContext) {
    check_worker(cover("release", "v1"), cx);
}

#[gpui::test]
fn local_file_decodes_run_on_the_decode_queue(cx: &mut TestAppContext) {
    check_worker(local(1_000), cx);
}

fn occupy_workers(f: &Fixture, hold: &HoldDecodes, cx: &TestAppContext) -> Vec<ImageRequest> {
    (0..ImageDecodeQueue::width())
        .map(|index| {
            let blocked =
                queue(f, cover(&format!("occupied-{index}"), "v1"), BridgePictureTurn::Visible, cx);
            hold.next();
            blocked
        })
        .collect()
}

#[gpui::test]
fn decodes_run_at_most_width_at_once(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let hold = HoldDecodes::install(&f);
    let occupied = occupy_workers(&f, &hold, cx);
    let extra = queue(&f, cover("extra", "v1"), BridgePictureTurn::Visible, cx);
    assert_eq!(f.store.waiting_decodes(), 1);
    drop(occupied);
    drop(hold);
    f.await_request(extra, cx).unwrap().unwrap();
}

#[gpui::test]
fn request_after_cancel_joins_the_running_decode(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let hold = HoldDecodes::install(&f);
    let image = cover("release", "v1");
    let first = queue(&f, image.clone(), BridgePictureTurn::Visible, cx);
    hold.next();
    drop(first);
    let second = f.store.request(image, 112, BridgePictureFit::Cover, BridgePictureTurn::Focused);
    hold.allow_one();
    f.await_request(second, cx).unwrap().unwrap();
    assert!(hold.started.try_recv().is_err(), "the second request starts no decode");
    assert_eq!(f.line.calls().len(), 1);
}

#[gpui::test]
fn cancel_before_the_decode_starts_drops_it(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let hold = HoldDecodes::install(&f);
    let occupied = occupy_workers(&f, &hold, cx);
    let unused = cover("unused", "v1");
    let queued = queue(&f, unused.clone(), BridgePictureTurn::Visible, cx);
    assert_eq!(f.store.waiting_decodes(), 1);
    drop(queued);
    cx.run_until_parked();
    assert_eq!(f.store.waiting_decodes(), 0);
    drop(occupied);
    drop(hold);
    f.settle(cx);
    assert!(f.store.cached_image(&unused, 112, BridgePictureFit::Cover).is_none());
    assert!(f.load(unused, 112, cx).unwrap().is_some());
}

#[gpui::test]
fn a_higher_turn_decodes_first(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let hold = HoldDecodes::install(&f);
    let occupied = occupy_workers(&f, &hold, cx);
    let slow = queue(&f, cover("slow", "v1"), BridgePictureTurn::Prefetch, cx);
    let first = queue(&f, cover("first", "v1"), BridgePictureTurn::Visible, cx);
    first.set_turn(BridgePictureTurn::Focused);
    let visible = queue(&f, cover("visible", "v1"), BridgePictureTurn::Visible, cx);
    assert_eq!(f.store.waiting_decodes(), 3);
    for turn in
        [BridgePictureTurn::Focused, BridgePictureTurn::Visible, BridgePictureTurn::Prefetch]
    {
        hold.allow_one();
        assert_eq!(hold.next().1, turn);
    }
    drop(occupied);
    drop(slow);
    drop(visible);
    drop(hold);
    f.await_request(first, cx).unwrap().unwrap();
}

#[test]
fn decodes_upright_bgra() {
    // A red and blue PNG strip with EXIF orientation 6.
    let bytes = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 244, 34, 127, 138, 0, 0, 0, 26, 101, 88, 73, 102, 73, 73, 42, 0, 8, 0, 0, 0, 1, 0,
        18, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 183, 72, 17, 41, 0, 0, 0, 14, 73, 68, 65,
        84, 120, 156, 99, 248, 207, 192, 0, 66, 255, 1, 15, 249, 3, 253, 133, 17, 153, 118, 0, 0,
        0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    let image = ImageLoader::decode(&bytes, 112, BridgePictureFit::Cover).unwrap();
    assert_eq!(image.size(0).width.0, 1);
    assert_eq!(image.size(0).height.0, 2);
    assert_eq!(image.as_bytes(0).unwrap(), &[0, 0, 255, 255, 255, 0, 0, 255]);
}

#[test]
fn scales_a_picture_down_in_place() {
    // Red rises by 2 from each column to the next, and green from each row.
    let ramp = image::RgbImage::from_fn(100, 100, |x, y| image::Rgb([x as u8 * 2, y as u8 * 2, 0]));
    let mut png = std::io::Cursor::new(Vec::new());
    ramp.write_to(&mut png, image::ImageFormat::Png).unwrap();

    let image = ImageLoader::decode(&png.into_inner(), 90, BridgePictureFit::Cover).unwrap();

    // A pixel away from the edges has the source's colour at its own centre.
    let bgra = image.as_bytes(0).unwrap();
    for at in 2..88 {
        let expected = 2. * ((at as f32 + 0.5) * 100. / 90. - 0.5);
        let red = f32::from(bgra[(45 * 90 + at) * 4 + 2]);
        let green = f32::from(bgra[(at * 90 + 45) * 4 + 1]);
        assert!((red - expected).abs() <= 1., "column {at}: {red}, expected {expected}");
        assert!((green - expected).abs() <= 1., "row {at}: {green}, expected {expected}");
    }
}

#[test]
fn a_cropped_picture_decodes_until_its_shorter_side_fills_the_slot() {
    let image = ImageLoader::decode(&blank_png(600, 500), 64, BridgePictureFit::Cover).unwrap();

    assert_eq!((image.size(0).width.0, image.size(0).height.0), (77, 64));
}

#[gpui::test]
fn a_picture_asked_for_both_ways_is_decoded_for_each(cx: &mut TestAppContext) {
    let f = Fixture::new(cx);
    let image = cover("release", "v1");
    for fit in [BridgePictureFit::Cover, BridgePictureFit::Contain] {
        f.fake.answer_image(&image, 64, fit, Ok(Some(blank_png(600, 500))));
    }

    let cropped = f.load(image.clone(), 64, cx).unwrap().unwrap();
    let request = f.store.request(image, 64, BridgePictureFit::Contain, BridgePictureTurn::Visible);
    let fitted = f.await_request(request, cx).unwrap().unwrap();

    assert_eq!((cropped.size(0).width.0, cropped.size(0).height.0), (77, 64));
    assert_eq!((fitted.size(0).width.0, fitted.size(0).height.0), (64, 53));
    assert_eq!(f.line.calls().len(), 2);
}

/// The reds of the first row that a picture `side` pixels square, grey in each column as
/// `column` gives it, decodes to at `max_edge`.
fn shrunk_columns(side: u32, max_edge: u32, column: impl Fn(u32) -> u8) -> Vec<u8> {
    let columns = image::RgbImage::from_fn(side, side, |x, _| image::Rgb([column(x); 3]));
    let mut png = std::io::Cursor::new(Vec::new());
    columns.write_to(&mut png, image::ImageFormat::Png).unwrap();

    let image = ImageLoader::decode(&png.into_inner(), max_edge, BridgePictureFit::Cover).unwrap();

    let row = max_edge as usize * 4;
    image.as_bytes(0).unwrap()[..row].chunks(4).map(|pixel| pixel[2]).collect()
}

/// Black and white columns, each `width` pixels wide.
fn stripes(width: u32) -> impl Fn(u32) -> u8 {
    move |x| (x / width % 2) as u8 * 255
}

#[test]
fn blends_the_nearest_pixels_of_a_picture_shrunk_by_less_than_half() {
    // Each pixel's centre is a quarter or three quarters of the way between two columns.
    assert_eq!(shrunk_columns(6, 4, stripes(1)), [64, 64, 191, 191]);
}

#[test]
fn halves_then_blends_a_picture_shrunk_threefold() {
    // One halving gives six columns, which are then shrunk by a third less.
    assert_eq!(shrunk_columns(12, 4, stripes(2)), [64, 64, 191, 191]);
}

#[test]
fn averages_blocks_of_a_power_of_two_then_blends() {
    // Shrunk five and a half times: two halvings give five columns, and the two columns past
    // the last block go.
    assert_eq!(shrunk_columns(22, 4, stripes(4)), [32, 159, 159, 32]);
}

#[test]
fn averages_each_block_of_a_picture_halved() {
    // The ninth column is left over, and each pixel takes nothing of its neighbours.
    assert_eq!(shrunk_columns(9, 4, stripes(2)), [0, 255, 0, 255]);
}
