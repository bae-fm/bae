use super::{NamePattern, NamePatternError, NamePiece, PreferencesError};
use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

/// A value a file name pattern fills in from the track being saved. The
/// extension is added by the exporter from the chosen format, not the pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveFilenameValue {
    Title,
    Artist,
    Album,
    /// The year the album first came out.
    AlbumYear,
    /// The year this release came out, else the album's.
    ReleaseYear,
    TrackNumber,
    DiscNumber,
    TrackTotal,
}

/// The pattern every save names its files by.
pub type SaveFilenamePattern = NamePattern<SaveFilenameValue>;

/// The pattern a library starts with: the zero-padded track number, a space,
/// then the title.
impl Default for SaveFilenamePattern {
    fn default() -> Self {
        NamePattern::new(vec![
            NamePiece::Value(SaveFilenameValue::TrackNumber),
            NamePiece::Text(" ".to_string()),
            NamePiece::Value(SaveFilenameValue::Title),
        ])
    }
}

impl SaveFilenamePattern {
    /// The file pattern's unused values and example name for the starting codec.
    pub(super) fn into_details(
        self,
        error: Option<NamePatternError>,
        codec: &SaveCodec,
    ) -> SaveNamePatternDetails<SaveFilenameValue> {
        use SaveFilenameValue::*;
        let values =
            [TrackNumber, Title, Artist, Album, AlbumYear, ReleaseYear, DiscNumber, TrackTotal];
        let preview = preview(&self, error, filename_sample).map(|mut parts| {
            parts.push(SaveNamePreviewPart::Text(format!(".{}", codec.extension())));
            parts
        });
        let add_values = unused_values(&self, values);
        SaveNamePatternDetails { pattern: self, add_values, preview }
    }
}

/// A value the folder name pattern of a release save fills in from the
/// release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveFolderValue {
    Artist,
    Album,
    /// The year the album first came out.
    AlbumYear,
    /// The year this release came out, else the album's.
    ReleaseYear,
    Label,
    CatalogNumber,
}

/// The pattern a release save names its folder by.
pub type SaveFolderPattern = NamePattern<SaveFolderValue>;

/// The pattern a library starts with: the artist, " - ", then the album.
impl Default for SaveFolderPattern {
    fn default() -> Self {
        NamePattern::new(vec![
            NamePiece::Value(SaveFolderValue::Artist),
            NamePiece::Text(" - ".to_string()),
            NamePiece::Value(SaveFolderValue::Album),
        ])
    }
}

impl SaveFolderPattern {
    /// The folder pattern's unused values and example name.
    pub(super) fn into_details(
        self,
        error: Option<NamePatternError>,
    ) -> SaveNamePatternDetails<SaveFolderValue> {
        use SaveFolderValue::*;
        let values = [Artist, Album, AlbumYear, ReleaseYear, Label, CatalogNumber];
        let preview = preview(&self, error, folder_sample);
        let add_values = unused_values(&self, values);
        SaveNamePatternDetails { pattern: self, add_values, preview }
    }
}

/// A name pattern with its ordered unused values and its preview or stored error.
pub struct SaveNamePatternDetails<Value> {
    pub pattern: NamePattern<Value>,
    pub add_values: Option<Vec<Value>>,
    pub preview: Result<Vec<SaveNamePreviewPart>, NamePatternError>,
}

/// Literal preview text or a sample name to translate in the reader's language.
#[derive(Debug, PartialEq, Eq)]
pub enum SaveNamePreviewPart {
    Text(String),
    TrackTitle,
    ArtistName,
    AlbumTitle,
    LabelName,
}

fn unused_values<Value: PartialEq, const N: usize>(
    pattern: &NamePattern<Value>,
    values: [Value; N],
) -> Option<Vec<Value>> {
    let choices: Vec<_> = values
        .into_iter()
        .filter(|value| {
            !pattern
                .pieces()
                .iter()
                .any(|piece| matches!(piece, NamePiece::Value(used) if used == value))
        })
        .collect();
    (!choices.is_empty()).then_some(choices)
}

