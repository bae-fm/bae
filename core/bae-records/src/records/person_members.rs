//! A band's members (§2.3): rows between two artists, each with what the
//! member plays in the band and the catalog that named it. A catalog states
//! them (MusicBrainz' member-of-band relationships with their instruments,
//! else Discogs' members and groups), and a person's fill stores what one
//! catalog says about one artist, finding each artist it names by its catalog
//! id as a credit's artist is found. An artist a membership names is kept while
//! the membership is, however few credits it has.

use super::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_sources::CatalogMembership;
use bae_store::WriteStatements as _;
use std::collections::BTreeMap;

/// The other artist of a membership a catalog names, as a credit carrying the
/// catalog's id for it, what the member plays there and the catalog.
#[derive(Debug, Clone)]
pub(super) struct MembershipCredit {
    credit: DbPerson,
    instruments: Vec<String>,
    catalog: LookupCatalog,
}

impl MembershipCredit {
    /// `membership` as a credit, which takes the id `id` and the time `now`
    /// when it makes a new artist.
    pub(super) fn of(membership: &CatalogMembership, id: String, now: time::UtcDateTime) -> Self {
        let records = bae_catalogs::person_fill::PersonRecords::of_membership(membership);
        Self {
            credit: DbPerson {
                id,
                name: membership.name.clone(),
                sort_name: None,
                discogs_artist_id: records.discogs,
                musicbrainz_artist_id: records.musicbrainz,
                created_at: now,
            },
            instruments: membership.instruments.clone(),
            catalog: membership.catalog,
        }
    }

    /// The credit the membership names its other artist by.
    pub(super) fn into_credit(self) -> DbPerson {
        self.credit
    }
}

// The members of the band `band`.
coven::read!(
    MemberIdsOfBand(band: String) { member_id: String },
    "SELECT membership.member_id FROM person_members AS membership WHERE membership.band_id = :band"
);

// The bands the artist `member` is a member of.
coven::read!(
    BandIdsOfMember(member: String) { band_id: String },
    "SELECT membership.band_id FROM person_members AS membership WHERE membership.member_id = :member"
);

