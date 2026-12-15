//! The words a surface shows a pressing's facts in: a vocabulary value
//! worded through the string catalog or printed as it is, and the parts of a
//! line that a surface joins.

use super::{
    DiscogsDetail, EditionLabel, MediaCount, Medium, Packaging, Region, ReleaseArea, ReleaseStatus,
};

/// How a surface words one vocabulary value: through its string catalog, or
/// as the term is printed — a proper name, a size, a file type — which reads
/// the same in every language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TermLabel {
    Localized { key: String },
    Verbatim { text: String },
}

/// The label that the string catalog's `key` words.
pub fn localized(key: &str) -> TermLabel {
    TermLabel::Localized { key: key.to_string() }
}

/// The label printed as `text` in every language.
pub fn verbatim(text: &str) -> TermLabel {
    TermLabel::Verbatim { text: text.to_string() }
}

/// One part of a pressing's line, in the order a surface shows them joined
/// by its list separator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactTerm {
    /// A country, which the platform names in the reader's language from its
    /// ISO 3166-1 code.
    Country { code: String },
    /// A value worded as its label says.
    ///
    /// Not `Label`: C# nests each variant as a record in the enum's scope, and
    /// a variant named `Label` would shadow `Counted`'s `Label` member's type.
    Worded { label: TermLabel },
    /// More than one of a medium: the surface words it with
    /// `core.pressing.media_count`, its `count` and the medium's label.
    Counted { count: u32, label: TermLabel },
    /// A year, which the platform writes in the reader's digits, without a
    /// thousands separator.
    Year { year: i32 },
    /// The labels of an edition line: each label with its own catalog
    /// numbers, the surface joining the labels, and a label's numbers, with
    /// `core.label.list_separator`.
    Labels { labels: Vec<EditionLabel> },
}

/// How a medium is worded: a family a person has a word for ("vinyl",
/// "cassette") through the catalog, a format's own name ("CD", "Blu-ray") as
/// printed.
pub fn medium_label(medium: Medium) -> TermLabel {
    match medium {
        Medium::Cd => verbatim("CD"),
        Medium::Sacd => verbatim("SACD"),
        Medium::Dvd => verbatim("DVD"),
        Medium::HdDvd => verbatim("HD DVD"),
        Medium::BluRay => verbatim("Blu-ray"),
        Medium::Vinyl => localized("core.pressing.medium.vinyl"),
        Medium::Shellac => localized("core.pressing.medium.shellac"),
        Medium::Acetate => localized("core.pressing.medium.acetate"),
        Medium::Cassette => localized("core.pressing.medium.cassette"),
        Medium::Dcc => verbatim("DCC"),
        Medium::Dat => verbatim("DAT"),
        Medium::Cartridge => localized("core.pressing.medium.cartridge"),
        Medium::ReelToReel => localized("core.pressing.medium.reel_to_reel"),
        Medium::Digital => localized("core.pressing.medium.digital"),
        Medium::MiniDisc => verbatim("MiniDisc"),
        Medium::LaserDisc => verbatim("LaserDisc"),
        Medium::Cdv => verbatim("CDV"),
        Medium::VideoCd => localized("core.pressing.medium.video_cd"),
        Medium::VideoTape => localized("core.pressing.medium.video_tape"),
        Medium::FlashMemory => localized("core.pressing.medium.flash_memory"),
        Medium::Floppy => localized("core.pressing.medium.floppy"),
        Medium::Cylinder => localized("core.pressing.medium.cylinder"),
        Medium::DualDisc => verbatim("DualDisc"),
        Medium::VinylDisc => verbatim("VinylDisc"),
        Medium::DvdPlus => verbatim("DVDplus"),
        Medium::CdRecord => verbatim("CD-Record"),
        Medium::PianoRoll => localized("core.pressing.medium.piano_roll"),
        Medium::EdisonDisc => localized("core.pressing.medium.edison_disc"),
        Medium::PatheDisc => verbatim("Pathé Disc"),
        Medium::Tefifon => verbatim("Tefifon"),
        Medium::Umd => verbatim("UMD"),
        Medium::Vhd => verbatim("VHD"),
        Medium::SelectaVision => verbatim("SelectaVision"),
        Medium::Ted => verbatim("TeD"),
        Medium::Mvd => verbatim("MVD"),
        Medium::WireRecording => localized("core.pressing.medium.wire_recording"),
        Medium::FilmReel => localized("core.pressing.medium.film_reel"),
        Medium::MightyTiny => verbatim("Mighty Tiny"),
        Medium::Sopic => verbatim("Sopic"),
        Medium::KitAlbum => verbatim("KiT Album"),
        Medium::RomCartridge => localized("core.pressing.medium.rom_cartridge"),
        Medium::DataPlay => verbatim("DataPlay"),
    }
}

