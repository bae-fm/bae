//! The albums the library lacks whose pages someone opened (§2.3, "A lacked album's page"):
//! what bae keeps of the release it read each one from.

use super::lacked_downloads::LackedFailure;
use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::credits::ArtistCredit;
use bae_catalogs::records::ReleaseRecord;
use bae_catalogs::source_release::{stated_credits, SourceRelease, SourceWorkEvent};
use bae_store::WriteStatements as _;
use bae_types::credit_role::CreditedAs;
use std::collections::HashSet;

coven::read!(
    LackedAlbumKept(item_key: &'p str) { kept: bool },
    "SELECT EXISTS (SELECT 1 FROM lacked_albums WHERE item_key = :item_key) AS kept"
);

coven::write!(
    InsertLackedAlbum(
        item_key: &'p str,
        title: &'p str,
        year: Option<i32>,
        discogs_page: Option<String>,
    ),
    r#"
    INSERT INTO lacked_albums (item_key, title, year, discogs_page)
    VALUES (:item_key, :title, :year, :discogs_page)
"#
);

coven::write!(
    InsertLackedAlbumRecord(
        item_key: &'p str,
        catalog: &'p str,
        key: &'p str,
        album_key: Option<&'p str>,
        kind: &'p str,
    ),
    r#"
    INSERT INTO lacked_album_records (item_key, catalog, key, album_key, kind)
    VALUES (:item_key, :catalog, :key, :album_key, :kind)
"#
);

coven::write!(
    InsertLackedAlbumTrack(
        item_key: &'p str,
        track: i64,
        medium: i64,
        position: Option<&'p str>,
        title: &'p str,
        duration_ms: Option<i64>,
    ),
    r#"
    INSERT INTO lacked_album_tracks (item_key, track, medium, position, title, duration_ms)
    VALUES (:item_key, :track, :medium, :position, :title, :duration_ms)
"#
);

coven::write!(
    InsertLackedAlbumCredit(
        item_key: &'p str,
        ordinal: i64,
        track: Option<i64>,
        person_id: &'p str,
        name: Option<&'p str>,
        join_phrase: Option<&'p str>,
        role: Option<&'p str>,
        role_words: Option<&'p str>,
        qualifiers: Option<&'p str>,
    ),
    r#"
    INSERT INTO lacked_album_credits (
        item_key, ordinal, track, person_id, name, join_phrase, role, role_words, qualifiers
    ) VALUES (
        :item_key, :ordinal, :track, :person_id, :name, :join_phrase, :role, :role_words,
        :qualifiers
    )
"#
);

coven::write!(
    InsertLackedAlbumWork(
        item_key: &'p str,
        track: i64,
        position: i64,
        work_key: &'p str,
        title: &'p str,
    ),
    r#"
    INSERT INTO lacked_album_works (item_key, track, position, work_key, title)
    VALUES (:item_key, :track, :position, :work_key, :title)
"#
);

coven::write!(
    InsertLackedAlbumWorkPerson(
        item_key: &'p str,
        work_key: &'p str,
        position: i64,
        person_id: &'p str,
    ),
    r#"
    INSERT INTO lacked_album_work_people (item_key, work_key, position, person_id)
    VALUES (:item_key, :work_key, :position, :person_id)
"#
);

coven::write!(
    ClearLackedAlbumFailure(item_key: &'p str),
    "DELETE FROM lacked_album_failures WHERE item_key = :item_key"
);

coven::write!(
    FailLackedAlbum(item_key: &'p str, failure: &'p str, catalog: &'p str),
    r#"
    INSERT INTO lacked_album_failures (item_key, failure, catalog)
    VALUES (:item_key, :failure, :catalog)
    ON CONFLICT (item_key) DO UPDATE SET failure = excluded.failure, catalog = excluded.catalog
"#
);

/// One credit to write, before its artist is resolved.
struct Credit<'r> {
    track: Option<i64>,
    artist: &'r ArtistCredit,
    join: Option<&'r str>,
    role: Option<&'r CreditedAs>,
}

/// One writer of a work to write.
struct Writer<'r> {
    work_key: &'r str,
    position: i64,
    artist: &'r ArtistCredit,
}

impl Records {
    /// Whether bae keeps the page of the lacked album `item_key`.
    pub async fn lacked_album_kept(&self, item_key: &str) -> Result<bool, DbError> {
        let item_key = item_key.to_string();
        self.store.read(move |sql| kept_on(&sql, &item_key)).await
    }

    /// Forget that the last read of the lacked album `item_key`'s release failed.
    pub(super) async fn clear_lacked_album_failure(&self, item_key: &str) -> Result<(), DbError> {
        let item_key = item_key.to_string();
        self.store
            .call_sql(move |sql| {
                sql.run(&ClearLackedAlbumFailureParams { item_key: &item_key })?;
                Ok(())
            })
            .await
    }

    /// Say that the last read of the lacked album `item_key`'s release failed, why, and on
    /// which catalog.
    pub(super) async fn fail_lacked_album(
        &self,
        item_key: &str,
        failure: LackedFailure,
        catalog: Catalog,
    ) -> Result<(), DbError> {
        let item_key = item_key.to_string();
        self.store
            .call_sql(move |sql| {
                sql.run(&FailLackedAlbumParams {
                    item_key: &item_key,
                    failure: failure.column(),
                    catalog: catalog.as_str(),
                })?;
                Ok(())
            })
            .await
    }

    /// Keep what the page of the lacked album `item_key` shows of `release`, the release bae
    /// read it from, with the people it credits as artists of the library. A page kept
    /// already stays as it is.
    pub async fn save_lacked_album(
        &self,
        item_key: &str,
        release: SourceRelease,
    ) -> Result<(), IdentityWriteError> {
        let item_key = item_key.to_string();
        let now = self.store.now_utc();
        let ids = self.ids.clone();
        self.store
            .write(move |sql| {
                if kept_on(&sql, &item_key)? {
                    return Ok(());
                }
                write_lacked_album(&sql, &item_key, &release, &*ids, now)
            })
            .await
    }
}

fn kept_on<Q: bae_store::ReadStatements>(sql: &Q, item_key: &str) -> Result<bool, DbError> {
    let read = bae_store::statement_optional(sql, &LackedAlbumKeptParams { item_key })?;
    Ok(read.is_some_and(|row| row.kept))
}

fn write_lacked_album(
    sql: &WriteContext<'_>,
    item_key: &str,
    release: &SourceRelease,
    ids: &dyn coven::IdSource,
    now: time::UtcDateTime,
) -> Result<(), IdentityWriteError> {
    let album = &release.metadata.album;
    sql.run(&InsertLackedAlbumParams {
        item_key,
        title: &album.title,
        year: album.first_year.or(album.year),
        discogs_page: release.discogs_page.as_ref().map(ToString::to_string),
    })?;
    write_records(sql, item_key, &release.records())?;

    let mut credits: Vec<Credit<'_>> = album
        .artists
        .iter()
        .map(|credit| Credit {
            track: None,
            artist: &credit.credit,
            join: credit.join.as_deref(),
            role: None,
        })
        .collect();
    credits.extend(release.release_roles.iter().map(|role| Credit {
        track: None,
        artist: &role.artist,
        join: None,
        role: Some(&role.role),
    }));

    let tracks: Vec<_> = release
        .mediums
        .iter()
        .zip(0i64..)
        .flat_map(|(medium, number)| medium.tracks().into_iter().map(move |track| (number, track)))
        .collect();
    let lines: Vec<_> = tracks.iter().map(|(_, track)| stated_credits(&track.credits)).collect();
    let mut writers = Vec::new();
    let mut written_works = HashSet::new();
    for (((medium, track), line), number) in tracks.iter().zip(&lines).zip(0i64..) {
        sql.run(&InsertLackedAlbumTrackParams {
            item_key,
            track: number,
            medium: *medium,
            position: track.position.as_deref(),
            title: track.title.as_deref().ok_or_else(|| {
                DbError::unreadable(
                    "a lacked album's track",
                    format!("track {number} has no title"),
                )
            })?,
            duration_ms: track.duration_ms.and_then(|length| i64::try_from(length).ok()),
        })?;
        credits.extend(line.iter().map(|credit| Credit {
            track: Some(number),
            artist: &credit.credit,
            join: credit.join.as_deref(),
            role: None,
        }));
        credits.extend(track.roles.iter().map(|role| Credit {
            track: Some(number),
            artist: &role.artist,
            join: None,
            role: Some(&role.role),
        }));
        for (performed, position) in track.works.iter().zip(0i64..) {
            let work = &performed.work;
            sql.run(&InsertLackedAlbumWorkParams {
                item_key,
                track: number,
                position,
                work_key: &work.musicbrainz_work_id,
                title: &work.title,
            })?;
            if written_works.insert(work.musicbrainz_work_id.as_str()) {
                let artists = work.events.iter().filter_map(|event| match event {
                    SourceWorkEvent::Credit { artist, .. } => Some(artist),
                    SourceWorkEvent::Part { .. } => None,
                });
                writers.extend(artists.zip(0i64..).map(|(artist, position)| Writer {
                    work_key: &work.musicbrainz_work_id,
                    position,
                    artist,
                }));
            }
        }
    }

    // Each mention is resolved in one go, so that two mentions of one artist name one.
    let people: Vec<DbPerson> = credits
        .iter()
        .map(|credit| credit.artist)
        .chain(writers.iter().map(|writer| writer.artist))
        .map(|artist| DbPerson::of_credit(artist, ids, now))
        .collect();
    let resolved =
        PersonCredits { credits: &people, picked: &[] }.resolve_on(sql, GonePicked::Refuse)?;
    resolved.write_on(sql)?;
    let (credited, wrote) = resolved.ids.split_at(credits.len());

    for ((credit, person_id), ordinal) in credits.iter().zip(credited).zip(0i64..) {
        let columns = credit.role.map(CreditedAs::columns);
        sql.run(&InsertLackedAlbumCreditParams {
            item_key,
            ordinal,
            track: credit.track,
            person_id,
            name: credit.artist.credited_as.as_deref(),
            join_phrase: credit.join,
            role: columns.as_ref().map(|columns| columns.role),
            role_words: columns.as_ref().and_then(|columns| columns.role_words.as_deref()),
            qualifiers: columns.as_ref().map(|columns| columns.qualifiers.as_str()),
        })?;
    }
    for (writer, person_id) in writers.iter().zip(wrote) {
        sql.run(&InsertLackedAlbumWorkPersonParams {
            item_key,
            work_key: writer.work_key,
            position: writer.position,
            person_id,
        })?;
    }
    Ok(())
}

fn write_records(
    sql: &WriteContext<'_>,
    item_key: &str,
    records: &[ReleaseRecord],
) -> Result<(), DbError> {
    for record in records {
        let (described, album, kind) = match record {
            ReleaseRecord::Pressing { release, album } => (release, album.as_ref(), "pressing"),
            ReleaseRecord::Album { album } => (album, None, "album"),
        };
        sql.run(&InsertLackedAlbumRecordParams {
            item_key,
            catalog: described.catalog().as_str(),
            key: described.key(),
            album_key: album.map(|album| album.key()),
            kind,
        })?;
    }
    Ok(())
}

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// One read of the lacked album `item_key` that fails, and the next try, which forgets
    /// that it did.
    pub async fn fail_and_retry_lacked_album_for_test(
        &self,
        item_key: &str,
    ) -> Result<(), DbError> {
        self.fail_lacked_album(item_key, LackedFailure::MayPass, Catalog::MusicBrainz).await?;
        self.clear_lacked_album_failure(item_key).await
    }
}