fn preview<Value>(
    pattern: &NamePattern<Value>,
    error: Option<NamePatternError>,
    sample: impl Fn(&Value) -> SaveNamePreviewPart,
) -> Result<Vec<SaveNamePreviewPart>, NamePatternError> {
    if let Some(error) = error {
        return Err(error);
    }
    Ok(pattern.fill_parts(sample, |text| SaveNamePreviewPart::Text(text.into())).collect())
}

const SAMPLE_ALBUM_YEAR: &str = "1992";
const SAMPLE_RELEASE_YEAR: &str = "2020";

fn filename_sample(value: &SaveFilenameValue) -> SaveNamePreviewPart {
    use SaveNamePreviewPart::*;
    match value {
        SaveFilenameValue::Title => TrackTitle,
        SaveFilenameValue::Artist => ArtistName,
        SaveFilenameValue::Album => AlbumTitle,
        SaveFilenameValue::AlbumYear => Text(SAMPLE_ALBUM_YEAR.into()),
        SaveFilenameValue::ReleaseYear => Text(SAMPLE_RELEASE_YEAR.into()),
        SaveFilenameValue::TrackNumber => Text("04".into()),
        SaveFilenameValue::DiscNumber => Text("1".into()),
        SaveFilenameValue::TrackTotal => Text("12".into()),
    }
}

fn folder_sample(value: &SaveFolderValue) -> SaveNamePreviewPart {
    use SaveNamePreviewPart::*;
    match value {
        SaveFolderValue::Artist => ArtistName,
        SaveFolderValue::Album => AlbumTitle,
        SaveFolderValue::AlbumYear => Text(SAMPLE_ALBUM_YEAR.into()),
        SaveFolderValue::ReleaseYear => Text(SAMPLE_RELEASE_YEAR.into()),
        SaveFolderValue::Label => LabelName,
        SaveFolderValue::CatalogNumber => Text("HR-1042".into()),
    }
}

/// The bit depth a lossless save format writes: the depth of the track being
/// saved, or 16 bits for players that can't take more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveBitDepth {
    SameAsSource,
    Bits16,
}

impl SaveBitDepth {
    /// The bits per sample a file is written at, for a source track stored at
    /// `source`. A source with no depth of its own is lossy audio, which a
    /// decoder hands out at 16 bits.
    pub fn bits(self, source: Option<NonZeroU32>) -> u32 {
        match self {
            Self::SameAsSource => source.map_or(16, NonZeroU32::get),
            Self::Bits16 => 16,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveCodec {
    Flac { bit_depth: SaveBitDepth },
    Mp3 { bitrate_kbps: u32 },
    Aac { bitrate_kbps: u32 },
    OpusOgg { bitrate_kbps: u32 },
    Wav { bit_depth: SaveBitDepth },
    Aiff { bit_depth: SaveBitDepth },
}

/// The ten digits a language writes numbers with: the zero digit and the nine
/// characters after it. It holds only a run of ten decimal digits, so a name
/// built from it reads back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Numerals {
    zero: char,
}

impl Numerals {
    /// The digits 0 to 9.
    #[cfg(test)]
    pub const LATIN: Numerals = Numerals { zero: '0' };

    /// The numerals whose zero is `zero_digit`, the text a language writes the
    /// number 0 as. It must be one character that starts a run of ten decimal
    /// digits (Arabic-Indic "٠" is one, a letter or "9" is not).
    pub fn from_zero_digit(zero_digit: &str) -> Result<Self, PreferencesError> {
        let mut chars = zero_digit.chars();
        let (Some(zero), None) = (chars.next(), chars.next()) else {
            return Err(PreferencesError::Invalid(format!(
                "the zero digit {zero_digit:?} is not one character"
            )));
        };
        let run = (0..10).all(|offset| {
            char::from_u32(zero as u32 + offset).is_some_and(|digit| digit.is_numeric())
        });
        // A run that starts mid-way (the "1" of 0 to 9) is not a zero.
        let starts_run = (zero as u32)
            .checked_sub(1)
            .and_then(char::from_u32)
            .is_none_or(|before| !before.is_numeric());
        if run && starts_run {
            Ok(Self { zero })
        } else {
            Err(PreferencesError::Invalid(format!(
                "{zero:?} does not start a run of ten decimal digits"
            )))
        }
    }

    /// `number` written in these digits.
    pub fn write(self, number: u32) -> String {
        number
            .to_string()
            .chars()
            .map(|digit| {
                let value = digit.to_digit(10).expect("a number prints decimal digits");
                self.digit(value)
            })
            .collect()
    }

    /// The number `text` writes in these digits; `None` for an empty text, a
    /// character that is not one of these ten, or a number past `u32`.
    pub fn read(self, text: &str) -> Option<u32> {
        if text.is_empty() {
            return None;
        }
        text.chars()
            .map(|character| (character as u32).checked_sub(self.zero as u32).filter(|v| *v < 10))
            .try_fold(0u32, |sum, value| sum.checked_mul(10)?.checked_add(value?))
    }

    fn digit(self, value: u32) -> char {
        char::from_u32(self.zero as u32 + value).expect("from_zero_digit checked the run")
    }
}

/// A format a preset saves as. Each codec is one format at its own settings:
/// a lossless format's bit depth or a lossy one's bitrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFormat {
    Flac,
    Mp3,
    Aac,
    OpusOgg,
    Wav,
    Aiff,
}

impl SaveFormat {
    /// Every format, in the order a format picker offers them: the lossless
    /// formats, then the lossy ones.
    pub const ALL: [SaveFormat; 6] =
        [Self::Flac, Self::Wav, Self::Aiff, Self::Mp3, Self::Aac, Self::OpusOgg];

