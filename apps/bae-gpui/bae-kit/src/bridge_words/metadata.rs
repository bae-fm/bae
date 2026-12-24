use std::borrow::Borrow;

use bae_bridge::bridge_audio_channels_key;
use bae_bridge_albums::{BridgeCoveredTracks, BridgeFactLine};
use bae_bridge_shared::{
    bridge_packaging_key, bridge_region_key, bridge_release_status_key, BridgeAudioFormat,
    BridgeDurationUnits, BridgeEditionLabel, BridgeFactTerm, BridgePackaging, BridgeReleaseArea,
    BridgeReleaseName, BridgeReleaseStatus, BridgeSideHeading, BridgeSourceAudioDescriptor,
    BridgeSourceAudioDifference, BridgeSourceAudioLayout, BridgeSourceAudioSummary,
    BridgeTrackSide,
};

use super::BridgeText;
use crate::strings::Strings;

pub struct FactList;

impl FactList {
    pub fn separator(strings: &Strings) -> &'static str {
        match text!(strings, Core, "core.audio.list_separator") {
            std::borrow::Cow::Borrowed(separator) => separator,
            std::borrow::Cow::Owned(_) => unreachable!("the separator has no arguments"),
        }
    }

    pub fn glyph(strings: &Strings) -> &'static str {
        Self::separator(strings).trim()
    }

    pub fn joined<T: Borrow<str>>(
        facts: impl IntoIterator<Item = Option<T>>,
        strings: &Strings,
    ) -> String {
        facts
            .into_iter()
            .flatten()
            .filter(|fact| !fact.borrow().is_empty())
            .collect::<Vec<_>>()
            .join(Self::separator(strings))
    }

    pub(super) fn texts(values: &[impl BridgeText], strings: &Strings) -> String {
        Self::joined(values.iter().map(|value| Some(value.text(strings))), strings)
    }
}

pub struct PressingText;

impl PressingText {
    pub fn year(year: i32, strings: &Strings) -> String {
        strings.ungrouped_integer(i128::from(year))
    }

    pub fn line(terms: &[BridgeFactTerm], strings: &Strings) -> String {
        FactList::texts(terms, strings)
    }

    /// The values one fact has, each as stated, joined by the catalog's separator for
    /// alternatives: an album's titles, "Low Tide Hours / Low Tide Hours (Remastered)".
    pub fn alternatives(values: &[String], strings: &Strings) -> String {
        values.join(&text!(strings, Core, "core.pressing.alternatives_separator"))
    }

    pub fn copy_line(
        media: &[BridgeFactTerm],
        details: &[BridgeFactTerm],
        length: Option<&BridgeDurationUnits>,
        strings: &Strings,
    ) -> String {
        let media = Self::line(media, strings);
        let details = Self::line(details, strings);
        let length = length.map(|length| length.text(strings));
        FactList::joined([Some(media.as_str()), Some(details.as_str()), length.as_deref()], strings)
    }
}

impl BridgeText for BridgeFactTerm {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Country { code } => strings.region(code).into_owned(),
            Self::Worded { label } => label.text(strings),
            Self::Counted { count, label } => {
                text!(strings, Core, "core.pressing.media_count", *count, label.text(strings))
                    .into_owned()
            }
            Self::Year { year } => PressingText::year(*year, strings),
            Self::Labels { labels } => labels
                .iter()
                .map(|label| label.text(strings))
                .collect::<Vec<_>>()
                .join(&text!(strings, Core, "core.label.list_separator")),
        }
    }
}

impl BridgeText for BridgeEditionLabel {
    fn text(&self, strings: &Strings) -> String {
        let numbers = self.catalog_numbers.join(&text!(strings, Core, "core.label.list_separator"));
        [self.name.as_deref(), Some(numbers.as_str())]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl BridgeText for BridgeFactLine {
    fn text(&self, strings: &Strings) -> String {
        self.terms
            .iter()
            .map(|term| term.text(strings))
            .collect::<Vec<_>>()
            .join(&self.separator.text(strings))
    }
}

impl BridgeText for BridgeReleaseName {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Named { name } => name.clone(),
            Self::Numbered { number } => {
                text!(strings, Core, "core.release.numbered", *number).into_owned()
            }
            Self::Described { year, media } => {
                let media = PressingText::line(media, strings);
                match (year, media.is_empty()) {
                    (Some(year), false) => text!(
                        strings,
                        Localizable,
                        "%@ %@",
                        PressingText::year(*year, strings),
                        media
                    )
                    .into_owned(),
                    (Some(year), true) => PressingText::year(*year, strings),
                    (None, _) => media,
                }
            }
        }
    }
}

impl BridgeText for BridgeReleaseArea {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Country { code } => strings.region(code).into_owned(),
            Self::Region { region } => strings.core(&bridge_region_key(*region), &[]).into_owned(),
        }
    }
}

impl BridgeText for BridgeReleaseStatus {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_release_status_key(*self), &[]).into_owned()
    }
}

impl BridgeText for BridgePackaging {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_packaging_key(*self), &[]).into_owned()
    }
}

