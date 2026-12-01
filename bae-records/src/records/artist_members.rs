//! A band's members (§2.3): rows between two artists, each with what the
//! member plays in the band. A catalog states them (MusicBrainz' member-of-band
//! relationships with their instruments, else Discogs' members and groups), and
//! a write stores what one catalog says about one artist, resolving each
//! artist it names as a credit is resolved. An artist a membership names is
//! kept while the membership is, however few credits it has.

use super::artist_edits::{artist_to_edit_on, ArtistEditError, ArtistEditRefusal};
use super::*;
use bae_store::WriteStatements as _;
use std::collections::BTreeMap;

/// One artist a catalog names as a member of a band, or as a band of a
/// member, and what the member plays there.
#[derive(Debug, Clone)]
pub struct CatalogMembership {
    /// The other artist, as a credit says it: the write finds the library
    /// artist it is, or adds it.
    pub artist: DbArtist,
    /// What the member plays in the band, in the catalog's words; none when
    /// the catalog names none.
    pub instruments: Vec<String>,
}

// The members of the band `band`.
coven::read!(
    writer MemberIdsOfBand(band: String) { member_id: String },
    "SELECT membership.member_id FROM artist_members AS membership WHERE membership.band_id = :band"
);

// The bands the artist `member` is a member of.
coven::read!(
    writer BandIdsOfMember(member: String) { band_id: String },
    "SELECT membership.band_id FROM artist_members AS membership WHERE membership.member_id = :member"
);

