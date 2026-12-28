//! What picking several pressings of one album reads onto a folder.
//!
//! What the rows agree on is applied to the draft, one field at a time, as the
//! top-ranked row spells it; a field they disagree on, or that one of them
//! leaves unstated, keeps the draft's value. Codes compare exactly — a catalog
//! number by `text_match::catalog_key`, a barcode by
//! `barcode::comparison_key` — album titles by `text_match::bare_album_title`
//! squashed, artists by `text_match::same_person_name`, label names by
//! `text_match::same_label_name`, and track titles position by position by
//! `text_match::track_title_key`, each draft track by the position of its
//! audio among the folder's. The tracks agree only where every row lists as
//! many as the folder has.

use crate::{
    CandidateDraft, Credited, RawBarcodeEdit, RawLabelEdit, RawReleaseEdit, TrackPersonAssignments,
};
use bae_types::text_match;

/// What picking one offered row reads onto the folder: its editable fields,
/// and the mediums and track places it lays the audio on.
pub(crate) struct OfferedReading {
    pub edit: RawReleaseEdit,
    pub mediums: Vec<bae_types::mediums::ReleaseMedium>,
    pub places: Vec<bae_types::mediums::TrackPlace>,
}

impl OfferedReading {
    /// What `values`, `release` read onto the folder, offer. The album year is
    /// the year the album first came out, unstated where no read page of
    /// `release` says: `values` has the pressing's year there, which pressings
    /// of one year would agree on as the album's.
    pub(crate) fn of(
        release: &bae_catalogs::source_release::SourceRelease,
        values: &bae_catalogs::release_values::ReleaseValues,
    ) -> Self {
        let mut edit = RawReleaseEdit::from_user_edit(
            crate::reading_draft::user_edit(values),
            crate::pane::CANDIDATE_TRACK_ID_PREFIX,
        );
        edit.album_year =
            release.metadata.album.first_year.map(|year| year.to_string()).unwrap_or_default();
        Self {
            edit,
            mediums: values.mediums.clone(),
            places: values.tracks.iter().map(|track| track.place).collect(),
        }
    }
}

/// `current` with every field the rows' readings `readings` agree on — the
/// top-ranked row's first — taken from them, and every other field as it is.
/// Where they share no pressing year, the year is `folder_year`, the year the
/// folder names the pressing by, when it names one. The mediums and track
/// places are taken only as a whole: when every row lays the folder's audio,
/// `units`, on the same mediums at the same places, and the draft leaves none
/// of that audio out. `new_id` names a label or barcode row the draft did not
/// have.
pub(crate) fn shared_draft(
    current: &CandidateDraft,
    units: &[crate::AudioFile],
    readings: &[OfferedReading],
    folder_year: Option<i32>,
    new_id: &mut dyn FnMut() -> String,
) -> CandidateDraft {
    let offered: Vec<RawReleaseEdit> =
        readings.iter().map(|reading| reading.edit.clone()).collect();
    let offered = offered.as_slice();
    let mut draft = current.clone();
    if let Some(title) =
        agreed(offered, |row| stated(&row.album_title), |a, b| same_album_title(a, b))
    {
        draft.album_title = title.to_string();
    }
    if let Some(artists) = agreed(
        offered,
        |row| (!row.album_person_assignments.is_empty()).then_some(&row.album_person_assignments),
        |a, b| same_people(a, b),
    ) {
        draft.album_person_assignments = artists.clone();
    }
    if let Some(year) = agreed(offered, |row| stated(&row.album_year), |a, b| a == b) {
        draft.album_year = year.to_string();
    }
    match agreed(offered, |row| stated(&row.pressing.year), |a, b| a == b) {
        Some(year) => draft.pressing.year = year.to_string(),
        None => {
            if let Some(year) = folder_year {
                draft.pressing.year = year.to_string();
            }
        }
    }
    draft.pressing.labels = shared_labels(&current.pressing.labels, offered, new_id);
    if let Some((_, barcodes)) = agreed(
        offered,
        |row| {
            let keys = barcode_keys(&row.pressing.barcodes);
            (!keys.is_empty()).then_some((keys, &row.pressing.barcodes))
        },
        |a, b| a.0 == b.0,
    ) {
        draft.pressing.barcodes = barcodes
            .iter()
            .filter(|row| !row.code.trim().is_empty())
            .map(|row| RawBarcodeEdit { code: row.code.trim().to_string(), ..row.clone() })
            .collect();
        crate::pane::keep_barcode_identities(
            &mut draft.pressing.barcodes,
            &current.pressing.barcodes,
            new_id,
        );
    }
    let facts = &mut draft.pressing.facts;
    if let Some(area) = agreed(offered, |row| row.pressing.facts.area, |a, b| a == b) {
        facts.area = Some(area);
    }
    if let Some(media) = agreed(
        offered,
        |row| (!row.pressing.facts.media.is_empty()).then_some(&row.pressing.facts.media),
        |a, b| a == b,
    ) {
        facts.media = media.clone();
    }
    if let Some(status) = agreed(offered, |row| row.pressing.facts.status, |a, b| a == b) {
        facts.status = Some(status);
    }
    if let Some(packaging) = agreed(offered, |row| row.pressing.facts.packaging, |a, b| a == b) {
        facts.packaging = Some(packaging);
    }
    if let Some(details) = agreed(
        offered,
        |row| {
            (!row.pressing.facts.discogs_details.is_empty())
                .then_some(&row.pressing.facts.discogs_details)
        },
        |a, b| a == b,
    ) {
        facts.discogs_details = details.clone();
    }
    let tracks_agree = offered.iter().all(|row| row.tracks.len() == units.len());
    if tracks_agree {
        for track in &mut draft.tracks {
            let edit = &mut track.edit;
            let position = units
                .iter()
                .position(|unit| *unit == edit.file)
                .expect("a draft's tracks play the folder's audio units");
            if let Some(title) = agreed(
                offered,
                |row| stated(&row.tracks[position].title),
                |a, b| same_track_title(a, b),
            ) {
                edit.title = title.to_string();
            }
            if let Some(artists) = agreed(
                offered,
                |row| Some(&row.tracks[position].person_assignments),
                |a, b| same_track_people(a, b),
            ) {
                edit.person_assignments = artists.clone();
            }
        }
    }
    if let Some(first) = readings.first() {
        let one_layout = readings.iter().all(|reading| {
            reading.mediums == first.mediums
                && reading.places == first.places
                && reading.places.len() == units.len()
        });
        let one_layout = one_layout && draft.tracks.len() == units.len();
        if one_layout {
            draft.mediums.clone_from(&first.mediums);
            for (track, place) in draft.tracks.iter_mut().zip(&first.places) {
                track.place = *place;
            }
        }
    }
    draft
}

