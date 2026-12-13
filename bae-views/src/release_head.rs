//! The release lines that Details shows, from one pressing read.

use bae_catalogs::records::ReleaseRecord;
use bae_records::records::release_detail::DbReleasePressing;
use bae_records::source_audio::SourceAudioSummary;
use bae_types::pressing::{
    area_term, edition_labels, edition_terms, localized, media_terms, pressing_details, FactTerm,
    TermLabel,
};
use bae_util::duration::DurationUnits;

/// Parts a surface words and joins in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactLine {
    pub separator: TermLabel,
    pub terms: Vec<FactTerm>,
}

impl FactLine {
    fn of(terms: Vec<FactTerm>) -> Option<Self> {
        (!terms.is_empty())
            .then(|| Self { separator: localized("core.audio.list_separator"), terms })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyLine {
    pub medium: Option<FactLine>,
    pub length: Option<DurationUnits>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseHead {
    pub year: Option<i32>,
    pub edition: Option<FactLine>,
    pub phone_edition: Option<FactLine>,
    pub copy: Option<CopyLine>,
    pub audio: Option<SourceAudioSummary>,
    pub catalogs: Vec<ReleaseRecord>,
}

impl ReleaseHead {
    /// The Mac shows the release year in the title block. A phone starts
    /// the edition line with that year when it differs from the album's.
    pub fn of(pressing: DbReleasePressing, album_year: Option<i32>) -> Self {
        let DbReleasePressing { year, labels, facts, duration_ms, audio, catalogs } = pressing;
        let edition_terms = edition_terms(None, edition_labels(&labels), facts.area.map(area_term));
        let phone_terms = year
            .filter(|year| Some(*year) != album_year)
            .map(|year| FactTerm::Year { year })
            .into_iter()
            .chain(edition_terms.iter().cloned())
            .collect();
        let mut medium_terms = media_terms(&facts.media);
        medium_terms.extend(pressing_details(facts.status, facts.packaging, facts.discogs_details));
        let medium = FactLine::of(medium_terms);
        let length = DurationUnits::from_millis(duration_ms);
        Self {
            year: year.or(album_year),
            edition: FactLine::of(edition_terms),
            phone_edition: FactLine::of(phone_terms),
            copy: (medium.is_some() || length.is_some()).then_some(CopyLine { medium, length }),
            audio,
            catalogs,
        }
    }
}
