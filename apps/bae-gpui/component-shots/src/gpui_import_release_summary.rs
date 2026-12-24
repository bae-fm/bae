use bae_gpui_bae_kit::{
    BridgeAudioFormat, BridgeSourceAudioDescriptor, BridgeSourceAudioDifference,
    BridgeSourceAudioLayout, BridgeSourceAudioSummary,
};
use bae_gpui_release_editing::{
    DraftFacts, GpuiImportReleaseSummary, ImportReleaseSummary, ImportReleaseSummaryStyle,
    PressingLines,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

/// What one row of the preview shows.
struct Shown {
    title: Option<&'static str>,
    artist: Option<&'static str>,
    pressing: bool,
    audio: Audio,
}

enum Audio {
    Uniform,
    Differ(&'static [Difference]),
}

#[derive(Clone, Copy)]
enum Difference {
    Codec,
    SampleRate,
    BitDepth,
}

const IDENTIFIED: Shown = Shown {
    title: Some("Northbound"),
    artist: Some("Mara Quill"),
    pressing: true,
    audio: Audio::Uniform,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.import-release-summary.identified", |_, cx| draw(IDENTIFIED, cx)),
    component("gpui.component.import-release-summary.from-file-metadata", |_, cx| {
        draw(Shown { pressing: false, ..IDENTIFIED }, cx)
    }),
    component("gpui.component.import-release-summary.no-title-yet", |_, cx| {
        draw(Shown { title: None, artist: None, pressing: false, ..IDENTIFIED }, cx)
    }),
    component("gpui.component.import-release-summary.files-disagree", |_, cx| {
        let audio = Audio::Differ(&[Difference::Codec, Difference::SampleRate]);
        draw(Shown { audio, ..IDENTIFIED }, cx)
    }),
    component("gpui.component.import-release-summary.codec-differs", |_, cx| {
        draw(Shown { audio: Audio::Differ(&[Difference::Codec]), ..IDENTIFIED }, cx)
    }),
    component("gpui.component.import-release-summary.bit-depth-differs", |_, cx| {
        draw(Shown { audio: Audio::Differ(&[Difference::BitDepth]), ..IDENTIFIED }, cx)
    }),
    component("gpui.component.import-release-summary.long-values", |_, cx| {
        let title = "Songs for the Cold Assassins, Recorded Live at the Harbor Hall";
        let artist = "The Cold Assassins and the Ines Varga Trio";
        draw(Shown { title: Some(title), artist: Some(artist), ..IDENTIFIED }, cx)
    }),
];

fn source_audio(audio: Audio) -> BridgeSourceAudioSummary {
    match audio {
        Audio::Uniform => BridgeSourceAudioSummary::Uniform {
            descriptor: BridgeSourceAudioDescriptor {
                layout: BridgeSourceAudioLayout::File,
                format: BridgeAudioFormat {
                    codec: "FLAC".into(),
                    sample_rate_hz: 44_100,
                    bits_per_sample: Some(16),
                    bitrate_kbps: None,
                    channels: 2,
                },
            },
        },
        Audio::Differ(differences) => BridgeSourceAudioSummary::Mixed {
            differences: differences
                .iter()
                .map(|difference| match difference {
                    Difference::Codec => BridgeSourceAudioDifference::Codec {
                        codecs: vec!["FLAC".into(), "MP3".into()],
                    },
                    Difference::SampleRate => BridgeSourceAudioDifference::SampleRate {
                        sample_rates_hz: vec![44_100, 48_000],
                    },
                    Difference::BitDepth => {
                        BridgeSourceAudioDifference::BitDepth { bits_per_sample: vec![16, 24] }
                    }
                })
                .collect(),
        },
    }
}

fn draw(shown: Shown, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let summary = ImportReleaseSummary {
        title: shown.title.map(Into::into),
        artist: shown.artist.map(Into::into),
        draft: Some(DraftFacts {
            pressing: shown.pressing.then(|| PressingLines {
                edition: "1974 · Harbor Records HR-0412 · US".into(),
                copy: "CD · 18 min".into(),
            }),
            source_audio: Some(source_audio(shown.audio)),
        }),
    };
    let summary = GpuiImportReleaseSummary {
        id: "summary".into(),
        summary,
        style: ImportReleaseSummaryStyle::Card,
        title_accessory: None,
        theme: look.theme(),
    }
    .element(&look.strings(), cx);
    preview(div().w(px(360.)).child(summary))
}
