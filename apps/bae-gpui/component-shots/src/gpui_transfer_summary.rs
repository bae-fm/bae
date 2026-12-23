use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeCountLabel, BridgeTransferCount, BridgeTransferStage};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{GpuiTransferSummary, StorageTransferKind};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_transfer_readout::{reading, readout},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.transfer-summary.default", |window, cx| {
        let keys = ["core.queue.uploading", "core.queue.queued_to_upload", "core.queue.stored"];
        draw(StorageTransferKind::Upload, keys, window, cx)
    }),
    component("gpui.component.transfer-summary.pin", |window, cx| {
        let keys = ["core.queue.pinning", "core.queue.queued_to_pin", "core.queue.pinned"];
        draw(StorageTransferKind::Pin, keys, window, cx)
    }),
];

/// The board's transfer of one file moving, two waiting and four done, whose counts `keys` word.
fn draw(
    kind: StorageTransferKind,
    keys: [&str; 3],
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let counts = keys
        .into_iter()
        .zip([
            (1, BridgeTransferStage::Moving),
            (2, BridgeTransferStage::Waiting),
            (4, BridgeTransferStage::Done),
        ])
        .map(|(key, (count, stage))| BridgeTransferCount {
            label: BridgeCountLabel { key: key.into(), count },
            stage,
        })
        .collect();
    let reading = reading(96_000_000, 221_200_000, 6_400_000, 96. / 221.2);
    let readout = readout(kind, reading, window, cx);
    let focus = window.use_keyed_state("transfer-summary-cancel", cx, |_, cx| cx.focus_handle());
    let summary = GpuiTransferSummary {
        id: "transfer-summary-cancel".into(),
        counts,
        readout: Some(readout.into_any_element()),
        cancel_focus: focus.read(cx).clone(),
        on_cancel: Rc::new(|_, _| ()),
    }
    .element(look.theme(), &look.strings(), window, cx);
    preview(div().w_full().child(summary))
}
