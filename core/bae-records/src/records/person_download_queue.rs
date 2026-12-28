//! The queue of the people whose data this device is still to download
//! (§2.3, "A person's data"), and the write that stores a download.
//!
//! A write that credits a person who links a catalog record, or gives a
//! person a record, queues them in its own transaction, so the library says
//! that their data is to come from the moment it holds them. The download
//! that stores everything the person's sources give takes them off the queue
//! and marks them downloaded; one that a source kept something back from
//! moves them to the queue's end.

use super::image_writes::{keep_person_picture_row, keeps_person_picture};
use super::person_fill::PersonFillWrite;
use super::person_resolution::ResolvedPeople;
use super::*;
use bae_catalogs::person_fill::{FetchedPerson, PersonRecords};
use bae_store::WriteStatements as _;
use bae_util::timestamp::StoredTimestamp as _;

// A record given to a person leaves sources still to ask about them.
coven::write!(
    ForgetDownloadedPeople(people: &'p str),
    r#"
    DELETE FROM person_data_downloaded
    WHERE id IN (SELECT given.value FROM json_each(:people) AS given)
"#
);

// Queue each artist the JSON array `credited` names, as it shows, who links a
// record and whose data bae has not downloaded. One queued already keeps its
// place.
coven::write!(
    QueuePeople(credited: &'p str, queued_at: &'p str),
    r#"
    INSERT INTO person_download_queue (id, queued_at)
    SELECT person.id, :queued_at
    FROM json_each(:credited) AS credited
    CROSS JOIN person_shown_as AS shown ON shown.person_id = credited.value
    CROSS JOIN people AS person ON person.id = shown.shown_person_id
    WHERE (person.musicbrainz_artist_id IS NOT NULL OR person.discogs_artist_id IS NOT NULL)
      AND NOT EXISTS (
        SELECT 1 FROM person_data_downloaded AS done WHERE done.id = person.id)
    ON CONFLICT (id) DO NOTHING
"#
);

// A merge moves a queued artist to the artist it shows as, so the writes of a
// queued artist name the rows of every artist that shows as it.
coven::write!(
    MoveToQueueEnd(person_id: &'p str, queued_at: &'p str),
    r#"
    UPDATE person_download_queue SET queued_at = :queued_at
    WHERE id IN (
        SELECT shown.person_id FROM person_shown_as AS shown
        WHERE shown.shown_person_id = :person_id)
"#
);

coven::write!(
    TakeOffQueue(person_id: &'p str),
    r#"
    DELETE FROM person_download_queue
    WHERE id IN (
        SELECT shown.person_id FROM person_shown_as AS shown
        WHERE shown.shown_person_id = :person_id)
"#
);

coven::write!(
    MarkDownloaded(person_id: &'p str),
    r#"
    INSERT INTO person_data_downloaded (id) VALUES (:person_id)
    ON CONFLICT (id) DO NOTHING
"#
);

// The queued artist `queued` as it shows, with the records it links.
coven::read!(
    QueuedPersonNow(queued: String) {
        person_id: String,
        musicbrainz: Option<String>,
        discogs: Option<String>,
    },
    r#"
    SELECT person.id AS person_id, person.musicbrainz_artist_id AS musicbrainz,
           person.discogs_artist_id AS discogs
    FROM person_shown_as AS shown
    JOIN people AS person ON person.id = shown.shown_person_id
    WHERE shown.person_id = :queued
"#
);

// The first queued artist that the JSON array `waiting` doesn't name, by the
// queue's order. CROSS JOIN keeps the queue the outer loop, so the read walks
// the queue's index and stops at that artist.
coven::read!(
    NextInLine(waiting: String) {
        queued_id: String,
        person_id: String,
        musicbrainz: Option<String>,
        discogs: Option<String>,
        keeps_picture: bool,
    },
    r#"
    SELECT queued.id AS queued_id, person.id AS person_id,
           person.musicbrainz_artist_id AS musicbrainz,
           person.discogs_artist_id AS discogs,
           EXISTS (SELECT 1 FROM person_images AS image
                   WHERE image.person_id = person.id) AS keeps_picture
    FROM person_download_queue AS queued
    CROSS JOIN person_shown_as AS shown ON shown.person_id = queued.id
    CROSS JOIN people AS person ON person.id = shown.shown_person_id
    WHERE queued.id NOT IN (SELECT held.value FROM json_each(:waiting) AS held)
    ORDER BY queued.queued_at, queued.id
    LIMIT 1
"#
);

// The newest entry of the queue among the artists the JSON array `waiting`
// doesn't name. A queued artist takes a rowid past every other, so this
// answers again as one is queued.
coven::read!(
    NewestQueued(waiting: String) { queued_id: String, queued_order: i64 },
    r#"
    SELECT queued.id AS queued_id, queued.rowid AS queued_order
    FROM person_download_queue AS queued
    WHERE queued.id NOT IN (SELECT held.value FROM json_each(:waiting) AS held)
    ORDER BY queued.rowid DESC
    LIMIT 1
"#
);

// [`NextInLine`] among the artists the releases of the JSON array `releases`
// credit.
coven::read!(
    NextOnReleases(releases: String, waiting: String) {
        queued_id: String,
        person_id: String,
        musicbrainz: Option<String>,
        discogs: Option<String>,
        keeps_picture: bool,
    },
    r#"
    SELECT queued.id AS queued_id, person.id AS person_id,
           person.musicbrainz_artist_id AS musicbrainz,
           person.discogs_artist_id AS discogs,
           EXISTS (SELECT 1 FROM person_images AS image
                   WHERE image.person_id = person.id) AS keeps_picture
    FROM @crate::records::emptied::CreditedByReleases(releases: :releases) AS credited
    CROSS JOIN person_shown_as AS shown ON shown.person_id = credited.person_id
    CROSS JOIN person_shown_as AS same ON same.shown_person_id = shown.shown_person_id
    CROSS JOIN person_download_queue AS queued ON queued.id = same.person_id
    CROSS JOIN people AS person ON person.id = shown.shown_person_id
    WHERE queued.id NOT IN (SELECT held.value FROM json_each(:waiting) AS held)
    ORDER BY queued.queued_at, queued.id
    LIMIT 1
"#
);

/// A person this device is to download the data of, as the queue holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct QueuedDownload {
    /// The id the queue holds them by, which a later merge can have merged
    /// into another.
    pub(super) queued_id: String,
    /// The artist they show as, whom the download fills.
    pub(super) person_id: String,
    /// The records the sources are asked about.
    pub(super) records: PersonRecords,
    /// Whether to fetch a picture: they keep none.
    pub(super) picture: bool,
}

impl QueuedDownload {
    fn of(
        queued_id: String,
        person_id: String,
        musicbrainz: Option<String>,
        discogs: Option<String>,
        keeps_picture: bool,
    ) -> Self {
        Self {
            queued_id,
            person_id,
            records: PersonRecords { musicbrainz, discogs },
            picture: !keeps_picture,
        }
    }
}

/// The artists `ids` as a statement's JSON array.
fn id_array<S: serde::Serialize>(ids: &[S]) -> String {
    serde_json::to_string(ids).expect("ids serialize as JSON")
}

/// Queue the artists `credited` whose data is to download, `given` being the
/// ones among them that the write gives a record, at `now`.
pub(super) fn queue_people_on(
    conn: &WriteContext<'_>,
    credited: &[&str],
    given: &[&str],
    now: time::UtcDateTime,
) -> Result<(), DbError> {
    conn.run(&ForgetDownloadedPeopleParams { people: &id_array(given) })?;
    conn.run(&QueuePeopleParams { credited: &id_array(credited), queued_at: &now.to_rfc3339() })?;
    Ok(())
}

impl ResolvedPeople {
    /// Queue the artists the write credits whose data is to download, after
    /// [`Self::write_on`] and in the same write.
    pub fn queue_downloads_on(
        &self,
        conn: &WriteContext<'_>,
        now: time::UtcDateTime,
    ) -> Result<(), DbError> {
        let credited: Vec<&str> = self.ids.iter().map(String::as_str).collect();
        let given: Vec<&str> = self.given_records().map(|person| person.id.as_str()).collect();
        queue_people_on(conn, &credited, &given, now)
    }
}

impl Records {
    /// The person to download next, none of them among `waiting`: one the
    /// releases `open` credit where there is one, with true, else the first
    /// of the queue.
    pub(super) async fn next_download(
        &self,
        open: &[String],
        waiting: &[String],
    ) -> Result<Option<(QueuedDownload, bool)>, DbError> {
        let releases = (!open.is_empty()).then(|| id_array(open));
        let waiting = id_array(waiting);
        self.store
            .read_coven(move |sql| {
                if let Some(releases) = releases {
                    let statement = NextOnReleasesParams { releases, waiting: waiting.clone() };
                    if let Some(row) = bae_store::statement_optional(&sql, &statement)? {
                        let download = QueuedDownload::of(
                            row.queued_id,
                            row.person_id,
                            row.musicbrainz,
                            row.discogs,
                            row.keeps_picture,
                        );
                        return Ok(Some((download, true)));
                    }
                }
                let statement = NextInLineParams { waiting };
                Ok(bae_store::statement_optional(&sql, &statement)?.map(|row| {
                    let download = QueuedDownload::of(
                        row.queued_id,
                        row.person_id,
                        row.musicbrainz,
                        row.discogs,
                        row.keeps_picture,
                    );
                    (download, false)
                }))
            })
            .await
    }

    /// Follow the newest entry of the queue outside the people of the
    /// request, by its id and its order: it answers again as one is queued.
    pub(super) fn follow_download_queue(
        &self,
    ) -> coven::ReconfigurableLiveQuery<Vec<String>, Option<(String, i64)>, DbError> {
        self.store
            .subscribe_reconfigurable(Vec::new(), |waiting: &Vec<String>| {
                Ok::<_, DbError>(NewestQueuedParams { waiting: id_array(waiting) })
            })
            .process(|_, rows| {
                Ok(rows.into_iter().next().map(|row| (row.queued_id, row.queued_order)))
            })
    }

    /// Store what was fetched for `download`, in one write, on the artist the
    /// queued person shows as: what MusicBrainz says of them where they keep
    /// nothing said, each language's bio and links where they keep none,
    /// their other names, their members and bands, and the picture while they
    /// keep none. A person whose sources gave everything, and who links the
    /// records that were asked, leaves the queue downloaded; any other moves
    /// to the queue's end. A person the library no longer holds stores
    /// nothing.
    pub(super) async fn store_download(
        &self,
        download: &QueuedDownload,
        fetched: FetchedPerson,
    ) -> Result<(), IdentityWriteError> {
        let now = self.store.now_utc();
        let fill = PersonFillWrite::new(fetched.fill, &*self.ids, now);
        let picture = fetched
            .picture
            .map(|picture| (self.ids.new_id().to_string(), picture.source_url, picture.jpeg));
        let unanswered = fetched.unanswered;
        let asked = download.records.clone();
        let queued = download.queued_id.clone();
        self.store
            .write_staged(
                move |batch| {
                    Ok(picture.map(|(id, source_url, jpeg)| {
                        let file = batch.put_file(
                            crate::synced::PERSON_IMAGES_NAMESPACE,
                            jpeg,
                            coven::Place::Cloud,
                        );
                        (id, source_url, file)
                    }))
                },
                move |sql, picture| {
                    let statement = QueuedPersonNowParams { queued };
                    let Some(person) = bae_store::statement_optional(&sql, &statement)? else {
                        return Ok(());
                    };
                    let person_id = person.person_id;
                    fill.write_on(&sql, &person_id)?;
                    if let Some((id, source_url, file)) = &picture {
                        if !keeps_person_picture(&sql, &person_id)? {
                            let image = DbPersonImage::copied_from(&person_id, source_url);
                            keep_person_picture_row(&sql, id, &image, file)?;
                        }
                    }
                    let records =
                        PersonRecords { musicbrainz: person.musicbrainz, discogs: person.discogs };
                    if !unanswered && records == asked {
                        sql.run(&MarkDownloadedParams { person_id: &person_id })?;
                        sql.run(&TakeOffQueueParams { person_id: &person_id })?;
                    } else {
                        sql.run(&MoveToQueueEndParams {
                            person_id: &person_id,
                            queued_at: &now.to_rfc3339(),
                        })?;
                    }
                    Ok(())
                },
            )
            .await
    }

    /// Move `download`'s person to the queue's end: their download failed.
    pub(super) async fn requeue_download(&self, download: &QueuedDownload) -> Result<(), DbError> {
        let person_id = download.person_id.clone();
        let now = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| {
                sql.run(&MoveToQueueEndParams { person_id: &person_id, queued_at: &now })?;
                Ok(())
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PeopleQueued { id: String },
    "SELECT queued.id FROM person_download_queue AS queued ORDER BY queued.queued_at, queued.id"
);

#[cfg(any(test, feature = "test-utils"))]
coven::write!(
    QueueForTest(people: &'p str, queued_at: &'p str),
    r#"
    INSERT INTO person_download_queue (id, queued_at)
    SELECT person.value, :queued_at FROM json_each(:people) AS person WHERE true
    ON CONFLICT (id) DO NOTHING
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// Queue the people `people`, whatever records they link, so that a test
    /// of the queue's reads has a long queue to read.
    pub async fn queue_people_for_test(&self, people: &[String]) {
        let people = id_array(people);
        let now = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| -> Result<(), DbError> {
                sql.run(&QueueForTestParams { people: &people, queued_at: &now })?;
                Ok(())
            })
            .await
            .expect("the people are queued");
    }

    /// The people the queue holds, in its order.
    pub async fn queued_downloads_for_test(&self) -> Vec<String> {
        self.store
            .read_rows(PeopleQueuedParams {})
            .await
            .expect("the download queue reads")
            .into_iter()
            .map(|row| row.id)
            .collect()
    }
}

#[cfg(test)]
#[path = "person_download_queue_tests.rs"]
mod tests;