/// The value every row states of one field, as the first row states it, when
/// they all agree on it; `None` when a row leaves it unstated or two rows
/// disagree.
fn agreed<'a, T>(
    rows: &'a [RawReleaseEdit],
    value: impl Fn(&'a RawReleaseEdit) -> Option<T>,
    same: impl Fn(&T, &T) -> bool,
) -> Option<T> {
    agreed_values(rows.iter().map(value), same)
}

/// The products a form's barcode rows name, each once, in order of their
/// comparison keys (see [`bae_types::barcode::comparison_key`]): two readings
/// agree on their barcodes when they name the same products, however each
/// prints them.
fn barcode_keys(rows: &[RawBarcodeEdit]) -> Vec<String> {
    let mut keys: Vec<String> =
        rows.iter().filter_map(|row| bae_types::barcode::comparison_key(&row.code).ok()).collect();
    keys.sort();
    keys.dedup();
    keys
}

/// The text of a field that states something, trimmed.
fn stated(text: &str) -> Option<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text)
}

fn same_album_title(a: &str, b: &str) -> bool {
    let key = |title: &str| text_match::squash(&text_match::bare_album_title(title));
    let a = key(a);
    !a.is_empty() && a == key(b)
}

fn same_track_title(a: &str, b: &str) -> bool {
    let a = text_match::track_title_key(a);
    !a.is_empty() && a == text_match::track_title_key(b)
}

/// Whether two readings credit the same artists in the same places, printed
/// alike: the same artist names, printed names and joins.
fn same_people(a: &[Credited], b: &[Credited]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            text_match::same_person_name(a.artist.name(), b.artist.name())
                && a.artist.printed() == b.artist.printed()
                && a.join == b.join
        })
}

fn same_track_people(a: &TrackPersonAssignments, b: &TrackPersonAssignments) -> bool {
    match (a, b) {
        (TrackPersonAssignments::AlbumPeople, TrackPersonAssignments::AlbumPeople) => true,
        (TrackPersonAssignments::Explicit(a), TrackPersonAssignments::Explicit(b)) => {
            same_people(a, b)
        }
        (TrackPersonAssignments::AlbumPeople, TrackPersonAssignments::Explicit(_))
        | (TrackPersonAssignments::Explicit(_), TrackPersonAssignments::AlbumPeople) => false,
    }
}

/// The draft's label rows with each name and catalog number the rows agree
/// on in its place. Rows that list different numbers of labels agree on none
/// of them, so the draft's stand.
fn shared_labels(
    current: &[RawLabelEdit],
    offered: &[RawReleaseEdit],
    new_id: &mut dyn FnMut() -> String,
) -> Vec<RawLabelEdit> {
    let listed = |row: &RawReleaseEdit| {
        row.pressing.labels.iter().filter(|label| !label.is_blank()).cloned().collect::<Vec<_>>()
    };
    let lists: Vec<Vec<RawLabelEdit>> = offered.iter().map(listed).collect();
    let Some(count) = lists.first().map(Vec::len) else {
        return current.to_vec();
    };
    if lists.iter().any(|list| list.len() != count) {
        return current.to_vec();
    }
    let mut labels = current.to_vec();
    if labels.len() < count {
        labels.resize_with(count, || RawLabelEdit::added(new_id()));
    }
    for (position, label) in labels.iter_mut().enumerate().take(count) {
        let names = lists.iter().map(|list| stated(&list[position].name));
        if let Some(name) = agreed_values(names, |a, b| text_match::same_label_name(a, b)) {
            label.name = name.to_string();
            // The ids every row states for the label, each where all agree.
            let ids = |id: fn(&RawLabelEdit) -> &Option<String>| {
                agreed_values(lists.iter().map(|list| id(&list[position]).as_deref()), |a, b| {
                    a == b
                })
                .map(str::to_string)
            };
            label.musicbrainz_label_id = ids(|row| &row.musicbrainz_label_id);
            label.discogs_label_id = ids(|row| &row.discogs_label_id);
        }
        let numbers = lists.iter().map(|list| {
            let number = &list[position].catalog_number;
            text_match::catalog_key(number).map(|key| (key, number.trim()))
        });
        if let Some((_, number)) = agreed_values(numbers, |a, b| a.0 == b.0) {
            label.catalog_number = number.to_string();
        }
    }
    labels
}

/// The first of `values` when every one is stated and agrees with it.
fn agreed_values<T>(
    mut values: impl Iterator<Item = Option<T>>,
    same: impl Fn(&T, &T) -> bool,
) -> Option<T> {
    let first = values.next()??;
    for other in values {
        if !same(&first, &other?) {
            return None;
        }
    }
    Some(first)
}

#[cfg(test)]
#[path = "shared_album_tests.rs"]
mod tests;