coven::write!(
    DeleteMembersOfBand(band: &'p str),
    "DELETE FROM artist_members WHERE band_id = :band"
);

coven::write!(
    DeleteBandsOfMember(member: &'p str),
    "DELETE FROM artist_members WHERE member_id = :member"
);

coven::write!(
    InsertMembership(band: &'p str, member: &'p str, instruments: &'p str),
    "INSERT INTO artist_members (band_id, member_id, instruments) VALUES (:band, :member, :instruments)"
);

// Each membership as the artists it is between show: the band and the member
// each as the artist it shows as (§2.3), with what the member plays. A
// membership of an artist merged into another counts for the survivor, and
// one a merge makes of an artist with itself is none. Two memberships of one
// pair of survivors are two rows.
coven::fragment!(
    ShownMembership { shown_band: String, shown_member: String, shown_instruments: String },
    r#"
    SELECT band_shown.shown_artist_id AS shown_band,
           member_shown.shown_artist_id AS shown_member,
           membership.instruments AS shown_instruments
    FROM artist_members AS membership
    JOIN artist_shown_as AS band_shown ON band_shown.artist_id = membership.band_id
    JOIN artist_shown_as AS member_shown ON member_shown.artist_id = membership.member_id
    WHERE band_shown.shown_artist_id <> member_shown.shown_artist_id
"#
);

// Each artist at the other end of the memberships of the artist `artist`
// shows as, one row for each, with the sort key of its name and what it plays
// in the band, a JSON array of both memberships' instruments when two merged
// artists hold one: with `as_band`, the members of the band, else the bands
// of the member.
coven::fragment!(
    ArtistMembershipEntry(artist: String, as_band: bool) {
        entry_artist: String,
        entry_sort_key: Vec<u8>,
        entry_instruments: String
    },
    r#"
    WITH shown_edge AS (
        SELECT CASE WHEN :as_band THEN edge.shown_member ELSE edge.shown_band END AS counterpart,
               edge.shown_instruments AS instruments
        FROM @crate::records::artist_members::ShownMembership AS edge
        WHERE CASE WHEN :as_band THEN edge.shown_band ELSE edge.shown_member END = (
                  SELECT asked.shown_artist_id
                  FROM artist_shown_as AS asked
                  WHERE asked.artist_id = :artist)
    )
    SELECT named.id AS entry_artist,
           bae_name_key(named.name, (SELECT sort.language FROM name_sort AS sort)) AS entry_sort_key,
           (SELECT json_group_array(listed.instrument)
            FROM (SELECT DISTINCT instrument.value AS instrument
                  FROM shown_edge AS same, json_each(same.instruments) AS instrument
                  WHERE same.counterpart = named.id
                  ORDER BY instrument.value) AS listed) AS entry_instruments
    FROM artists AS named
    WHERE named.id IN (SELECT picked.counterpart FROM shown_edge AS picked)
"#
);

/// What a membership's instruments column holds: the instruments in the
/// order they are shown.
fn instruments_of(column: &str) -> Result<Vec<String>, DbError> {
    serde_json::from_str(column)
        .map_err(|error| DbError::unreadable("a membership's instruments", error))
}

impl ArtistMembershipEntry {
    /// What the other artist plays in the band, in alphabetical order.
    pub fn into_instruments(self) -> Result<Vec<String>, DbError> {
        instruments_of(&self.entry_instruments)
    }
}

/// The instruments as a membership stores them: trimmed, none blank, each
/// once, in the order given.
fn stored_instruments(instruments: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for instrument in instruments {
        let instrument = instrument.trim();
        if !instrument.is_empty() && !kept.iter().any(|held| held == instrument) {
            kept.push(instrument.to_owned());
        }
    }
    kept
}

/// Which end of its memberships the artist a write stores them for is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// The artist is the band: the memberships are its members.
    Band,
    /// The artist is the member: the memberships are its bands.
    Member,
}

impl Records {
    /// Store the members `members` name for the band `band_id`, in place of
    /// the members it had. A member the library holds no artist for is added
    /// as an artist; a member that no credit and no other membership names
    /// any more is deleted. Refused when the library no longer holds the band
    /// as an artist of its own.
    pub async fn set_band_members(
        &self,
        band_id: &str,
        members: Vec<CatalogMembership>,
    ) -> Result<(), ArtistEditError> {
        self.set_memberships(band_id, End::Band, members).await
    }

    /// Store the bands `bands` name for the member `member_id`, in place of
    /// the bands it had, as [`Self::set_band_members`] does for members.
    pub async fn set_member_bands(
        &self,
        member_id: &str,
        bands: Vec<CatalogMembership>,
    ) -> Result<(), ArtistEditError> {
        self.set_memberships(member_id, End::Member, bands).await
    }

    async fn set_memberships(
        &self,
        artist_id: &str,
        end: End,
        others: Vec<CatalogMembership>,
    ) -> Result<(), ArtistEditError> {
        let artist = artist_id.to_owned();
        self.store
            .write(move |sql| {
                let artist = artist_to_edit_on(&sql, &artist)?.id;
                let credits: Vec<DbArtist> =
                    others.iter().map(|other| other.artist.clone()).collect();
                let resolved = ArtistCredits { credits: &credits, picked: &[] }
                    .resolve_on(&sql, GonePicked::Refuse)
                    .map_err(|error| {
                        error.map_refusal(|IdentityRefusal::ArtistGone(id)| {
                            ArtistEditRefusal::ArtistMissing(id)
                        })
                    })?;
                resolved.write_on(&sql)?;
                let mut stored: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for (other, id) in others.iter().zip(&resolved.ids) {
                    if *id == artist {
                        tracing::warn!(artist_id = %artist, "catalog names an artist as its own member or band");
                        continue;
                    }
                    let held = stored.entry(id.clone()).or_default();
                    held.extend(other.instruments.iter().cloned());
                }
                let before: Vec<String> = match end {
                    End::Band => bae_store::statement_rows(
                        &sql,
                        &MemberIdsOfBandParams { band: artist.clone() },
                    )?
                    .into_iter()
                    .map(|row| row.member_id)
                    .collect(),
                    End::Member => bae_store::statement_rows(
                        &sql,
                        &BandIdsOfMemberParams { member: artist.clone() },
                    )?
                    .into_iter()
                    .map(|row| row.band_id)
                    .collect(),
                };
                match end {
                    End::Band => sql.run(&DeleteMembersOfBandParams { band: &artist })?,
                    End::Member => sql.run(&DeleteBandsOfMemberParams { member: &artist })?,
                };
                for (other, instruments) in &stored {
                    let instruments = serde_json::to_string(&stored_instruments(instruments))
                        .expect("instruments serialize as JSON");
                    let (band, member) = match end {
                        End::Band => (artist.as_str(), other.as_str()),
                        End::Member => (other.as_str(), artist.as_str()),
                    };
                    sql.run(&InsertMembershipParams { band, member, instruments: &instruments })?;
                }
                for left in before.iter().filter(|id| !stored.contains_key(*id)) {
                    super::emptied::delete_uncredited_artist(&sql, left)?;
                }
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
// The entries of the memberships of `artist`: with `as_band`, its members.
coven::read!(
    writer EntriesOf(artist: String, as_band: bool) { name: String },
    r#"
    SELECT entry.*, named.name
    FROM @crate::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    JOIN artists AS named ON named.id = entry.entry_artist
    ORDER BY entry.entry_sort_key, entry.entry_artist
"#
);

#[cfg(test)]
#[path = "artist_members_tests.rs"]
mod tests;