    /// [`Self::ALL`] in its runs of lossless and of lossy formats, which a
    /// picker sets apart.
    pub fn groups() -> Vec<Vec<SaveFormat>> {
        Self::ALL
            .chunk_by(|a, b| a.bitrates_kbps().is_some() == b.bitrates_kbps().is_some())
            .map(<[SaveFormat]>::to_vec)
            .collect()
    }

    /// The codec a preset of this format starts at.
    pub fn default_codec(self) -> SaveCodec {
        match self {
            Self::Flac => SaveCodec::Flac { bit_depth: SaveBitDepth::SameAsSource },
            Self::Mp3 => SaveCodec::Mp3 { bitrate_kbps: 320 },
            Self::Aac => SaveCodec::Aac { bitrate_kbps: 256 },
            Self::OpusOgg => SaveCodec::OpusOgg { bitrate_kbps: 192 },
            Self::Wav => SaveCodec::Wav { bit_depth: SaveBitDepth::SameAsSource },
            Self::Aiff => SaveCodec::Aiff { bit_depth: SaveBitDepth::SameAsSource },
        }
    }

    /// The bitrates a lossy format saves at, in kbps, lowest first: the ones
    /// its encoder writes. `None` for a lossless format, which has a bit depth
    /// instead.
    pub fn bitrates_kbps(self) -> Option<&'static [u32]> {
        match self {
            // libmp3lame's constant bitrates; anything between is rounded.
            Self::Mp3 => Some(&[32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320]),
            Self::Aac => Some(&[96, 128, 160, 192, 256, 320]),
            Self::OpusOgg => Some(&[64, 96, 128, 160, 192, 256]),
            Self::Flac | Self::Wav | Self::Aiff => None,
        }
    }

    /// The name a new preset of this format starts with: the format's name,
    /// or with the first free number from 2 ("FLAC (2)") when `taken` has it,
    /// the number written in `numerals`.
    pub fn free_name(self, taken: &[&str], numerals: Numerals) -> String {
        let name = self.name();
        if !taken.contains(&name) {
            return name.to_string();
        }
        // Some candidate among the first `taken.len() + 1` numbers is free, so
        // the loop ends, and `number` never passes `taken.len() + 2`.
        let mut number = 2u32;
        loop {
            let candidate = format!("{name} ({})", numerals.write(number));
            if !taken.contains(&candidate.as_str()) {
                return candidate;
            }
            number += 1;
        }
    }

    /// Whether `name` is what `free_name` makes for this format: its name,
    /// alone or with a number from 2 written in `numerals`.
    fn is_prefill(self, name: &str, numerals: Numerals) -> bool {
        let format_name = self.name();
        name == format_name
            || name
                .strip_prefix(format_name)
                .and_then(|rest| rest.strip_prefix(" ("))
                .and_then(|rest| rest.strip_suffix(')'))
                .and_then(|number| numerals.read(number))
                .is_some_and(|number| number >= 2)
    }

