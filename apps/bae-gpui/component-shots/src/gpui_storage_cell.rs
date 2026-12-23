use std::sync::Arc;

use bae_gpui_bae_kit::{
    strings::DesktopTimeZone, BridgeDownloadEntryStep, BridgeStorageRow, BridgeStorageRowStatus,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::{fake_storage_row, FakeImages, OwedAnswers};
use bae_gpui_shots_harness::Scene;
use bae_gpui_storage_cells::{GpuiStorageCell, StorageCellParts, StorageTableColumn};
use gpui::{div, px, AnyElement, App, ParentElement, Pixels, Styled, Window};

use crate::gpui_storage_chip::upload;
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

/// Field Recordings, uploading as `release`, with `queued` files waiting.
fn field_recordings(
    release: &str,
    queued: u32,
    sending: u32,
    missing: Option<&str>,
) -> BridgeStorageRow {
    let mut row = fake_storage_row(release, "Field Recordings", "Mara Quill", Uploading);
    row.release.upload = Some(upload(queued, sending, missing));
    row.release.file_count = 24;
    row.release.total_size = 902_000_000;
    row
}

const FAILURE: &str = "The network connection was lost.";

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
            field_recordings("rel-shot-2", 0, 1, None),
            px(380.),
            window,
            cx,
        )
    }),
    component("gpui.component.storage-cell.storage-failed", |window, cx| {
        draw(
            StorageTableColumn::Storage,
            glass_harbor(DownloadFailed { error: FAILURE.to_owned() }),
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
            field_recordings("rel-shot-1", 3, 0, None),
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
        draw(
            StorageTableColumn::Storage,
            field_recordings("rel-shot-1", 3, 0, Some("disc 2.flac")),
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
            glass_harbor(MoveToThisDeviceFailed { error: FAILURE.to_owned() }),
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
    let parts = StorageCellParts::new(images, chips, DesktopTimeZone::UTC);
    let cell =
        window.use_keyed_state("cell", cx, |_, cx| GpuiStorageCell::new(column, row, parts, cx));
    preview(div().w(width).h_full().child(cell))
}