impl BridgeText for BridgeSideHeading {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Sided { side_letter } => text!(strings, Core, "core.track.side", side_letter),
            Self::Disc { disc } => text!(strings, Core, "core.track.disc", *disc),
        }
        .into_owned()
    }
}

pub trait HeadingText {
    fn heading_text(&self, strings: &Strings) -> String;
}

impl HeadingText for BridgeTrackSide {
    fn heading_text(&self, strings: &Strings) -> String {
        let heading = match self {
            Self::Sided { side_letter } => {
                BridgeSideHeading::Sided { side_letter: side_letter.clone() }
            }
            Self::Disc { disc } => BridgeSideHeading::Disc { disc: *disc },
            Self::Flat => return String::new(),
        };
        heading.text(strings)
    }
}

impl BridgeText for BridgeCoveredTracks {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::One { position } => text!(strings, Localizable, "Track %@", position),
            Self::Runs { runs } => {
                let mut positions = Vec::new();
                for run in runs {
                    match run.count {
                        1 => positions.push(run.first.clone()),
                        2 => positions.extend([run.first.clone(), run.last.clone()]),
                        _ => positions.push(
                            text!(strings, Localizable, "%@ to %@", run.first, run.last)
                                .into_owned(),
                        ),
                    }
                }
                let list = strings.list().format_to_string(positions.iter().map(String::as_str));
                text!(strings, Localizable, "Tracks %@", list)
            }
        }
        .into_owned()
    }
}

pub fn sample_rate_text(hz: i64, strings: &Strings) -> String {
    text!(strings, Core, "core.audio.sample_rate_khz", kilohertz_number(hz, strings)).into_owned()
}

/// A sample rate as a number of kilohertz, to one place.
pub(super) fn kilohertz_number(hz: i64, strings: &Strings) -> String {
    strings.tenths((i128::from(hz) + 50) / 100)
}

fn channels_text(channels: i64, strings: &Strings) -> String {
    match bridge_audio_channels_key(channels) {
        Some(key) => strings.core(&key, &[]),
        None => text!(strings, Core, "core.audio.channels.count", channels),
    }
    .into_owned()
}

fn nonbreaking(text: &str) -> String {
    text.replace(' ', "\u{a0}").replace('-', "\u{2011}")
}

impl BridgeText for BridgeAudioFormat {
    fn text(&self, strings: &Strings) -> String {
        let mut facts = vec![self.codec.clone()];
        if let (None, Some(bitrate)) = (self.bits_per_sample, self.bitrate_kbps) {
            facts.push(text!(strings, Core, "core.audio.bitrate_kbps", bitrate).into_owned());
        }
        facts.push(sample_rate_text(self.sample_rate_hz, strings));
        if let Some(bits) = self.bits_per_sample {
            facts.push(text!(strings, Core, "core.audio.bit_depth", bits).into_owned());
        }
        facts.push(channels_text(self.channels, strings));
        facts
            .iter()
            .map(|fact| nonbreaking(fact))
            .collect::<Vec<_>>()
            .join(FactList::separator(strings))
    }
}

impl BridgeText for BridgeSourceAudioDescriptor {
    fn text(&self, strings: &Strings) -> String {
        self.format.text(strings)
    }
}

impl BridgeText for BridgeSourceAudioSummary {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Uniform { descriptor } => descriptor.text(strings),
            Self::Mixed { differences } => differences
                .iter()
                .map(|fact| fact.text(strings))
                .collect::<Vec<_>>()
                .join(FactList::separator(strings)),
        }
    }
}

pub trait SpokenAudioText {
    fn spoken_text(&self, strings: &Strings) -> String;
}

impl SpokenAudioText for BridgeSourceAudioSummary {
    fn spoken_text(&self, strings: &Strings) -> String {
        self.text(strings).replace('\u{a0}', " ").replace('\u{2011}', "-")
    }
}

impl BridgeText for BridgeSourceAudioDifference {
    fn text(&self, strings: &Strings) -> String {
        let values: Vec<String> = match self {
            Self::Layout { layouts } => layouts
                .iter()
                .map(|layout| {
                    match layout {
                        BridgeSourceAudioLayout::File => {
                            text!(strings, Core, "core.audio.layout.file")
                        }
                        BridgeSourceAudioLayout::Cue => {
                            text!(strings, Core, "core.audio.layout.cue")
                        }
                    }
                    .into_owned()
                })
                .collect(),
            Self::Codec { codecs } => codecs.clone(),
            Self::SampleRate { sample_rates_hz } => {
                sample_rates_hz.iter().map(|&hz| sample_rate_text(hz, strings)).collect()
            }
            Self::BitDepth { bits_per_sample } => bits_per_sample
                .iter()
                .map(|&bits| text!(strings, Core, "core.audio.bit_depth", bits).into_owned())
                .collect(),
            Self::Channels { channels } => {
                channels.iter().map(|&channels| channels_text(channels, strings)).collect()
            }
        };
        let values: Vec<_> = values.iter().map(|value| nonbreaking(value)).collect();
        strings.list().format_to_string(values.iter().map(String::as_str))
    }
}
