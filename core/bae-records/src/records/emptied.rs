//! Deleting what a write empties: an album whose last release leaves, a work
//! nothing performs, and an artist nothing credits. A write that can empty
//! them reads their ids before it removes or rewrites the rows that
//! reference them ([`Emptiable::of_releases`]), and after its last change
//! deletes those that nothing references now ([`Emptiable::remove_emptied`]).
//! Only what the write could have emptied is looked at, and the check waits
//! for the end of the write because a save replaces lists, taking a credit
//! out and writing it again.

use super::*;
use bae_store::WriteStatements as _;

/// The ids of the albums, works and artists a write may leave empty.
pub(super) struct Emptiable {
    albums: Vec<String>,
    works: Vec<String>,
    artists: Vec<String>,
}

// The works whose tracks the releases the JSON array `releases` names
// perform, and the works those are parts of, however far up. sqlive reads
// the recursive CTE's tables whole.
coven::fragment!(
    PerformedWorks(releases: String) { id: String },
    r#"
    WITH RECURSIVE performed(id) AS (
        SELECT tw.work_id FROM track_works AS tw JOIN tracks AS t ON t.id = tw.track_id
        WHERE t.release_id IN (SELECT j.value FROM json_each(:releases) AS j)
        UNION
        SELECT p.parent_work_id FROM work_parts AS p JOIN performed ON p.child_work_id = performed.id)
    SELECT performed.id FROM performed
"#
);

// The works the releases the JSON array `releases` names perform
// ([`PerformedWorks`]).
coven::read!(
    PerformedWorksOfReleases(releases: String),
    r#"
    SELECT work.id
    FROM @crate::records::emptied::PerformedWorks(releases: :releases) AS work
"#
);

// The albums of the releases the JSON array `releases` names, each once.
coven::read!(
    AlbumsOfReleases(releases: String),
    r#"
    SELECT DISTINCT release.album_id
    FROM releases AS release
    WHERE release.id IN (SELECT asked.value FROM json_each(:releases) AS asked)
"#
);

// Every artist that the releases the JSON array `releases` names credit,
// through their album, tracks and roles, and that the works they perform
// credit ([`PerformedWorks`]).
coven::fragment!(
    CreditedByReleases(releases: String) { person_id: String },
    r#"
    SELECT album_credit.person_id
    FROM json_each(:releases) AS asked
    CROSS JOIN releases AS release ON release.id = asked.value
    CROSS JOIN album_people AS album_credit ON album_credit.album_id = release.album_id
    UNION
    SELECT track_credit.person_id
    FROM json_each(:releases) AS asked
    CROSS JOIN tracks AS track ON track.release_id = asked.value
    CROSS JOIN track_people AS track_credit ON track_credit.track_id = track.id
    UNION
    SELECT track_role.person_id
    FROM json_each(:releases) AS asked
    CROSS JOIN tracks AS track ON track.release_id = asked.value
    CROSS JOIN track_person_roles AS track_role ON track_role.track_id = track.id
    UNION
    SELECT release_role.person_id
    FROM release_person_roles AS release_role
    WHERE release_role.release_id IN (SELECT asked.value FROM json_each(:releases) AS asked)
    UNION
    SELECT work_credit.person_id
    FROM work_people AS work_credit
    WHERE work_credit.work_id IN (
        SELECT work.id FROM @crate::records::emptied::PerformedWorks(releases: :releases) AS work)
"#
);

// The artists the releases the JSON array `releases` names credit
// ([`CreditedByReleases`]).
coven::read!(
    PeopleCreditedByReleases(releases: String),
    r#"
    SELECT credited.*
    FROM @crate::records::emptied::CreditedByReleases(releases: :releases) AS credited
"#
);

// The artists the album `album`'s credits name.
#[cfg(desktop)]
coven::read!(
    PeopleOfAlbum(album: String),
    r#"
    SELECT credit.person_id
    FROM album_people AS credit
    WHERE credit.album_id = :album
"#
);

