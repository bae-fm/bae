//! Libraries whose Save as pane shots and tests draw.

use bae_gpui_bae_kit::{
    BridgeNamePatternError, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSaveFilenamePattern,
    BridgeSaveFilenamePiece, BridgeSaveFilenameValue, BridgeSaveFolderPattern,
    BridgeSaveFolderPiece, BridgeSaveFolderValue, BridgeSaveNameNote, BridgeSaveNamePreviewPart,
    BridgeSavePreset,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

fn format(id: &str, name: &str, codec: BridgeSaveCodec) -> BridgeSavePreset {
    BridgeSavePreset { id: id.into(), name: name.into(), codec }
}

fn flac() -> BridgeSavePreset {
    let bit_depth = BridgeSaveBitDepth::SameAsSource;
    format("flac", "FLAC", BridgeSaveCodec::Flac { bit_depth })
}

fn mp3() -> BridgeSavePreset {
    format("mp3", "MP3", BridgeSaveCodec::Mp3 { bitrate_kbps: 320 })
}

fn phone() -> BridgeSavePreset {
    format("phone", "Phone", BridgeSaveCodec::Aac { bitrate_kbps: 256 })
}

fn text(words: &str) -> BridgeSaveNamePreviewPart {
    BridgeSaveNamePreviewPart::Text { text: words.into() }
}

/// The file name pattern that the track number and the title make.
fn filename_pattern() -> BridgeSaveFilenamePattern {
    use BridgeSaveFilenameValue as File;
    BridgeSaveFilenamePattern {
        pieces: vec![
            BridgeSaveFilenamePiece::Value { value: File::TrackNumber },
            BridgeSaveFilenamePiece::Text { text: " ".into() },
            BridgeSaveFilenamePiece::Value { value: File::Title },
        ],
        note: BridgeSaveNameNote::Preview {
            parts: vec![text("04 "), BridgeSaveNamePreviewPart::TrackTitle, text(".flac")],
        },
        add_values: Some(vec![
            File::Artist,
            File::Album,
            File::AlbumYear,
            File::ReleaseYear,
            File::DiscNumber,
            File::TrackTotal,
        ]),
    }
}

/// The folder name pattern of the artist and the album with `between` them.
fn folder_pattern(between: &str, note: BridgeSaveNameNote) -> BridgeSaveFolderPattern {
    use BridgeSaveFolderValue as Folder;
    BridgeSaveFolderPattern {
        pieces: vec![
            BridgeSaveFolderPiece::Value { value: Folder::Artist },
            BridgeSaveFolderPiece::Text { text: between.into() },
            BridgeSaveFolderPiece::Value { value: Folder::Album },
        ],
        note,
        add_values: Some(vec![
            Folder::AlbumYear,
            Folder::ReleaseYear,
            Folder::Label,
            Folder::CatalogNumber,
        ]),
    }
}

/// A library that saves in `formats`, whose names make an example.
fn saving(formats: Vec<BridgeSavePreset>) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    save_in(&mut library, formats);
    library
}

/// Has `library` save in `formats`, with names that make an example.
fn save_in(library: &mut FakeLibrary, formats: Vec<BridgeSavePreset>) {
    let saving = &mut library.seed.as_mut().expect("the library has a seed").saving;
    saving.can_delete_save_preset = formats.len() > 1;
    saving.last_save_preset = formats[0].clone();
    saving.save_presets = formats;
    saving.filename_pattern = filename_pattern();
    let note = BridgeSaveNameNote::Preview {
        parts: vec![
            BridgeSaveNamePreviewPart::ArtistName,
            text(" - "),
            BridgeSaveNamePreviewPart::AlbumTitle,
        ],
    };
    saving.folder_pattern = folder_pattern(" - ", note);
}

/// Three formats: FLAC, MP3 and one for a phone.
pub fn formats() -> FakeBridgeHost {
    FakeBridgeHost::with_library(saving(vec![flac(), mp3(), phone()]))
}

/// Has `library` save in the formats of [`formats`], and add a second FLAC format when the
/// person adds one.
pub(crate) fn save_in_formats_and_add(library: &mut FakeLibrary) {
    save_in(library, vec![flac(), mp3(), phone()]);
    library.script_saving = Some(|stored| {
        let bit_depth = BridgeSaveBitDepth::SameAsSource;
        let added = format("flac-2", "FLAC (2)", BridgeSaveCodec::Flac { bit_depth });
        let mut new_presets = stored.new_presets.lock().expect("the fake's new formats");
        // Core numbers the new format's name with the digits of the app's language.
        new_presets.set("0".into(), vec![Ok(added)]);
    });
}

/// One format, which can't be deleted.
pub fn last_format() -> FakeBridgeHost {
    FakeBridgeHost::with_library(saving(vec![flac()]))
}

/// The three formats, where the folder name pattern has a character a name can't have.
pub fn invalid_name() -> FakeBridgeHost {
    let mut library = saving(vec![flac(), mp3(), phone()]);
    let error = BridgeNamePatternError::ForbiddenCharacter { character: "/".into() };
    let seed = library.seed.as_mut().expect("the library has a seed");
    seed.saving.folder_pattern = folder_pattern(" / ", BridgeSaveNameNote::Invalid { error });
    FakeBridgeHost::with_library(library)
}

/// A library with a format of each kind.
pub fn every_format() -> FakeLibrary {
    let same = BridgeSaveBitDepth::SameAsSource;
    saving(vec![
        flac(),
        format("wav", "WAV", BridgeSaveCodec::Wav { bit_depth: same }),
        format("aiff", "AIFF", BridgeSaveCodec::Aiff { bit_depth: same }),
        mp3(),
        format("aac", "AAC", BridgeSaveCodec::Aac { bitrate_kbps: 256 }),
        format("opus", "Opus", BridgeSaveCodec::OpusOgg { bitrate_kbps: 192 }),
    ])
}
