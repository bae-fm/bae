use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeDownloadKind, BridgeFileDownload, BridgeFileProblem,
    BridgeFileUpload, BridgeStorageInspectorFile, BridgeUploadFileState, LibraryHome,
};
use bae_gpui_bae_kit_store::RingShare;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{FileShares, GpuiFileRow};
use gpui::{div, AnyElement, App, AppContext, Entity, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

const NAME: &str = "01 Harbor Lights.flac";

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.file-row.at-rest", |window, cx| {
        draw(file(None, None, None), false, None, window, cx)
    }),
    component("gpui.component.file-row.queued", |window, cx| {
        draw(file(Some(BridgeUploadFileState::Waiting), None, None), false, None, window, cx)
    }),
    component("gpui.component.file-row.queued-to-pin", |window, cx| {
        let download = BridgeFileDownload::Waiting { kind: BridgeDownloadKind::Pin };
        draw(file(None, Some(download), None), false, None, window, cx)
    }),
    component("gpui.component.file-row.queued-to-move", |window, cx| {
        let download = BridgeFileDownload::Waiting { kind: BridgeDownloadKind::MoveToThisDevice };
        draw(file(None, Some(download), None), false, None, window, cx)
    }),
    component("gpui.component.file-row.sending", |window, cx| {
        let sending = file(Some(BridgeUploadFileState::Uploading), None, None);
        draw(sending, false, Some(0.7), window, cx)
    }),
    component("gpui.component.file-row.pinning", |window, cx| {
        downloading(BridgeDownloadKind::Pin, window, cx)
    }),
    component("gpui.component.file-row.moving", |window, cx| {
        downloading(BridgeDownloadKind::MoveToThisDevice, window, cx)
    }),
    component("gpui.component.file-row.error", |window, cx| {
        let changed = Some(BridgeFileProblem::OriginalChanged);
        draw(file(None, None, changed), false, None, window, cx)
    }),
    component("gpui.component.file-row.waiting", |window, cx| {
        let missing = Some(BridgeFileProblem::OriginalMissing);
        draw(file(None, None, missing), false, None, window, cx)
    }),
    component("gpui.component.file-row.selected", |window, cx| {
        draw(file(None, None, None), true, None, window, cx)
    }),
    component("gpui.component.file-row.long-name", |window, cx| {
        let long = BridgeStorageInspectorFile {
            original_filename:
                "01 Harbor Lights (Recorded Live at the Harbor Hall, Second Night).flac".into(),
            file_size: 98_400_000,
            ..file(None, None, None)
        };
        draw(long, false, None, window, cx)
    }),
];

/// The board's file, being sent, downloaded, stopped or at rest.
pub(super) fn file(
    upload: Option<BridgeUploadFileState>,
    download: Option<BridgeFileDownload>,
    problem: Option<BridgeFileProblem>,
) -> BridgeStorageInspectorFile {
    BridgeStorageInspectorFile {
        id: "file".into(),
        original_filename: NAME.into(),
        file_size: 34_100_000,
        upload: upload.map(|state| BridgeFileUpload {
            file_id: "file".into(),
            state,
            pending: None,
        }),
        download,
        problem,
    }
}

fn downloading(kind: BridgeDownloadKind, window: &mut Window, cx: &mut App) -> AnyElement {
    let download = BridgeFileDownload::Downloading { kind, file_id: "file".into() };
    draw(file(None, Some(download), None), false, Some(0.4), window, cx)
}

/// The row of `file` at rest.
pub(super) fn row(
    file: BridgeStorageInspectorFile,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiFileRow> {
    made(file, false, None, window, cx)
}

/// The row of `file`, whose ring shows `share`.
fn made(
    file: BridgeStorageInspectorFile,
    selected: bool,
    share: Option<f64>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiFileRow> {
    let id = gpui::SharedString::from(file.original_filename.clone());
    let row = window.use_keyed_state(id, cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        let strings = cx.new(|_| BaeShotLook::strings());
        let shares: FileShares = Rc::new(move |_, ring, cx| {
            // Without a share the ring stays empty.
            if let Some(share) = share {
                ring.update(cx, |ring, cx| ring.show(RingShare::Fixed(share), cx));
            }
        });
        let home = cx.new(|_| LibraryHome::Cloud);
        cx.new(|cx| GpuiFileRow::new(file, selected, home, theme, strings, shares, |_, _| (), cx))
    });
    row.read(cx).clone()
}

fn draw(
    file: BridgeStorageInspectorFile,
    selected: bool,
    share: Option<f64>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    preview(div().w_full().child(made(file, selected, share, window, cx)))
}