    /// The name of a preset whose format changes from `from` to `to`: a name
    /// still `from`'s prefill becomes `to`'s, free among `taken`; a name the
    /// person wrote stays.
    fn name_after_change(
        name: &str,
        from: Self,
        to: Self,
        taken: &[&str],
        numerals: Numerals,
    ) -> String {
        if from.is_prefill(name, numerals) {
            to.free_name(taken, numerals)
        } else {
            name.to_string()
        }
    }

    /// The format's name, a proper noun shown as-is in every locale; a new
    /// preset of the format is named it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Flac => "FLAC",
            Self::Mp3 => "MP3",
            Self::Aac => "AAC",
            Self::OpusOgg => "Opus",
            Self::Wav => "WAV",
            Self::Aiff => "AIFF",
        }
    }
}

impl SaveCodec {
    pub fn format(&self) -> SaveFormat {
        match self {
            Self::Flac { .. } => SaveFormat::Flac,
            Self::Mp3 { .. } => SaveFormat::Mp3,
            Self::Aac { .. } => SaveFormat::Aac,
            Self::OpusOgg { .. } => SaveFormat::OpusOgg,
            Self::Wav { .. } => SaveFormat::Wav,
            Self::Aiff { .. } => SaveFormat::Aiff,
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Self::Flac { .. } => "flac",
            Self::Mp3 { .. } => "mp3",
            Self::Aac { .. } => "m4a",
            Self::OpusOgg { .. } => "ogg",
            Self::Wav { .. } => "wav",
            Self::Aiff { .. } => "aiff",
        }
    }

    /// This codec's setting under `format`: the bit depth carries across
    /// lossless formats, the bitrate across lossy ones (to the nearest the new
    /// format writes, the lower of two equally near); a switch between
    /// lossless and lossy starts the new format's own codec.
    pub fn switched_to(&self, format: SaveFormat) -> SaveCodec {
        let start = format.default_codec();
        match (self, &start) {
            (
                Self::Flac { bit_depth } | Self::Wav { bit_depth } | Self::Aiff { bit_depth },
                SaveCodec::Flac { .. } | SaveCodec::Wav { .. } | SaveCodec::Aiff { .. },
            ) => start.with_bit_depth(*bit_depth),
            (
                Self::Mp3 { bitrate_kbps }
                | Self::Aac { bitrate_kbps }
                | Self::OpusOgg { bitrate_kbps },
                SaveCodec::Mp3 { .. } | SaveCodec::Aac { .. } | SaveCodec::OpusOgg { .. },
            ) => {
                let accepted = format.bitrates_kbps().expect("a lossy format lists bitrates");
                let nearest = *accepted
                    .iter()
                    .min_by_key(|accepted| accepted.abs_diff(*bitrate_kbps))
                    .expect("a lossy format lists at least one bitrate");
                start.with_bitrate_kbps(nearest)
            }
            _ => start,
        }
    }

    /// This lossless codec at `bit_depth`; a lossy codec has none to set.
    fn with_bit_depth(self, bit_depth: SaveBitDepth) -> SaveCodec {
        match self {
            Self::Flac { .. } => Self::Flac { bit_depth },
            Self::Wav { .. } => Self::Wav { bit_depth },
            Self::Aiff { .. } => Self::Aiff { bit_depth },
            Self::Mp3 { .. } | Self::Aac { .. } | Self::OpusOgg { .. } => self,
        }
    }

    /// This lossy codec at `bitrate_kbps`; a lossless codec has none to set.
    fn with_bitrate_kbps(self, bitrate_kbps: u32) -> SaveCodec {
        match self {
            Self::Mp3 { .. } => Self::Mp3 { bitrate_kbps },
            Self::Aac { .. } => Self::Aac { bitrate_kbps },
            Self::OpusOgg { .. } => Self::OpusOgg { bitrate_kbps },
            Self::Flac { .. } | Self::Wav { .. } | Self::Aiff { .. } => self,
        }
    }
}

