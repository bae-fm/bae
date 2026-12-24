use std::borrow::Cow;

use bae_bridge_albums::{
    BridgeArtistSortField, BridgeComposerSortField, BridgeHearter, BridgePictureName, BridgeRater,
    BridgeReleaseChoice,
};
use bae_bridge_people::{
    BridgeCatalogSays, BridgeFetchedSource, BridgePersonSectionKind, BridgePersonSource,
    BridgeWorkReleaseSummary,
};
use bae_bridge_settings::BridgeRatingSystem;
use bae_bridge_shared::{
    bridge_cover_image_type_key, bridge_lookup_catalog_name, BridgeCoverImageType,
    BridgeCoverLabel, BridgeFileKind, BridgeGalleryGroupKind, BridgeLinkSite, BridgeLookupCatalog,
    BridgeReleaseName, BridgeSortField, BridgeStars,
};

use super::{BridgeText, FactList, PressingText};
use crate::strings::Strings;

pub trait DisplayName {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str>;
}

pub trait Title {
    fn title(&self, strings: &Strings) -> Cow<'_, str>;
}

impl DisplayName for BridgeArtistSortField {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Name => text!(strings, Localizable, "Name"),
            Self::AlbumCount => text!(strings, Localizable, "Albums"),
        }
    }
}

impl DisplayName for BridgeComposerSortField {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Name => text!(strings, Localizable, "Name"),
            Self::WorkCount => text!(strings, Localizable, "Works"),
            Self::LinkedReleaseCount => text!(strings, Localizable, "Releases"),
        }
    }
}

impl DisplayName for BridgeSortField {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Title => text!(strings, Localizable, "Title"),
            Self::Artist => text!(strings, Localizable, "Artist"),
            Self::Year => text!(strings, Localizable, "Year"),
            Self::DateAdded => text!(strings, Localizable, "Date added"),
        }
    }
}

impl DisplayName for BridgeReleaseChoice {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        self.name.text(strings).into()
    }
}

impl BridgeText for BridgeWorkReleaseSummary {
    fn text(&self, strings: &Strings) -> String {
        let name = self.name.text(strings);
        match self.name {
            BridgeReleaseName::Named { .. } => {
                let media = PressingText::line(&self.media, strings);
                FactList::joined([Some(media.as_str()), Some(name.as_str())], strings)
            }
            BridgeReleaseName::Described { .. } | BridgeReleaseName::Numbered { .. } => name,
        }
    }
}

impl Title for BridgeRatingSystem {
    fn title(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Stars => text!(strings, Localizable, "Stars"),
            Self::Heart => text!(strings, Localizable, "Heart"),
            Self::Hidden => text!(strings, Localizable, "None"),
        }
    }
}

impl Title for BridgePersonSectionKind {
    fn title(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Albums => text!(strings, Person, "Albums"),
            Self::Works => text!(strings, Person, "Works"),
            Self::Members => text!(strings, Person, "Members"),
            Self::MemberOf => text!(strings, Person, "Member of"),
            Self::Role { heading, .. } => heading.text(strings).into(),
        }
    }
}

impl Title for BridgeGalleryGroupKind {
    fn title(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Cover => text!(strings, Core, "core.gallery.cover"),
            Self::ReleaseFiles => text!(strings, Gallery, "Your files"),
            Self::Embedded => text!(strings, Gallery, "Embedded"),
            Self::Catalog { source_name } => Cow::Borrowed(source_name),
        }
    }
}

impl BridgeText for BridgePictureName {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Cover => text!(strings, Core, "core.gallery.cover").into_owned(),
            Self::File { name } => name.clone(),
            Self::Embedded { picture_type, .. } => picture_type.text(strings),
            Self::Catalog { label } => label.text(strings),
        }
    }
}

impl BridgeText for BridgeCoverImageType {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_cover_image_type_key(*self), &[]).into_owned()
    }
}

impl BridgeText for BridgeCoverLabel {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Lead { release_group, picture_type } => {
                let picture = picture_type.text(strings);
                if *release_group {
                    text!(strings, Core, "core.cover.label.release_group", picture).into_owned()
                } else {
                    picture
                }
            }
            Self::Gallery { types, comment } if types.is_empty() => {
                if comment.is_empty() {
                    BridgeCoverImageType::Other.text(strings)
                } else {
                    comment.clone()
                }
            }
            Self::Gallery { types, .. } => {
                let types: Vec<_> = types.iter().map(|kind| kind.text(strings)).collect();
                strings.list().format_to_string(types.iter().map(String::as_str))
            }
        }
    }
}

impl BridgeText for BridgeFileKind {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Audio { format } => text!(strings, Localizable, "%@ audio", format),
            Self::Image { format } => text!(strings, Localizable, "%@ image", format),
            Self::DamagedImage => text!(strings, Localizable, "Damaged image"),
            Self::CueSheet => text!(strings, Localizable, "Cue sheet"),
            Self::RipLog => text!(strings, Localizable, "Rip log"),
            Self::AccurateRipReport => text!(strings, Localizable, "AccurateRip report"),
            Self::Playlist => text!(strings, Localizable, "Playlist"),
            Self::Text => text!(strings, Localizable, "Text"),
            Self::Pdf => text!(strings, Localizable, "PDF document"),
            Self::Other => text!(strings, Localizable, "File"),
        }
        .into_owned()
    }
}

