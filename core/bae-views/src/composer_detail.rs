//! A composer's page's rows, `composer_detail_row`, which holds each page's
//! rows in the page's order, and the order of the tracks a page credits. The
//! apps' interface reads the rows through [`ComposerPageListing`].
//!
//! Its tables and the triggers keeping them are `composer_detail.sql`.

use super::*;
use crate::track_lists::track_ids;

// Each row of each composer's page: the composer, the part of the page, the
// group, what the page orders it by and the work or credit it shows.
coven::fragment!(
    ComposerPageListing complete {
        entry: sql,
        person_id: sql,
        section: sql,
        group_id: sql,
        group_title_sort_key: sql,
        sort_group_album: sql,
        sort_group_order: sql,
        sort_place: sql,
        sort_title: sql,
        sort_position: sql,
        place: sql,
        item_id: sql
    },
    r#"
    SELECT listing.entry, listing.person_id, listing.section, listing.group_id,
           listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order,
           listing.sort_place, listing.sort_title, listing.sort_position, listing.place,
           listing.item_id
    FROM composer_detail_row AS listing
"#
);

// The rows of the composer `artist`'s page, in the order it lists them.
#[cfg(test)]
coven::read!(
    ComposerPageItems(artist: String) { section: i64, item_id: String },
    r#"
    SELECT listing.section, listing.item_id
    FROM composer_detail_row AS listing
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
"#
);

impl LibraryViews {
    /// The tracks of the composer `person_id`'s unlinked track credits from
    /// `anchor` to `target` in the order their page lists them, each track
    /// once at its first credit.
    pub async fn composer_credit_track_range(
        &self,
        person_id: String,
        anchor: String,
        target: String,
    ) -> Result<Vec<String>, DbError> {
        let statement = ComposerCreditTrackRangeParams { artist: person_id, anchor, target };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    /// The tracks of `picked` that the composer `person_id`'s page credits, in
    /// the order it lists them.
    pub async fn composer_credit_picked_tracks(
        &self,
        person_id: String,
        picked: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        let picked = serde_json::json!(picked).to_string();
        let statement = ComposerCreditPickedTracksParams { artist: person_id, picked };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }
}

// The track credits of the composer `artist`'s page numbered from 1 in its
// order: the tracks of its unlinked track credits, one row for each credit.
coven::fragment!(
    ComposerCreditsOrdered(artist: String) { track_id: sql, place: sql },
    r#"
    SELECT track_credit.track_id,
           ROW_NUMBER() OVER (ORDER BY listing.group_title_sort_key, listing.sort_group_album,
                                       listing.sort_group_order, listing.group_id,
                                       listing.sort_place, listing.sort_title,
                                       listing.sort_position, listing.item_id) AS place
    FROM composer_detail_row AS listing
    JOIN @bae_records::records::browse_fragments::TrackRoleCredit AS track_credit
      ON track_credit.role_id = listing.item_id
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section = 2
"#
);

// The tracks of the composer `artist`'s track credits from `anchor` to `target` in the order its page lists them.
coven::read!(
    ComposerCreditTrackRange(artist: String, anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::composer_detail::ComposerCreditsOrdered(artist: :artist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that the composer `artist`'s page credits, in the order it lists them.
coven::read!(
    ComposerCreditPickedTracks(artist: String, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::composer_detail::ComposerCreditsOrdered(artist: :artist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

#[cfg(test)]
#[path = "composer_detail_tests.rs"]
mod tests;
