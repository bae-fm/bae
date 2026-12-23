use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeAudioFormat, BridgeFile, BridgeFileKind};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::GpuiFileDetails;
use gpui::{div, px, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.file-details.audio-file", |window, cx| {
        let file = BridgeFile {
            folder: Some("Mara Quill/Low Tide Hours".into()),
            kind: BridgeFileKind::Audio { format: "FLAC".into() },
            audio_format: Some(BridgeAudioFormat {
                codec: "FLAC".into(),
                sample_rate_hz: 44_100,
                bits_per_sample: Some(16),
                channels: 2,
                bitrate_kbps: None,
            }),
            ..file("01 Harbor Lights.flac", 34_100_000)
        };
        draw(file, window, cx)
    }),
    component("gpui.component.file-details.other-file", |window, cx| {
        draw(file("Field Recordings.log", 6_000), window, cx)
    }),
];

fn file(name: &str, size: u64) -> BridgeFile {
    BridgeFile {
        id: name.into(),
        original_filename: name.into(),
        name: name.into(),
        folder: None,
        kind: BridgeFileKind::RipLog,
        file_size: size,
        content_type: "text/plain".into(),
        is_image: false,
        audio_format: None,
    }
}

fn draw(file: BridgeFile, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let focus = window.use_keyed_state("file-details-close", cx, |_, cx| cx.focus_handle());
    let details =
        GpuiFileDetails { file, close_focus: focus.read(cx).clone(), on_close: Rc::new(|_, _| ()) }
            .element(look.theme(), &look.strings(), window, cx);
    preview(div().w(px(440.)).child(details))
}
