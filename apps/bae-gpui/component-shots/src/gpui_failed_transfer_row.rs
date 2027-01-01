use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState, BridgeError,
    BridgeErrorCategory, BridgeInspectedRelease, BridgeMoveFailure, BridgeQueuedRelease,
    LibraryHome,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{FailedTransfer, FailedTransferFocus, GpuiFailedTransferRow};
use gpui::{div, AnyElement, App, AppContext, Div, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

const TITLE: &str = "Glass Harbor";
const FILES: u64 = 9;
const SIZE: u64 = 356_000_000;

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.failed-transfer-row.pin", |window, cx| {
        draw(download(BridgeDownloadKind::Pin), window, cx)
    }),
    component("gpui.component.failed-transfer-row.move-to-this-mac", |window, cx| {
        draw(download(BridgeDownloadKind::MoveToThisDevice), window, cx)
    }),
    component("gpui.component.failed-transfer-row.move-to-the-cloud-failed", |window, cx| {
        let failed = FailedTransfer::MoveFailed {
            release: release(),
            failure: BridgeMoveFailure {
                changed: "01 Harbor Lights.flac".into(),
                detail: Some("The file's contents differ from the imported ones.".into()),
            },
        };
        draw(failed, window, cx)
    }),
    component("gpui.component.failed-transfer-row.upload-waiting", |window, cx| {
        let waiting = FailedTransfer::UploadWaiting {
            release: release(),
            missing: "01 Harbor Lights.flac".into(),
            restore: Rc::new(|_, _| ()),
        };
        draw(waiting, window, cx)
    }),
];

/// The board's release.
fn release() -> BridgeInspectedRelease {
    BridgeInspectedRelease {
        id: "release".into(),
        title: TITLE.into(),
        file_count: FILES,
        total_size: SIZE,
    }
}

/// The board's release, whose download of `kind` failed.
pub(super) fn download(kind: BridgeDownloadKind) -> FailedTransfer {
    let error = BridgeError::diagnostic(BridgeErrorCategory::Internal, "The connection was lost.");
    let operation = BridgeDownloadOp {
        release_id: "release".into(),
        kind,
        file_count: FILES,
        total_size: SIZE,
        release: Some(BridgeQueuedRelease { title: TITLE.into() }),
        created_at: 0,
        state: BridgeDownloadState::Failed { error: error.clone() },
    };
    FailedTransfer::Download { operation, error, retry: Rc::new(|_, _| ()) }
}

/// The row of `transfer`, whose buttons do nothing.
pub(super) fn row(transfer: FailedTransfer, window: &mut Window, cx: &mut App) -> Div {
    let state = window.use_keyed_state("failed-transfer-row", cx, |window, cx| {
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        let strings = cx.new(|_| BaeShotLook::strings());
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, theme, strings.clone(), true, window, cx));
        let home = cx.new(|_| LibraryHome::Cloud);
        (FailedTransferFocus::new(cx), home, stack, strings)
    });
    let (focus, home, presentations, strings) = state.read(cx).clone();
    GpuiFailedTransferRow { transfer, focus, home, on_cancel: Rc::new(|_, _| ()), presentations }
        .element(BaeShotLook::theme(), &strings, window, cx)
}

fn draw(transfer: FailedTransfer, window: &mut Window, cx: &mut App) -> AnyElement {
    preview(div().w_full().child(row(transfer, window, cx)))
}