coven::write!(
    DeleteEmptiedAlbum(album: &'p str),
    r#"
    DELETE FROM albums WHERE id = :album
    AND NOT EXISTS (SELECT 1 FROM releases WHERE album_id = :album)
"#
);

coven::write!(
    DeleteUnperformedWork(work: &'p str),
    r#"
    DELETE FROM works WHERE id = :work AND NOT EXISTS (
        WITH RECURSIVE parts(id) AS (
            SELECT :work
            UNION
            SELECT p.child_work_id FROM work_parts p JOIN parts ON p.parent_work_id = parts.id)
        SELECT 1 FROM track_works tw WHERE tw.work_id IN (SELECT id FROM parts))
"#
);

// An artist a merge names stays: its credits resolve through the merge.
coven::write!(
    DeleteUncreditedPerson(artist: &'p str),
    r#"
    DELETE FROM people WHERE id = :artist
    AND NOT EXISTS (SELECT 1 FROM album_people WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM track_people WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM work_people WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM release_person_roles WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM track_person_roles WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM lacked_album_credits WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM lacked_album_work_people WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM lacked_work_people WHERE person_id = :artist)
    AND NOT EXISTS (SELECT 1 FROM person_members WHERE band_id = :artist OR member_id = :artist)
    AND NOT EXISTS (
        SELECT 1 FROM person_merges WHERE id = :artist OR into_person_id = :artist)
"#
);

/// Delete the artist `artist` when nothing credits it and no merge or
/// membership names it.
pub(super) fn delete_uncredited_person(
    conn: &WriteContext<'_>,
    artist: &str,
) -> Result<(), DbError> {
    conn.run(&DeleteUncreditedPersonParams { artist })?;
    Ok(())
}

impl Emptiable {
    /// What removing or rewriting the rows of `release_ids` may empty: their
    /// albums, the works their tracks perform (and the works those are parts
    /// of), and every artist their album, tracks, roles and works credit.
    pub(super) fn of_releases<Q: bae_store::ReadStatements>(
        conn: &Q,
        release_ids: &[&str],
    ) -> Result<Self, DbError> {
        let releases = serde_json::to_string(release_ids).expect("ids serialize as JSON");
        let albums = bae_store::statement_rows(
            conn,
            &AlbumsOfReleasesParams { releases: releases.clone() },
        )?
        .into_iter()
        .map(|row| row.album_id)
        .collect();
        let works = bae_store::statement_rows(
            conn,
            &PerformedWorksOfReleasesParams { releases: releases.clone() },
        )?
        .into_iter()
        .map(|row| row.id)
        .collect();
        let artists =
            bae_store::statement_rows(conn, &PeopleCreditedByReleasesParams { releases })?
                .into_iter()
                .map(|row| row.credited.person_id)
                .collect();
        Ok(Self { albums, works, artists })
    }

    /// Also what rewriting the credits of `album_id` may empty, an album the
    /// write lands a release in or edits beside the releases it removes.
    /// Only a release edit's save does, and that is desktop's.
    #[cfg(desktop)]
    pub(super) fn including_album<Q: bae_store::ReadStatements>(
        mut self,
        conn: &Q,
        album_id: &str,
    ) -> Result<Self, DbError> {
        let statement = PeopleOfAlbumParams { album: album_id.to_owned() };
        self.artists.extend(
            bae_store::statement_rows(conn, &statement)?.into_iter().map(|row| row.person_id),
        );
        Ok(self)
    }

    /// Delete the albums that hold no release, the works nothing performs
    /// and the artists nothing credits, among those read. An album goes with
    /// its credits and ratings, a work with its credits and parts, an artist
    /// with its other names and picture. True when it deleted an album.
    pub(super) fn remove_emptied(&self, conn: &WriteContext<'_>) -> Result<bool, DbError> {
        let mut albums_deleted = 0;
        for album in &self.albums {
            albums_deleted += conn.run(&DeleteEmptiedAlbumParams { album })?;
        }
        for work in &self.works {
            conn.run(&DeleteUnperformedWorkParams { work })?;
        }
        for artist in &self.artists {
            delete_uncredited_person(conn, artist)?;
        }
        Ok(albums_deleted > 0)
    }
}

// Whether the library holds the work `:id`.
#[cfg(test)]
coven::read!(
    WorkIdHeld(id: String) { held: bool },
    "SELECT EXISTS (SELECT 1 FROM works AS work WHERE work.id = :id) AS held"
);

// Whether the library holds the artist `:id`.
#[cfg(test)]
coven::read!(
    PersonIdHeld(id: String) { held: bool },
    "SELECT EXISTS (SELECT 1 FROM people AS artist WHERE artist.id = :id) AS held"
);

#[cfg(test)]
#[path = "emptied_tests.rs"]
mod tests;