#[cfg(test)]
coven::read!(
    LackedRows { tracks: i64, credits: i64, works: i64, writers: i64, people: i64 },
    r#"
    SELECT (SELECT COUNT(*) FROM lacked_album_tracks) AS tracks,
           (SELECT COUNT(*) FROM lacked_album_credits) AS credits,
           (SELECT COUNT(*) FROM lacked_album_works) AS works,
           (SELECT COUNT(*) FROM lacked_album_work_people) AS writers,
           (SELECT COUNT(*) FROM people) AS people
"#
);

#[cfg(test)]
coven::read!(LackedAlbumsKept { kept: i64 }, "SELECT COUNT(*) AS kept FROM lacked_albums");

#[cfg(test)]
coven::read!(
    LackedAlbumFailures { item_key: String, failure: String },
    "SELECT item_key, failure FROM lacked_album_failures"
);

#[cfg(test)]
impl Records {
    /// Return once the library keeps a lacked album's page.
    pub(super) async fn a_lacked_album_kept_for_test(&self) {
        let kept = self
            .store
            .subscribe(LackedAlbumsKeptParams {})
            .process(|rows| Ok(rows.into_iter().map(|row| row.kept).sum::<i64>()));
        let mut kept = self.store.results(kept);
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            while kept.next().await.expect("the pages are followed").expect("they read") == 0 {}
        })
        .await
        .expect("a lacked album's page is kept");
    }

    /// Why the reads of the lacked albums whose last one failed did.
    pub(super) async fn lacked_album_failures_for_test(&self) -> Vec<(String, String)> {
        let failures = self.store.read_rows(LackedAlbumFailuresParams {}).await.unwrap();
        failures.into_iter().map(|row| (row.item_key, row.failure)).collect()
    }
}

#[cfg(test)]
#[path = "lacked_albums_tests.rs"]
pub(super) mod tests;
