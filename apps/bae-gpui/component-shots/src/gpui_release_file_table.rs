use std::rc::Rc;

use bae_gpui_album_page::GpuiReleaseFileTable;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeAudioFormat, BridgeFile, BridgeFileKind, BridgeReleaseFileColumn,
    BridgeReleaseFileOrder,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

const BY_NAME: BridgeReleaseFileOrder =
    BridgeReleaseFileOrder { column: BridgeReleaseFileColumn::Name, descending: false };

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.release-file-table.files", |window, cx| {
        let files = vec![track("01.flac", 34_100_000), track("02.flac", 38_900_000)];
        draw(BY_NAME, [files, others(["cue", "log"])].concat(), window, cx)
    }),
    component("gpui.component.release-file-table.sorted-by-size", |window, cx| {
        let order =
            BridgeReleaseFileOrder { column: BridgeReleaseFileColumn::Size, descending: true };
        let files = vec![track("02.flac", 38_900_000), track("01.flac", 34_100_000)];
        draw(order, [files, others(["log", "cue"])].concat(), window, cx)
    }),
    component("gpui.component.release-file-table.long-name", |window, cx| {
        let long = "01 (Recorded Live at the Harbor Hall, Second Night).flac";
        let files = vec![track(long, 34_100_000), track("02.flac", 38_900_000)];
        draw(BY_NAME, [files, others(["cue", "log"])].concat(), window, cx)
    }),
];

fn file(
    name: &str,
    size: u64,
    content_type: &str,
    audio_format: Option<BridgeAudioFormat>,
) -> BridgeFile {
    BridgeFile {
        id: name.to_owned(),
        original_filename: name.to_owned(),
        name: name.to_owned(),
        folder: None,
        kind: BridgeFileKind::Other,
        file_size: size,
        content_type: content_type.to_owned(),
        is_image: false,
        audio_format,
    }
}

fn track(name: &str, size: u64) -> BridgeFile {
    let format = BridgeAudioFormat {
        codec: "FLAC".to_owned(),
        sample_rate_hz: 44_100,
        bits_per_sample: Some(16),
        bitrate_kbps: None,
        channels: 2,
    };
    file(name, size, "audio/flac", Some(format))
}

/// The cover, then the two text files in the order `extensions` names them.
fn others(extensions: [&str; 2]) -> Vec<BridgeFile> {
    let cover = file("cover.jpg", 1_200_000, "image/jpeg", None);
    let texts = extensions.map(|extension| {
        let (size, content_type) = match extension {
            "cue" => (2_000, "application/x-cue"),
            _ => (6_000, "text/plain"),
        };
        file(&format!("Low Tide Hours.{extension}"), size, content_type, None)
    });
    [cover].into_iter().chain(texts).collect()
}

fn draw(
    order: BridgeReleaseFileOrder,
    files: Vec<BridgeFile>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let table = window.use_keyed_state("release-file-table", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let mut table = GpuiReleaseFileTable::new(order, theme, strings, Rc::new(|_, _, _| ()), cx);
        table.show(files, cx);
        table
    });
    preview(div().w(px(544.)).h(px(168.)).child(table))
}