pub trait StarsNumber {
    fn number(&self) -> u8;
}

impl StarsNumber for BridgeStars {
    fn number(&self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
        }
    }
}

impl BridgeText for BridgeRater {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::You => text!(strings, Localizable, "You"),
            Self::Member { name, stars } => {
                text!(strings, Localizable, "%@ rated it %lld", name, stars.number())
            }
        }
        .into_owned()
    }
}

impl BridgeText for BridgeHearter {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::You => text!(strings, Localizable, "You"),
            Self::Member { name } => text!(strings, Localizable, "%@ hearted it", name),
        }
        .into_owned()
    }
}

impl BridgeText for [BridgeRater] {
    fn text(&self, strings: &Strings) -> String {
        FactList::texts(self, strings)
    }
}

impl BridgeText for [BridgeHearter] {
    fn text(&self, strings: &Strings) -> String {
        FactList::texts(self, strings)
    }
}

pub fn person_picture_from_computer(strings: &Strings) -> Cow<'static, str> {
    text!(strings, Core, "ui.gpui.person.picture_from_computer")
}

pub trait SourceNamed {
    fn name(&self, strings: &Strings) -> Cow<'static, str>;
}

impl SourceNamed for BridgePersonSource {
    fn name(&self, _strings: &Strings) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::MusicBrainz => "MusicBrainz",
            Self::Discogs => "Discogs",
            Self::Wikipedia => "Wikipedia",
        })
    }
}

impl SourceNamed for BridgeFetchedSource {
    fn name(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::MusicBrainz => BridgePersonSource::MusicBrainz.name(strings),
            Self::Discogs => BridgePersonSource::Discogs.name(strings),
            Self::Wikipedia => BridgePersonSource::Wikipedia.name(strings),
            Self::Commons => text!(strings, Person, "Wikimedia Commons"),
        }
    }
}

impl SourceNamed for BridgeLinkSite {
    fn name(&self, strings: &Strings) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::Wikipedia => "Wikipedia",
            Self::Wikidata => "Wikidata",
            Self::Discogs => "Discogs",
            Self::MusicBrainz => "MusicBrainz",
            Self::AllMusic => "AllMusic",
            Self::Bandcamp => "Bandcamp",
            Self::YouTube => "YouTube",
            Self::Instagram => "Instagram",
            Self::SoundCloud => "SoundCloud",
            Self::Facebook => "Facebook",
            Self::Website => return text!(strings, Person, "Website"),
        })
    }
}

impl SourceNamed for BridgeLookupCatalog {
    fn name(&self, _strings: &Strings) -> Cow<'static, str> {
        Cow::Owned(bridge_lookup_catalog_name(*self))
    }
}

pub trait SourceNames {
    /// The names joined as alternatives, "Discogs or MusicBrainz".
    fn named(&self, strings: &Strings) -> String;
    /// The names joined as all of them, "Discogs and MusicBrainz".
    fn named_together(&self, strings: &Strings) -> String;
}

impl<T: SourceNamed> SourceNames for [T] {
    fn named(&self, strings: &Strings) -> String {
        let names: Vec<_> = self.iter().map(|source| source.name(strings)).collect();
        strings.list_or().format_to_string(names.iter().map(AsRef::as_ref))
    }

    fn named_together(&self, strings: &Strings) -> String {
        let names: Vec<_> = self.iter().map(|source| source.name(strings)).collect();
        strings.list().format_to_string(names.iter().map(AsRef::as_ref))
    }
}

pub trait CatalogSaysLine {
    fn line(&self, strings: &Strings) -> Option<String>;
}

impl CatalogSaysLine for BridgeCatalogSays {
    fn line(&self, strings: &Strings) -> Option<String> {
        let Self::MusicBrainz { disambiguation, country, begin, end, .. } = self else {
            return None;
        };
        let years = match (begin, end) {
            (Some(begin), Some(end)) => Some(text!(strings, Person, "%@ to %@", begin, end)),
            (Some(date), None) | (None, Some(date)) => Some(Cow::Borrowed(date.as_str())),
            (None, None) => None,
        };
        let parts =
            [disambiguation.as_deref(), country.as_deref(), years.as_deref()].into_iter().flatten();
        comma_line(parts.map(Cow::Borrowed), strings)
    }
}

/// `parts` in one line with the reader's comma between them, or none without a part.
pub fn comma_line<'a>(
    parts: impl IntoIterator<Item = Cow<'a, str>>,
    strings: &Strings,
) -> Option<String> {
    let mut parts = parts.into_iter();
    let first = parts.next()?;
    Some(parts.fold(first, |line, part| text!(strings, Person, "%@, %@", line, part)).into_owned())
}