/// The one setting of a codec's quality: a lossless codec's bit depth or a
/// lossy one's bitrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveQuality {
    BitDepth(SaveBitDepth),
    BitrateKbps(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavePreset {
    pub id: String,
    pub name: String,
    pub codec: SaveCodec,
}

/// The settings every save format shares, all on to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveExtras {
    /// Whether each saved file embeds the release's cover art. When false,
    /// the cover is never read for embedding.
    pub embed_cover: bool,
    /// Whether a release save writes the release's cover as `cover.jpg` in its
    /// folder.
    pub cover_file: bool,
    /// Whether each saved file carries ReplayGain tags from the loudness
    /// measured at import.
    pub loudness_tags: bool,
}

impl Default for SaveExtras {
    fn default() -> Self {
        Self { embed_cover: true, cover_file: true, loudness_tags: true }
    }
}

impl SavePreset {
    /// The preset a person adds to their list: FLAC at its starting codec,
    /// named for the format with the next free number (`SaveFormat::free_name`)
    /// in `numerals`,
    /// embedding the cover, under an id from `ids`.
    fn new_flac(ids: &dyn coven::IdSource, existing: &[SavePreset], numerals: Numerals) -> Self {
        let format = SaveFormat::Flac;
        let taken: Vec<&str> = existing.iter().map(|preset| preset.name.as_str()).collect();
        SavePreset {
            id: ids.new_id().simple().to_string(),
            name: format.free_name(&taken, numerals),
            codec: format.default_codec(),
        }
    }

    /// Whether a format of `presets` can be deleted: the only one left cannot.
    pub fn can_delete(presets: &[SavePreset]) -> bool {
        presets.len() > 1
    }

    /// Whether a format other than `own_id` is already named `name`.
    pub fn name_taken(name: &str, own_id: &str, presets: &[SavePreset]) -> bool {
        presets.iter().any(|preset| preset.id != own_id && preset.name == name)
    }

    pub fn validate(&self) -> Result<(), PreferencesError> {
        if self.id.trim().is_empty() {
            return Err(PreferencesError::Invalid("export preset id is empty".to_string()));
        }
        if self.name.trim().is_empty() {
            return Err(PreferencesError::Invalid(format!(
                "export preset {} has an empty name",
                self.id
            )));
        }
        if let SaveCodec::Mp3 { bitrate_kbps }
        | SaveCodec::Aac { bitrate_kbps }
        | SaveCodec::OpusOgg { bitrate_kbps } = self.codec
        {
            let format = self.codec.format();
            let accepted = format.bitrates_kbps().expect("a lossy format lists its bitrates");
            if !accepted.contains(&bitrate_kbps) {
                return Err(PreferencesError::Invalid(format!(
                    "export preset {} has unsupported {} bitrate {}",
                    self.id,
                    format.name(),
                    bitrate_kbps
                )));
            }
        }
        Ok(())
    }
}

/// The presets the schema writes into a new library, for tests that build
/// preferences without one.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn default_save_presets() -> Vec<SavePreset> {
    vec![
        SavePreset {
            id: "flac".to_string(),
            name: "FLAC".to_string(),
            codec: SaveFormat::Flac.default_codec(),
        },
        SavePreset {
            id: "mp3".to_string(),
            name: "MP3".to_string(),
            codec: SaveFormat::Mp3.default_codec(),
        },
    ]
}

/// The rules that keep the save presets right: no two share a name or an id,
/// one is always left, and the last-used one is always a preset that exists.
impl super::SaveSettings {
    /// Add a FLAC preset after the others, as [`SavePreset::new_flac`] makes it beside the
    /// stored ones, and answer its id.
    pub fn add_new_save_preset(&mut self, ids: &dyn coven::IdSource, numerals: Numerals) -> String {
        let preset = SavePreset::new_flac(ids, &self.presets, numerals);
        let id = preset.id.clone();
        self.presets.push(preset);
        id
    }

    /// Rename the save preset `id` to `name`. This returns `NameTaken` when
    /// another preset has the name, and an `Invalid` error when the name is
    /// blank or no preset has the id.
    pub fn rename_save_preset(&mut self, id: &str, name: String) -> Result<(), PreferencesError> {
        self.change_save_preset(id, |stored, presets| {
            if SavePreset::name_taken(&name, id, presets) {
                return Err(PreferencesError::NameTaken(name));
            }
            let renamed = SavePreset { name, ..stored.clone() };
            renamed.validate()?;
            Ok(renamed)
        })
    }

