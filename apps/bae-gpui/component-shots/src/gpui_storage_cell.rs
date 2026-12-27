use std::sync::Arc;

use bae_gpui_bae_kit::{
    strings::DesktopTimeZone, BridgeDownloadEntryStep, BridgeError, BridgeErrorCategory,
    BridgeStorageRow, BridgeStorageRowStatus, BridgeUploadStep,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, ImageStore};
use bae_gpui_fake_core::{fake_storage_row, FakeImages, OwedAnswers};
use bae_gpui_shots_harness::Scene;
use bae_gpui_storage_cells::{GpuiStorageCell, StorageCellParts, StorageTableColumn};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Pixels, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};
use crate::storage_preview::chip_parts;

use BridgeDownloadEntryStep::{Queued, Running};
use BridgeStorageRowStatus::{
    DownloadFailed, InStorage, MoveFailed, MoveToThisDeviceFailed, MovingToThisDevice, OnOneDevice,
    Pinned, Pinning, Uploading,
};

/// The release `rel-shot-1`, Glass Harbor, which the previews pin and move.
fn glass_harbor(status: BridgeStorageRowStatus) -> BridgeStorageRow {
    fake_storage_row("rel-shot-1", "Glass Harbor", "Ines Varga Trio", status)
}

/// Field Recordings, uploading as `release`, its upload at `step`.
fn field_recordings(release: &str, step: BridgeUploadStep) -> BridgeStorageRow {
    let mut row = fake_storage_row(release, "Field Recordings", "Mara Quill", Uploading { step });
    row.release.file_count = 24;
    row.release.total_size = 902_000_000;
    row
}

const FAILURE: &str = "The network connection was lost.";

/// The failure that a failed transfer's row carries.
fn failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Internal, FAILURE)
}

pub(super) const SCENES: [Scene<ComponentDraw>; 15] = [
    component("gpui.component.storage-cell.text", |window, cx| {
        draw(StorageTableColumn::Artist, glass_harbor(InStorage), px(380.), window, cx)
    }),
    component("gpui.component.storage-cell.number", |window, cx| {
        draw(StorageTableColumn::Size, glass_harbor(InStorage), px(100.), window, cx)
    }),
    component("gpui.component.storage-cell.storage-at-rest", |window, cx| {
        draw(StorageTableColumn::Storage, glass_harbor(Pinned), px(380.), window, cx)
    }),
    component("gpui.component.storage-cell.storage-moving", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            field_recordings("rel-shot-2", BridgeUploadStep::Sending),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.storage-failed", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(DownloadFailed { error: failure() }),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.local", |window, cx| {
        draw(StorageTableColumn::Storage, glass_harbor(OnOneDevice), px(380.), window, cx)
    }),
    component("gpui.component.storage-cell.cloud", |window, cx| {
        draw(StorageTableColumn::Storage, glass_harbor(InStorage), px(380.), window, cx)
    }),
    component("gpui.component.storage-cell.pinning", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(Pinning { step: Running }),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.detaching", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(MovingToThisDevice { step: Running }),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.queued", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(Pinning { step: Queued }),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.upload-queued", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            field_recordings("rel-shot-1", BridgeUploadStep::Queued),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.move-to-this-device-queued", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(MovingToThisDevice { step: Queued }),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.upload-blocked", |window, cx| {
        let step = BridgeUploadStep::WaitingForFile { file_name: "disc 2.flac".to_owned() };
        draw(
            StorageTableColumn::Storage,
            field_recordings("rel-shot-1", step),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.move-failed", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(MoveFailed { file_name: "01 Harbor Lights.flac".to_owned() }),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.move-to-this-device-failed", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(MoveToThisDeviceFailed { error: failure() }),
            px(380.),
            window,
            cx,
        )
    }),
];

/// `row`'s cell in `column`, `width` wide, over an upload of `rel-shot-2`, and a pin and a move
/// of `rel-shot-1`, each 62 percent done.
fn draw(
    column: StorageTableColumn,
    row: BridgeStorageRow,
    width: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let chips = chip_parts(
        &[("rel-shot-2", 0.62)],
        &[("rel-shot-1", 0.62)],
        &[("rel-shot-1", 0.62)],
        window,
        cx,
    );
    let images = ImageStore::new(
        Arc::new(FakeImages::new(OwedAnswers::default())),
        cx.background_executor().clone(),
    );
    let zone = DeviceTimeZone::default();
    zone.set(Some(DesktopTimeZone::UTC));
    let zone = cx.new(|_| zone);
    let parts = StorageCellParts::new(images, chips, zone);
    let cell =
        window.use_keyed_state("cell", cx, |_, cx| GpuiStorageCell::new(column, row, parts, cx));
    preview(div().w(width).h_full().child(cell))
}
