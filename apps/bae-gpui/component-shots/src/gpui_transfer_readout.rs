use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::ShownBytesProgress, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{
    GpuiTransferReadout, StorageTransferKind, TransferDetail, TransferReading,
};
use gpui::{div, AnyElement, App, AppContext, Entity, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.transfer-readout.upload", |window, cx| {
        let reading = reading(140_000_000, 356_000_000, 6_400_000, 0.4);
        draw(StorageTransferKind::Upload, reading, window, cx)
    }),
    component("gpui.component.transfer-readout.pin", |window, cx| {
        let reading = reading(12_000_000, 344_000_000, 3_100_000, 0.1);
        draw(StorageTransferKind::Pin, reading, window, cx)
    }),
];

/// `done` of `total` bytes at `rate` bytes per second, the bar at `fraction`.
pub(super) fn reading(done: u64, total: u64, rate: u64, fraction: f64) -> TransferReading {
    TransferReading {
        bytes: Some(ShownBytesProgress::new(done, total)),
        detail: Some(TransferDetail::Rate(Some(rate))),
        fraction: Some(fraction),
    }
}

pub(super) fn readout(
    kind: StorageTransferKind,
    reading: TransferReading,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiTransferReadout> {
    let readout = window.use_keyed_state("transfer-readout", cx, |_, cx| {
        let look = BaeShotLook::COMPONENT;
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        cx.new(|cx| {
            let report = Rc::new(|bug: &str| panic!("{bug}"));
            let mut readout = GpuiTransferReadout::new(kind, theme, strings, report, cx);
            readout.show(reading, FastValueArrival::Current, cx);
            readout
        })
    });
    readout.read(cx).clone()
}

fn draw(
    kind: StorageTransferKind,
    reading: TransferReading,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    preview(div().w_full().child(readout(kind, reading, window, cx)))
}
