//! The pieces of the file and folder name patterns, as a field with chips holds them, and the
//! words for their values and for what a pattern says of itself.

use bae_gpui_bae_kit::{
    strings::Strings, text, BridgeNamePatternError, BridgeSaveFilenamePiece,
    BridgeSaveFilenameValue, BridgeSaveFolderPiece, BridgeSaveFolderValue, BridgeSaveNameNote,
    BridgeSaveNamePreviewPart,
};
use bae_gpui_components::FileNameNote;
use bae_gpui_form_fields::{ChipValue, FieldPiece};
use gpui::SharedString;

/// A piece of one of the patterns: a value, or typed text.
pub(crate) trait NamePiece: Sized + 'static {
    type NameValue: Copy + PartialEq + 'static;

    /// Every value the field draws as a chip, in the order of its chips.
    const VALUES: &'static [Self::NameValue];

    fn of_value(value: Self::NameValue) -> Self;
    fn of_text(text: String) -> Self;
    /// The value the piece stands for, or the text typed in it.
    fn content(&self) -> Result<Self::NameValue, &str>;
    /// The chip of `value`: its name on the clipboard and its words.
    fn chip(value: Self::NameValue, strings: &Strings) -> ChipValue;
}

/// The chips of a field of `P`, in the words of a language.
pub(crate) fn chips<P: NamePiece>(strings: &Strings) -> Vec<ChipValue> {
    P::VALUES.iter().map(|&value| P::chip(value, strings)).collect()
}

/// The place of `value` among the chips of a field of `P`.
pub(crate) fn chip_index<P: NamePiece>(value: P::NameValue) -> usize {
    P::VALUES
        .iter()
        .position(|&known| known == value)
        .expect("the field's chips are every value of its pattern")
}

pub(crate) fn field_pieces<P: NamePiece>(pieces: &[P]) -> Vec<FieldPiece> {
    pieces
        .iter()
        .map(|piece| match piece.content() {
            Ok(value) => FieldPiece::Chip(chip_index::<P>(value)),
            Err(text) => FieldPiece::Text(text.to_owned()),
        })
        .collect()
}

pub(crate) fn pattern_pieces<P: NamePiece>(pieces: Vec<FieldPiece>) -> Vec<P> {
    pieces
        .into_iter()
        .map(|piece| match piece {
            FieldPiece::Chip(index) => P::of_value(P::VALUES[index]),
            FieldPiece::Text(text) => P::of_text(text),
        })
        .collect()
}

impl NamePiece for BridgeSaveFilenamePiece {
    type NameValue = BridgeSaveFilenameValue;

    const VALUES: &'static [Self::NameValue] = &[
        BridgeSaveFilenameValue::TrackNumber,
        BridgeSaveFilenameValue::Title,
        BridgeSaveFilenameValue::Artist,
        BridgeSaveFilenameValue::Album,
        BridgeSaveFilenameValue::AlbumYear,
        BridgeSaveFilenameValue::ReleaseYear,
        BridgeSaveFilenameValue::DiscNumber,
        BridgeSaveFilenameValue::TrackTotal,
    ];

    fn of_value(value: Self::NameValue) -> Self {
        Self::Value { value }
    }

    fn of_text(text: String) -> Self {
        Self::Text { text }
    }

    fn content(&self) -> Result<Self::NameValue, &str> {
        match self {
            Self::Value { value } => Ok(*value),
            Self::Text { text } => Err(text),
        }
    }

    fn chip(value: Self::NameValue, strings: &Strings) -> ChipValue {
        use BridgeSaveFilenameValue as File;
        let (kind, name) = match value {
            File::Title => ("title", text!(strings, Localizable, "Title")),
            File::Artist => ("artist", text!(strings, Localizable, "Artist")),
            File::Album => ("album", text!(strings, Localizable, "Album")),
            File::AlbumYear => ("albumYear", text!(strings, Localizable, "Album year")),
            File::ReleaseYear => ("releaseYear", text!(strings, Localizable, "Release year")),
            File::TrackNumber => ("trackNumber", text!(strings, Localizable, "Track №")),
            File::DiscNumber => ("discNumber", text!(strings, Localizable, "Disc №")),
            File::TrackTotal => ("trackTotal", text!(strings, Localizable, "Track total")),
        };
        ChipValue { kind, name: name.into_owned().into() }
    }
}

impl NamePiece for BridgeSaveFolderPiece {
    type NameValue = BridgeSaveFolderValue;

    const VALUES: &'static [Self::NameValue] = &[
        BridgeSaveFolderValue::Artist,
        BridgeSaveFolderValue::Album,
        BridgeSaveFolderValue::AlbumYear,
        BridgeSaveFolderValue::ReleaseYear,
        BridgeSaveFolderValue::Label,
        BridgeSaveFolderValue::CatalogNumber,
    ];

    fn of_value(value: Self::NameValue) -> Self {
        Self::Value { value }
    }

    fn of_text(text: String) -> Self {
        Self::Text { text }
    }

    fn content(&self) -> Result<Self::NameValue, &str> {
        match self {
            Self::Value { value } => Ok(*value),
            Self::Text { text } => Err(text),
        }
    }

    fn chip(value: Self::NameValue, strings: &Strings) -> ChipValue {
        use BridgeSaveFolderValue as Folder;
        let (kind, name) = match value {
            Folder::Artist => ("artist", text!(strings, Localizable, "Artist")),
            Folder::Album => ("album", text!(strings, Localizable, "Album")),
            Folder::AlbumYear => ("albumYear", text!(strings, Localizable, "Album year")),
            Folder::ReleaseYear => ("releaseYear", text!(strings, Localizable, "Release year")),
            Folder::Label => ("label", text!(strings, Localizable, "Label")),
            Folder::CatalogNumber => {
                ("catalogNumber", text!(strings, Localizable, "Catalog number"))
            }
        };
        ChipValue { kind, name: name.into_owned().into() }
    }
}

/// The preview of a name, or why the pattern can't make one, in the field's words.
pub(crate) fn note_words(note: &BridgeSaveNameNote, strings: &Strings) -> FileNameNote {
    match note {
        BridgeSaveNameNote::Preview { parts } => {
            let name: String = parts.iter().map(|part| preview_words(part, strings)).collect();
            FileNameNote::Preview(name.into())
        }
        BridgeSaveNameNote::Invalid { error } => FileNameNote::Error(error_words(error, strings)),
    }
}

fn preview_words(part: &BridgeSaveNamePreviewPart, strings: &Strings) -> String {
    match part {
        BridgeSaveNamePreviewPart::Text { text } => text.clone(),
        BridgeSaveNamePreviewPart::TrackTitle => {
            text!(strings, Localizable, "Track title").into_owned()
        }
        BridgeSaveNamePreviewPart::ArtistName => {
            text!(strings, Localizable, "Artist name").into_owned()
        }
        BridgeSaveNamePreviewPart::AlbumTitle => {
            text!(strings, Localizable, "Album title").into_owned()
        }
        BridgeSaveNamePreviewPart::LabelName => {
            text!(strings, Localizable, "Label name").into_owned()
        }
    }
}

fn error_words(error: &BridgeNamePatternError, strings: &Strings) -> SharedString {
    match error {
        BridgeNamePatternError::Empty => text!(strings, Localizable, "A name cannot be empty."),
        BridgeNamePatternError::StartsWithDot => {
            text!(strings, Localizable, "A name cannot start with a dot.")
        }
        BridgeNamePatternError::ForbiddenCharacter { character } => {
            text!(strings, Localizable, "A name cannot contain “%@”.", character.as_str())
        }
    }
    .into_owned()
    .into()
}