/// Media as a line's parts, each carrier once with its count — "2×CD",
/// "DVD".
pub fn media_terms(media: &[MediaCount]) -> Vec<FactTerm> {
    media
        .iter()
        .map(|counted| {
            let label = medium_label(counted.medium);
            match counted.count {
                1 => FactTerm::Worded { label },
                count => FactTerm::Counted { count, label },
            }
        })
        .collect()
}

/// The release year to show alongside the album's year.
pub fn edition_year(year: Option<i32>, album_year: Option<i32>) -> Option<FactTerm> {
    year.filter(|year| Some(*year) != album_year).map(|year| FactTerm::Year { year })
}

/// The year, paired labels and numbers, and area, in edition line order.
pub fn edition_terms(
    year: Option<FactTerm>,
    labels: Vec<EditionLabel>,
    area: Option<FactTerm>,
) -> Vec<FactTerm> {
    let labels = (!labels.is_empty()).then_some(FactTerm::Labels { labels });
    year.into_iter().chain(labels).chain(area).collect()
}

/// The country or region in an edition line.
pub fn area_term(area: ReleaseArea) -> FactTerm {
    match area {
        ReleaseArea::Country(country) => country_term(country.code().to_owned()),
        ReleaseArea::Region(region) => FactTerm::Worded { label: localized(&region_key(region)) },
    }
}

/// The short name for the US or UK, or a country code the app localizes.
pub fn country_term(code: String) -> FactTerm {
    let key = match code.as_str() {
        "US" => "core.pressing.country.us",
        "GB" => "core.pressing.country.uk",
        _ => return FactTerm::Country { code },
    };
    FactTerm::Worded { label: localized(key) }
}

pub fn region_key(region: Region) -> String {
    format!("core.pressing.region.{}", region.key())
}

pub fn status_key(status: ReleaseStatus) -> String {
    format!("core.pressing.status.{}", status.key())
}

pub fn packaging_key(packaging: Packaging) -> String {
    format!("core.pressing.packaging.{}", packaging.key())
}

/// The label the catalog or Discogs gives a pressing detail.
pub fn discogs_detail_label(detail: DiscogsDetail) -> TermLabel {
    match detail.wording() {
        super::discogs_detail::Wording::Word => {
            localized(&format!("core.pressing.discogs.{}", detail.key()))
        }
        super::discogs_detail::Wording::Term => verbatim(detail.term()),
    }
}

/// The named status, packaging and Discogs details in display order.
pub fn pressing_details(
    status: Option<ReleaseStatus>,
    packaging: Option<Packaging>,
    details: impl IntoIterator<Item = DiscogsDetail>,
) -> Vec<FactTerm> {
    let status =
        status.filter(|status| status.is_named()).map(|status| localized(&status_key(status)));
    let packaging = packaging.map(|packaging| localized(&packaging_key(packaging)));
    status
        .into_iter()
        .chain(packaging)
        .chain(details.into_iter().map(discogs_detail_label))
        .map(|label| FactTerm::Worded { label })
        .collect()
}