coven::write!(
    DeleteMembersOfBand(band: &'p str),
    "DELETE FROM person_members WHERE band_id = :band"
);

coven::write!(
    DeleteBandsOfMember(member: &'p str),
    "DELETE FROM person_members WHERE member_id = :member"
);

coven::write!(
    InsertMembership(band: &'p str, member: &'p str, instruments: &'p str, catalog: &'p str),
    r#"
    INSERT INTO person_members (band_id, member_id, instruments, catalog)
    VALUES (:band, :member, :instruments, :catalog)
"#
);

// Each membership as the artists it is between show: the band and the member
// each as the artist it shows as (§2.3), with what the member plays and whether
// Discogs named it. A
// membership of an artist merged into another counts for the survivor, and
// one a merge makes of an artist with itself is none. Two memberships of one
// pair of survivors are two rows.
coven::fragment!(
    ShownMembership complete {
        shown_band: String,
        shown_member: String,
        shown_instruments: String,
        shown_from_discogs: bool
    },
    r#"
    SELECT band_shown.shown_person_id AS shown_band,
           member_shown.shown_person_id AS shown_member,
           membership.instruments AS shown_instruments,
           membership.catalog = 'discogs' AS shown_from_discogs
    FROM person_members AS membership
    JOIN person_shown_as AS band_shown ON band_shown.person_id = membership.band_id
    JOIN person_shown_as AS member_shown ON member_shown.person_id = membership.member_id
    WHERE band_shown.shown_person_id <> member_shown.shown_person_id
"#
);

// Each artist at the other end of the memberships of the artist `artist`
// shows as, one row for each, with the sort key of its name and what it plays
// in the band, a JSON array of both memberships' instruments when two merged
// artists hold one, and whether Discogs named any of them: with `as_band`, the
// members of the band, else the bands of the member. The two ways are two
// halves, so that each finds its memberships by an index of its own end.
coven::fragment!(
    PersonMembershipEntry complete(artist: String, as_band: bool) {
        entry_person: String,
        entry_sort_key: Vec<u8>,
        entry_instruments: String,
        entry_from_discogs: bool
    },
    r#"
    WITH shown_edge AS (
        SELECT edge.shown_member AS counterpart, edge.shown_instruments AS instruments,
               edge.shown_from_discogs AS from_discogs
        FROM @crate::records::person_members::ShownMembership AS edge
        WHERE :as_band
          AND edge.shown_band = (SELECT asked.shown_person_id
                                 FROM person_shown_as AS asked
                                 WHERE asked.person_id = :artist)
        UNION ALL
        SELECT edge.shown_band, edge.shown_instruments, edge.shown_from_discogs
        FROM @crate::records::person_members::ShownMembership AS edge
        WHERE NOT :as_band
          AND edge.shown_member = (SELECT asked.shown_person_id
                                   FROM person_shown_as AS asked
                                   WHERE asked.person_id = :artist)
    )
    SELECT named.id AS entry_person,
           bae_name_key(named.name, (SELECT sort.language FROM name_sort AS sort)) AS entry_sort_key,
           (SELECT json_group_array(listed.instrument)
            FROM (SELECT DISTINCT instrument.value AS instrument
                  FROM shown_edge AS same, json_each(same.instruments) AS instrument
                  WHERE same.counterpart = named.id
                  ORDER BY instrument.value) AS listed) AS entry_instruments,
           EXISTS (SELECT 1 FROM shown_edge AS named_by
                   WHERE named_by.counterpart = named.id AND named_by.from_discogs)
               AS entry_from_discogs
    FROM people AS named
    WHERE named.id IN (SELECT picked.counterpart FROM shown_edge AS picked)
"#
);

/// What a membership's instruments column holds: the instruments in the
/// order they are shown.
fn instruments_of(column: &str) -> Result<Vec<String>, DbError> {
    serde_json::from_str(column)
        .map_err(|error| DbError::unreadable("a membership's instruments", error))
}

impl PersonMembershipEntry {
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
pub(super) enum End {
    /// The artist is the band: the memberships are its members.
    Band,
    /// The artist is the member: the memberships are its bands.
    Member,
}

/// Store the memberships `others` name for the artist `artist`, at its end
/// `end`, in place of the ones it had there. Each other artist is the library
/// artist holding the catalog id it carries, else a new artist. A member that
/// no credit and no other membership names any more is deleted. Returns the
/// artists the write adds.
pub(super) fn store_memberships_on(
    sql: &WriteContext<'_>,
    artist: &str,
    end: End,
    others: &[MembershipCredit],
) -> Result<Vec<DbPerson>, IdentityWriteError> {
    let credits: Vec<DbPerson> = others.iter().map(|other| other.credit.clone()).collect();
    let resolved =
        PersonCredits { credits: &credits, picked: &[] }.resolve_on(sql, GonePicked::Refuse)?;
    resolved.write_on(sql)?;
    let mut stored: BTreeMap<String, (LookupCatalog, Vec<String>)> = BTreeMap::new();
    for (other, id) in others.iter().zip(&resolved.ids) {
        if id == artist {
            tracing::warn!(person_id = %artist, "catalog names an artist as its own member or band");
            continue;
        }
        let (_, held) = stored.entry(id.clone()).or_insert_with(|| (other.catalog, Vec::new()));
        held.extend(other.instruments.iter().cloned());
    }
    let before: Vec<String> = match end {
        End::Band => {
            bae_store::statement_rows(sql, &MemberIdsOfBandParams { band: artist.to_owned() })?
                .into_iter()
                .map(|row| row.member_id)
                .collect()
        }
        End::Member => {
            bae_store::statement_rows(sql, &BandIdsOfMemberParams { member: artist.to_owned() })?
                .into_iter()
                .map(|row| row.band_id)
                .collect()
        }
    };
    match end {
        End::Band => sql.run(&DeleteMembersOfBandParams { band: artist })?,
        End::Member => sql.run(&DeleteBandsOfMemberParams { member: artist })?,
    };
    for (other, (catalog, instruments)) in &stored {
        let instruments = serde_json::to_string(&stored_instruments(instruments))
            .expect("instruments serialize as JSON");
        let (band, member) = match end {
            End::Band => (artist, other.as_str()),
            End::Member => (other.as_str(), artist),
        };
        let catalog = catalog.catalog().as_str();
        sql.run(&InsertMembershipParams { band, member, instruments: &instruments, catalog })?;
    }
    for left in before.iter().filter(|id| !stored.contains_key(*id)) {
        super::emptied::delete_uncredited_person(sql, left)?;
    }
    Ok(resolved.inserts)
}

#[cfg(test)]
// The entries of the memberships of `artist`: with `as_band`, its members.
coven::read!(
    EntriesOf(artist: String, as_band: bool) { name: String },
    r#"
    SELECT entry.*, named.name
    FROM @crate::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    JOIN people AS named ON named.id = entry.entry_person
    ORDER BY entry.entry_sort_key, entry.entry_person
"#
);

// How many artists the library holds, which a test counts.
#[cfg(test)]
coven::read!(PeopleCount { people: i64 }, "SELECT COUNT(*) AS people FROM people AS person");

#[cfg(test)]
#[path = "person_members_tests.rs"]
mod tests;
