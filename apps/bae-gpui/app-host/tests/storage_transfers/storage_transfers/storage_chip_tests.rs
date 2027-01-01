use std::{any::type_name, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiWindowTheme, ThemeOpacity},
    BridgeReleaseUploadTransfer, BridgeStorageRowStatus, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadBar, BridgeUploadStep, LibraryHome,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeOutbox, OwedAnswers};
use bae_gpui_shots_harness::BaeShotLook;
use bae_gpui_storage_cells::{GpuiStorageChip, StorageChipParts, StorageChipRelease};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS};
use gpui::{
    div, px, AnyView, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, TestAppContext, Window, WindowHandle,
};

use crate::{painted_scene::SCALE, test_strings::english};

/// The width of each chip's slot.
const CHIP_WIDTH: f32 = 150.;

/// Two chips side by side, each a cached view as a cell has it.
struct Chips([Entity<GpuiStorageChip>; 2]);

impl Render for Chips {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let chips = self.0.clone().map(|chip| {
            let chip = AnyView::from(chip).cached(StyleRefinement::default().size_full());
            div().w(px(CHIP_WIDTH)).h(px(20.)).child(chip)
        });
        ViewWorkCounter::root(div().size_full().flex().children(chips), cx)
    }
}

fn bind(chip: &Entity<GpuiStorageChip>, release: &str, cx: &mut TestAppContext) {
    let status = BridgeStorageRowStatus::Uploading { step: BridgeUploadStep::Sending };
    chip.update(cx, |chip, cx| {
        let release = StorageChipRelease { release_id: release, status: &status, long: false };
        chip.bind(release, cx);
    });
}

fn uploaded(release: &str, fraction: f64) -> BridgeTransfersFastValueChange {
    let bar = BridgeUploadBar { bytes_done: 0, bytes_total: 100, fraction };
    let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 0 };
    BridgeTransfersFastValueChange {
        key: release.as_bytes().to_vec(),
        value: Some(BridgeTransfersFastValue::ReleaseUpload { transfer }),
    }
}

/// How much of each chip's width its fill covers, left to right. The renderer may paint one
/// rounded quad in several parts, so each chip is measured by what its parts span.
fn fills(window: WindowHandle<Chips>, cx: &mut TestAppContext) -> Vec<f32> {
    let accent = BaeShotLook::theme().accent();
    let quads =
        window.update(cx, |_, window, _| window.painted_quads()).expect("the window is open");
    let slot = CHIP_WIDTH * SCALE;
    [0., slot]
        .map(|start| {
            let span = |color: gpui::Rgba| {
                let color = gpui::solid_background(color);
                quads
                    .iter()
                    .filter(|quad| quad.background == color)
                    .map(|quad| quad.content_mask.bounds.intersect(&quad.bounds))
                    .filter(|shown| (start..start + slot).contains(&shown.origin.x.as_f32()))
                    .map(|shown| (shown.left().as_f32(), shown.right().as_f32()))
                    .reduce(|all, part| (all.0.min(part.0), all.1.max(part.1)))
                    .map_or(0., |(left, right)| right - left)
            };
            let share = span(accent.opacity(ThemeOpacity::TINT_STRONG))
                / span(accent.opacity(ThemeOpacity::TINT));
            (share * 20.).round() / 20.
        })
        .to_vec()
}

async fn check_follows(frame: Duration, draws: usize, cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeOutbox::new(&line);
    let (settling, counter) = cx.update(|cx| {
        cx.set_reduce_motion(false);
        (Settling::install(cx, line), ViewWorkCounter::install(cx))
    });
    let releases = fake.releases.clone();
    let publish = |changes| releases.owe(Ok(changes));
    let outbox = cx.new(|_| OutboxStore::new(false));
    let _feeds = outbox.read_with(cx, |store, cx| {
        store.feed_transfers(
            fake.releases.clone(),
            fake.total.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            |error, _| panic!("{error}"),
            cx,
        )
    });
    let parts = cx.update(|cx| StorageChipParts {
        outbox: outbox.clone(),
        downloads: cx.new(|_| DownloadStore::default()),
        home: cx.new(|_| LibraryHome::Cloud),
        strings: english().into_entity(cx),
        theme: GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
    });
    let window = cx.add_window(|_, cx| {
        Chips([(); 2].map(|()| {
            let parts = parts.clone();
            cx.new(|cx| GpuiStorageChip::new(parts, cx))
        }))
    });
    let chips = window.read_with(cx, |view, _| view.0.clone()).expect("the window is open");
    bind(&chips[0], "release-a", cx);
    bind(&chips[1], "release-b", cx);
    publish(vec![
        uploaded("release-a", 0.25),
        uploaded("release-b", 0.5),
        uploaded("release-c", 0.75),
    ]);
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(fills(window, cx), [0.25, 0.5]);
    counter.take();

    // Another release's progress shows at once.
    bind(&chips[0], "release-c", cx);
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(fills(window, cx), [0.75, 0.5]);
    WorkBudget::discrete("Show another release's upload").check(&counter.take()).unwrap();

    // Binding the release the chip already shows draws nothing.
    bind(&chips[0], "release-c", cx);
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(fills(window, cx), [0.75, 0.5]);
    WorkBudget::discrete("Bind a chip to the release it shows")
        .allow_draws(0, "The chip follows that release already")
        .check(&counter.take())
        .unwrap();

    publish(vec![uploaded("release-a", 0.9)]);
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(fills(window, cx), [0.75, 0.5]);
    WorkBudget::discrete("Skip the upload of the release the chip left")
        .allow_draws(0, "No chip follows that release")
        .check(&counter.take())
        .unwrap();

    publish(vec![uploaded("release-c", 0.3)]);
    settling.wait_with_frame_interval(cx, frame, |_| 0).unwrap();
    let work = counter.take();
    assert_eq!(fills(window, cx), [0.3, 0.5]);
    WorkBudget::discrete("Glide a chip to its next fill")
        .allow_draws(draws, "The fill moves for a quarter second")
        .check(&work)
        .unwrap();
    for window in work.values() {
        let rendered = window.renders.get(type_name::<GpuiStorageChip>()).expect("the chip moved");
        assert_eq!(rendered.keys().copied().collect::<Vec<_>>(), [chips[0].entity_id()]);
    }
}

#[gpui::test]
async fn chip_follows_its_own_release_at_60_hz(cx: &mut TestAppContext) {
    check_follows(Duration::from_nanos(16_666_667), GLIDE_AT_60_HZ_DRAWS, cx).await;
}

#[gpui::test]
async fn chip_follows_its_own_release_at_120_hz(cx: &mut TestAppContext) {
    check_follows(Duration::from_nanos(8_333_334), GLIDE_AT_120_HZ_DRAWS, cx).await;
}