    /// Set the bit depth or the bitrate of the save preset `id`. This returns
    /// an `Invalid` error for a bit depth on a lossy codec, a bitrate on a
    /// lossless one, a bitrate the codec's format does not list, and when no
    /// preset has the id.
    pub fn change_save_preset_quality(
        &mut self,
        id: &str,
        quality: SaveQuality,
    ) -> Result<(), PreferencesError> {
        self.change_save_preset(id, |stored, _| {
            let format = stored.codec.format();
            let codec = match quality {
                SaveQuality::BitDepth(bit_depth) if format.bitrates_kbps().is_none() => {
                    stored.codec.clone().with_bit_depth(bit_depth)
                }
                SaveQuality::BitrateKbps(kbps) if format.bitrates_kbps().is_some() => {
                    stored.codec.clone().with_bitrate_kbps(kbps)
                }
                SaveQuality::BitDepth(_) | SaveQuality::BitrateKbps(_) => {
                    return Err(PreferencesError::Invalid(format!(
                        "a {} export preset has no {quality:?}",
                        format.name()
                    )));
                }
            };
            let changed = SavePreset { codec, ..stored.clone() };
            changed.validate()?;
            Ok(changed)
        })
    }

    /// Switch the save preset `id` to `format`: its codec keeps the setting
    /// that still applies, and a name still as it was made follows the new
    /// format, free among the other presets' names, any number in it written
    /// in `numerals`. This returns an `Invalid` error when no preset has the
    /// id.
    pub fn change_save_preset_format(
        &mut self,
        id: &str,
        format: SaveFormat,
        numerals: Numerals,
    ) -> Result<(), PreferencesError> {
        self.change_save_preset(id, |stored, presets| {
            let taken: Vec<&str> = presets
                .iter()
                .filter(|other| other.id != id)
                .map(|other| other.name.as_str())
                .collect();
            // The name is free among the others and the codec offers its
            // setting, so the switched preset needs no check.
            Ok(SavePreset {
                id: stored.id.clone(),
                name: SaveFormat::name_after_change(
                    &stored.name,
                    stored.codec.format(),
                    format,
                    &taken,
                    numerals,
                ),
                codec: stored.codec.clone().switched_to(format),
            })
        })
    }

    /// Store what `change` makes of the save preset `id` and of the stored
    /// presets, in its place and in the last-used copy of it. A `change` that
    /// fails stores nothing.
    fn change_save_preset(
        &mut self,
        id: &str,
        change: impl FnOnce(&SavePreset, &[SavePreset]) -> Result<SavePreset, PreferencesError>,
    ) -> Result<(), PreferencesError> {
        let place = self
            .presets
            .iter()
            .position(|stored| stored.id == id)
            .ok_or_else(|| no_save_preset(id))?;
        let changed = change(&self.presets[place], &self.presets)?;
        if self.last_save_preset.id == id {
            self.last_save_preset = changed.clone();
        }
        self.presets[place] = changed;
        Ok(())
    }

    /// Delete the save preset `id`. When it is the last-used one, the first
    /// preset left becomes the last-used one. This refuses to delete the
    /// only preset left.
    pub fn delete_save_preset(&mut self, id: &str) -> Result<(), PreferencesError> {
        let place = self
            .presets
            .iter()
            .position(|stored| stored.id == id)
            .ok_or_else(|| no_save_preset(id))?;
        if !SavePreset::can_delete(&self.presets) {
            return Err(PreferencesError::Invalid(
                "at least one export preset must remain".to_string(),
            ));
        }
        self.presets.remove(place);
        if self.last_save_preset.id == id {
            self.last_save_preset = self.presets[0].clone();
        }
        Ok(())
    }
}

fn no_save_preset(id: &str) -> PreferencesError {
    PreferencesError::Invalid(format!("no export preset {id}"))
}

#[cfg(test)]
#[path = "save_tests.rs"]
mod tests;
