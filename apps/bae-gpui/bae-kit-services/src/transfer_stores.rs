use std::rc::Rc;

use bae_gpui_bae_kit::{AppHandle, BridgeError, BridgeMoveToThisDeviceFeeds, BridgeOutboxFeeds};
use bae_gpui_bae_kit_store::{
    DownloadFeeds, DownloadStore, OutboxFeeds, OutboxStore, PulledValues, UnansweredCount,
};
use gpui::{App, AppContext, Entity};

use crate::OutputStore;

pub(crate) fn start(
    handle: &AppHandle,
    uploads_paused: bool,
    count: &UnansweredCount,
    on_error: impl Fn(BridgeError) + 'static,
    cx: &mut App,
) -> (Entity<DownloadStore>, Entity<OutboxStore>, OutputStore) {
    let transfers = handle.transfers();
    let BridgeMoveToThisDeviceFeeds::Streams { releases, files } =
        transfers.feed_move_to_this_device_transfers();
    let counts = transfers.subscribe_download_counts();
    let cancel_counts = counts.clone();
    let on_error = Rc::new(on_error);
    let download_error = on_error.clone();
    let downloads = cx.new(|cx| {
        DownloadStore::new(
            DownloadFeeds {
                releases: transfers.feed_download_transfers(),
                files: transfers.feed_pin_file_shares(),
                move_releases: releases,
                move_files: files,
            },
            PulledValues::new(
                move || counts.clone().next(),
                move || cancel_counts.clone().cancel(),
            ),
            count,
            move |error| download_error(error),
            cx,
        )
    });
    let BridgeOutboxFeeds::Streams { releases, total } = transfers.feed_outbox_transfers();
    let paused = handle.sync().subscribe_uploads_paused();
    let cancel_paused = paused.clone();
    let upload_error = on_error.clone();
    let outbox = cx.new(|cx| {
        OutboxStore::new(
            uploads_paused,
            OutboxFeeds { releases, total, files: transfers.feed_upload_file_shares() },
            PulledValues::new(
                move || paused.clone().next(),
                move || cancel_paused.clone().cancel(),
            ),
            count,
            move |error| upload_error(error),
            cx,
        )
    });
    let outputs =
        OutputStore::new(transfers.feed_export_percents(), move |error| on_error(error), cx);
    (downloads, outbox, outputs)
}
