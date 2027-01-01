//! The queue of the people whose data this device is still to download
//! (§2.3, "A person's data"), and the write that stores a download.
//!
//! A write that credits a person who links a catalog record, or gives a
//! person a record, queues them in its own transaction, so the library says
//! that their data is to come from the moment it holds them. Opening the page
//! of a person who links a record queues them too, so a band's member whom
//! the library holds by name alone is downloaded when someone looks. A
//! download that a source may answer later for moves them to the queue's end,
//! to be asked about at a time the queue records. One that stored everything
//! the person's sources give takes them off the queue and marks them
//! downloaded; one that a source's key, or a record that the mirror picked
//! lacks, kept something back from takes them off and marks nothing, so a
//! later credit, or opening their page, queues them again.

use super::image_writes::keep_person_picture_row;
use super::person_fill::PersonFillWrite;
use super::person_resolution::{IdentityRefusal, ResolvedPeople};
use super::*;
use bae_catalogs::person_fill::{FetchedPerson, FetchedPicture, PersonRecords};
use bae_diagnostics::kind_only_error;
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

// A part of a queued artist's data that a download gave: their `picture`, a
// language's `bio` or `links`, or another `name`.
coven::write!(
    RecordDownloadedPart(person_id: &'p str, field: &'p str, key: &'p str),
    r#"
    INSERT INTO person_download_parts (person_id, field, key)
    VALUES (:person_id, :field, :key)
    ON CONFLICT (person_id, field, key) DO NOTHING
"#
);

// Whether an earlier download gave the artist `person_id` that part.
coven::read!(
    DownloadGavePart(person_id: String, field: String, key: String) { gave: bool },
    r#"
    SELECT EXISTS (
        SELECT 1 FROM person_shown_as AS shown
        JOIN person_download_parts AS part ON part.person_id = shown.person_id
        WHERE shown.shown_person_id = :person_id AND part.field = :field AND part.key = :key
    ) AS gave
"#
);

coven::write!(
    ForgetDownloadedParts(person_id: &'p str),
    r#"
    DELETE FROM person_download_parts
    WHERE person_id IN (
        SELECT shown.person_id FROM person_shown_as AS shown
        WHERE shown.shown_person_id = :person_id)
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

// A merge moves a queued artist to the artist it shows as, during their
// download too. So the writes of a download's wait name the queued row by the
// id it was queued with, and write the rows of every artist that shows as
// whoever that id shows as now.
coven::write!(
    MoveToQueueEnd(queued: &'p str, queued_at: &'p str, retry_at: Option<i64>),
    r#"
    UPDATE person_download_queue
    SET queued_at = :queued_at, retry_at = :retry_at, musicbrainz_busy = 0
    WHERE id IN (
        SELECT shown.person_id FROM person_shown_as AS queued
        CROSS JOIN person_shown_as AS shown ON shown.shown_person_id = queued.shown_person_id
        WHERE queued.person_id = :queued)
"#
);

coven::write!(
    SetMusicbrainzBusy(queued: &'p str, busy: bool),
    r#"
    UPDATE person_download_queue SET musicbrainz_busy = :busy
    WHERE id IN (
        SELECT shown.person_id FROM person_shown_as AS queued
        CROSS JOIN person_shown_as AS shown ON shown.shown_person_id = queued.shown_person_id
        WHERE queued.person_id = :queued)
"#
);

// The person whose page opened, to be asked about now: the rows of every artist
// that shows as whoever `:queued` shows as.
coven::write!(
    AskNow(queued: &'p str),
    r#"
    UPDATE person_download_queue SET retry_at = NULL
    WHERE retry_at IS NOT NULL AND id IN (
        SELECT shown.person_id FROM person_shown_as AS queued
        CROSS JOIN person_shown_as AS shown ON shown.shown_person_id = queued.shown_person_id
        WHERE queued.person_id = :queued)
"#
);

// The people whose backoff ends by `:now`, to be asked about now.
coven::write!(
    EndDueRetries(now: i64),
    r#"
    UPDATE person_download_queue SET retry_at = NULL
    WHERE retry_at IS NOT NULL AND retry_at <= :now
"#
);

// What the last opening of the library left: a person waiting to be asked about
// again is asked about now, and nobody is asked about.
coven::write!(
    ForgetRetryTimes,
    r#"
    UPDATE person_download_queue SET retry_at = NULL WHERE retry_at IS NOT NULL
"#
);

coven::write!(
    ForgetMusicbrainzWaits,
    r#"
    UPDATE person_download_queue SET musicbrainz_busy = 0 WHERE musicbrainz_busy = 1
"#
);

// The soonest time a person is to be asked about again.
coven::read!(
    SoonestRetry { retry_at: i64 },
    r#"
    SELECT queued.retry_at
    FROM person_download_queue AS queued
    WHERE queued.retry_at IS NOT NULL
    ORDER BY queued.retry_at
    LIMIT 1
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

// Whether the artist the queued artist `queued` shows as takes a downloaded
// picture: they keep none, and no earlier download gave them one.
coven::read!(
    QueuedPersonTakesPicture(queued: String) { takes: bool },
    r#"
    SELECT NOT EXISTS (
               SELECT 1 FROM person_images AS image
               WHERE image.person_id = shown.shown_person_id)
           AND NOT EXISTS (
               SELECT 1 FROM person_shown_as AS same
               JOIN person_download_parts AS part ON part.person_id = same.person_id
               WHERE same.shown_person_id = shown.shown_person_id AND part.field = 'picture')
           AS takes
    FROM person_shown_as AS shown
    WHERE shown.person_id = :queued
"#
);

// Each entry of the queue with the artist it shows as, the records that
// artist links and whether they keep a picture. CROSS JOIN keeps the queue the
// outer loop, so a read in the queue's order walks its index and stops at the
// first artist it takes.
coven::fragment!(
    QueuedArtist {
        queued_id: String,
        queued_at: sql,
        retry_at: sql,
        person_id: String,
        musicbrainz: Option<String>,
        discogs: Option<String>,
        keeps_picture: bool,
    },
    r#"
    SELECT queued.id AS queued_id, queued.queued_at, queued.retry_at, person.id AS person_id,
           person.musicbrainz_artist_id AS musicbrainz,
           person.discogs_artist_id AS discogs,
           EXISTS (SELECT 1 FROM person_images AS image
                   WHERE image.person_id = person.id) AS keeps_picture
    FROM person_download_queue AS queued
    CROSS JOIN person_shown_as AS shown ON shown.person_id = queued.id
    CROSS JOIN people AS person ON person.id = shown.shown_person_id
"#
);

// The first queued artist to ask about now, as they show, by the queue's order.
coven::read!(
    NextInLine,
    r#"
    SELECT entry.*
    FROM @crate::records::person_download_queue::QueuedArtist AS entry
    WHERE entry.retry_at IS NULL
    ORDER BY entry.queued_at, entry.queued_id
    LIMIT 1
"#
);

// The newest entry of the queue to ask about now. A queued artist takes a
// rowid past every other, so this answers again as one is queued.
coven::read!(
    NewestQueued { queued_id: String, queued_order: i64 },
    r#"
    SELECT queued.id AS queued_id, queued.rowid AS queued_order
    FROM person_download_queue AS queued
    WHERE queued.retry_at IS NULL
    ORDER BY queued.rowid DESC
    LIMIT 1
"#
);

// [`NextInLine`] among the artists the releases of the JSON array `releases`
// credit.
coven::read!(
    NextOnReleases(releases: String),
    r#"
    SELECT entry.*
    FROM @crate::records::emptied::CreditedByReleases(releases: :releases) AS credited
    CROSS JOIN person_shown_as AS shown ON shown.person_id = credited.person_id
    CROSS JOIN person_shown_as AS same ON same.shown_person_id = shown.shown_person_id
    CROSS JOIN @crate::records::person_download_queue::QueuedArtist AS entry
            ON entry.queued_id = same.person_id
    WHERE entry.retry_at IS NULL
    ORDER BY entry.queued_at, entry.queued_id
    LIMIT 1
"#
);

// [`NextInLine`] among the artists the JSON array `pages` names, one it names
// sooner before one it names later.
coven::read!(
    NextOnPages(pages: String),
    r#"
    SELECT entry.*
    FROM json_each(:pages) AS page
    CROSS JOIN person_shown_as AS shown ON shown.person_id = page.value
    CROSS JOIN person_shown_as AS same ON same.shown_person_id = shown.shown_person_id
    CROSS JOIN @crate::records::person_download_queue::QueuedArtist AS entry
            ON entry.queued_id = same.person_id
    WHERE entry.retry_at IS NULL
    ORDER BY page.key, entry.queued_at, entry.queued_id
    LIMIT 1
"#
);

// Whether a release of the JSON array `releases` credits the artist
// `person_id`, as it shows.
coven::read!(
    CreditedOnReleases(releases: String, person_id: String) { credited: bool },
    r#"
    SELECT EXISTS (
        SELECT 1
        FROM @crate::records::emptied::CreditedByReleases(releases: :releases) AS credited
        JOIN person_shown_as AS shown ON shown.person_id = credited.person_id
        WHERE shown.shown_person_id = :person_id
    ) AS credited
"#
);

/// Why a queued person is downloaded now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    /// Someone has their page open.
    Page,
    /// Someone looks at the details of a release that credits them.
    Release,
    /// They are next in the queue's order, and nobody awaits them.
    Queue,
}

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
    fn of(artist: QueuedArtist) -> Self {
        Self {
            queued_id: artist.queued_id,
            person_id: artist.person_id,
            records: PersonRecords { musicbrainz: artist.musicbrainz, discogs: artist.discogs },
            picture: !artist.keeps_picture,
        }
    }
}

/// Why storing a download did not commit.
#[derive(Debug, thiserror::Error)]
pub(super) enum DownloadRefusal {
    #[error(transparent)]
    Identity(#[from] IdentityRefusal),
    /// The write staged a picture for a person who takes none.
    #[error("the person takes no downloaded picture")]
    PictureNotTaken,
}

kind_only_error!(DownloadRefusal { Identity, PictureNotTaken });

/// Why a download's store did not commit.
pub(super) type DownloadWriteError = WriteError<DownloadRefusal>;

/// Whether an earlier download gave the artist `person_id` the part of their
/// data that `field` and `key` name.
fn gave_part_on(
    sql: &impl bae_store::ReadStatements,
    person_id: &str,
    field: &str,
    key: &str,
) -> Result<bool, DbError> {
    let statement = DownloadGavePartParams {
        person_id: person_id.to_owned(),
        field: field.to_owned(),
        key: key.to_owned(),
    };
    Ok(bae_store::statement_row(sql, &statement)?.gave)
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
    /// The person to download next among those to ask about now: the first of
    /// `pages` who is queued where there is one, else one the releases `open`
    /// credit, else the first of the queue.
    pub(super) async fn next_download(
        &self,
        pages: &[String],
        open: &[String],
    ) -> Result<Option<(QueuedDownload, Turn)>, DbError> {
        let pages = (!pages.is_empty()).then(|| id_array(pages));
        let releases = (!open.is_empty()).then(|| id_array(open));
        self.store
            .read_coven(move |sql| {
                if let Some(pages) = pages {
                    let statement = NextOnPagesParams { pages };
                    if let Some(row) = bae_store::statement_optional(&sql, &statement)? {
                        return Ok(Some((QueuedDownload::of(row.entry), Turn::Page)));
                    }
                }
                if let Some(releases) = releases {
                    let statement = NextOnReleasesParams { releases };
                    if let Some(row) = bae_store::statement_optional(&sql, &statement)? {
                        return Ok(Some((QueuedDownload::of(row.entry), Turn::Release)));
                    }
                }
                Ok(bae_store::statement_optional(&sql, &NextInLineParams {})?
                    .map(|row| (QueuedDownload::of(row.entry), Turn::Queue)))
            })
            .await
    }

    /// Queue the person `person_id`, whose page opened, where their data is to
    /// download, to be asked about now even though an earlier ask failed.
    /// Returns the id they show as, none for a person the library doesn't hold.
    pub(super) async fn queue_opened_person(
        &self,
        person_id: &str,
    ) -> Result<Option<String>, DbError> {
        let person_id = person_id.to_owned();
        let now = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| -> Result<_, DbError> {
                let people = id_array(std::slice::from_ref(&person_id));
                sql.run(&QueuePeopleParams { credited: &people, queued_at: &now })?;
                sql.run(&AskNowParams { queued: &person_id })?;
                let statement = QueuedPersonNowParams { queued: person_id };
                let person = bae_store::statement_optional(&sql, &statement)?;
                Ok(person.map(|person| person.person_id))
            })
            .await
    }

    /// Whether a release of `releases` credits the artist `person_id`.
    pub(super) async fn credited_on(
        &self,
        releases: &[String],
        person_id: &str,
    ) -> Result<bool, DbError> {
        if releases.is_empty() {
            return Ok(false);
        }
        let statement = CreditedOnReleasesParams {
            releases: id_array(releases),
            person_id: person_id.to_owned(),
        };
        self.store
            .read_coven(move |sql| Ok(bae_store::statement_row(&sql, &statement)?.credited))
            .await
    }

    /// Follow the newest entry of the queue to ask about now, by its id and
    /// its order: it answers again as one is queued.
    pub(super) fn follow_download_queue(&self) -> coven::LiveQuery<Option<(String, i64)>, DbError> {
        self.store.subscribe(NewestQueuedParams {}).process(|rows| {
            Ok(rows.into_iter().next().map(|row| (row.queued_id, row.queued_order)))
        })
    }

    /// When the soonest person waiting to be asked about again is, by the
    /// wall clock in milliseconds since the epoch.
    pub(super) async fn soonest_retry(&self) -> Result<Option<i64>, DbError> {
        self.store
            .read_coven(|sql| {
                Ok(bae_store::statement_optional(&sql, &SoonestRetryParams {})?
                    .map(|row| row.retry_at))
            })
            .await
    }

    /// Make the people waiting to be asked about again by `now` people to ask
    /// about now.
    pub(super) async fn end_due_retries(&self, now: i64) -> Result<(), DbError> {
        self.store
            .write(move |sql| {
                sql.run(&EndDueRetriesParams { now })?;
                Ok(())
            })
            .await
    }

    /// Drop the waits the library's last opening left, so this one asks about
    /// each queued person at once.
    pub(super) async fn forget_download_waits(&self) -> Result<(), DbError> {
        self.store
            .write(|sql| {
                sql.run(&ForgetRetryTimesParams {})?;
                sql.run(&ForgetMusicbrainzWaitsParams {})?;
                Ok(())
            })
            .await
    }

    /// Record whether MusicBrainz keeps the download of the queued person
    /// `queued` waiting.
    pub(super) async fn set_musicbrainz_busy(
        &self,
        queued: &str,
        busy: bool,
    ) -> Result<(), DbError> {
        let queued = queued.to_owned();
        self.store
            .write(move |sql| {
                sql.run(&SetMusicbrainzBusyParams { queued: &queued, busy })?;
                Ok(())
            })
            .await
    }

    /// Store what was fetched for `download`, in one write, on the artist the
    /// queued person shows as: what MusicBrainz says of them where they keep
    /// nothing said, each language's bio and links where they keep none,
    /// their other names, their members and bands, and the picture while they
    /// keep none. A part that an earlier download of them gave is not stored
    /// again, so what the person removed stays removed. A person whom a source
    /// may answer later for moves to the queue's end, to be asked about at
    /// `retry_at`, and one who links other records than were asked moves
    /// there to be asked about now. Any other leaves the queue: downloaded,
    /// unless a source's key, or a record that the mirror lacks, kept
    /// something back. A person the library no longer holds stores nothing.
    pub(super) async fn store_download(
        &self,
        download: &QueuedDownload,
        fetched: FetchedPerson,
        retry_at: Option<i64>,
    ) -> Result<(), DownloadWriteError> {
        // A file that a write stages and no row names fails the write, so the
        // picture is staged only for a person who takes one.
        let picture = match &fetched.picture {
            Some(picture) if self.takes_picture(&download.queued_id).await? => {
                Some(picture.clone())
            }
            _ => None,
        };
        match self.write_download(download, &fetched, picture, retry_at).await {
            // The person gained a picture between that read and the write,
            // which stored nothing: it is written again without the picture.
            Err(WriteError::Refused(DownloadRefusal::PictureNotTaken)) => {
                self.write_download(download, &fetched, None, retry_at).await
            }
            written => written,
        }
    }

    /// Whether the artist the queued person `queued` shows as takes a
    /// downloaded picture.
    async fn takes_picture(&self, queued: &str) -> Result<bool, DbError> {
        let statement = QueuedPersonTakesPictureParams { queued: queued.to_owned() };
        let row =
            self.store.read(move |sql| bae_store::statement_optional(&sql, &statement)).await?;
        Ok(row.is_some_and(|row| row.takes))
    }

    /// [`Self::store_download`]'s write, which keeps `picture`, one of
    /// `fetched`'s that the person took as it was read.
    async fn write_download(
        &self,
        download: &QueuedDownload,
        fetched: &FetchedPerson,
        picture: Option<FetchedPicture>,
        retry_at: Option<i64>,
    ) -> Result<(), DownloadWriteError> {
        let now = self.store.now_utc();
        let fill = PersonFillWrite::new(fetched.fill.clone(), &*self.ids, now);
        let offers_picture = fetched.picture.is_some();
        let picture = picture
            .map(|picture| (self.ids.new_id().to_string(), picture.source_url, picture.jpeg));
        let held_back = fetched.held_back;
        let asked = download.records.clone();
        let queued = download.queued_id.clone();
        let requeued = download.queued_id.clone();
        self.store
            .write_staged(
                move |batch| {
                    Ok(picture.as_ref().map(|(id, source_url, jpeg)| {
                        let file = batch.put_file(
                            crate::synced::PERSON_IMAGES_NAMESPACE,
                            jpeg.clone(),
                            coven::Place::Cloud,
                        );
                        (id.clone(), source_url.clone(), file)
                    }))
                },
                move |sql, picture| {
                    let statement = QueuedPersonTakesPictureParams { queued: queued.clone() };
                    let takes_picture = bae_store::statement_optional(&sql, &statement)?
                        .is_some_and(|row| row.takes);
                    let statement = QueuedPersonNowParams { queued };
                    let Some(person) = bae_store::statement_optional(&sql, &statement)? else {
                        // The staged picture is of nobody, which refuses the
                        // write; the one that stages none stores nothing.
                        return match picture {
                            Some(_) => Err(WriteError::Refused(DownloadRefusal::PictureNotTaken)),
                            None => Ok(()),
                        };
                    };
                    let person_id = person.person_id;
                    if let Some((id, source_url, file)) = &picture {
                        if !takes_picture {
                            return Err(WriteError::Refused(DownloadRefusal::PictureNotTaken));
                        }
                        let image = DbPersonImage::copied_from(&person_id, source_url);
                        keep_person_picture_row(&sql, id, &image, file)?;
                    }
                    let mut fill = fill;
                    let mut given = fill
                        .leave_out_given(|field, key| gave_part_on(&sql, &person_id, field, key))?;
                    fill.write_on(&sql, &person_id)
                        .map_err(|error| error.map_refusal(DownloadRefusal::Identity))?;
                    if offers_picture {
                        given.push(("picture", String::new()));
                    }
                    for (field, key) in &given {
                        sql.run(&RecordDownloadedPartParams { person_id: &person_id, field, key })?;
                    }
                    let records =
                        PersonRecords { musicbrainz: person.musicbrainz, discogs: person.discogs };
                    if retry_at.is_none() && records == asked {
                        if !held_back {
                            sql.run(&MarkDownloadedParams { person_id: &person_id })?;
                            sql.run(&ForgetDownloadedPartsParams { person_id: &person_id })?;
                        }
                        sql.run(&TakeOffQueueParams { person_id: &person_id })?;
                    } else {
                        sql.run(&MoveToQueueEndParams {
                            queued: &requeued,
                            queued_at: &now.to_rfc3339(),
                            retry_at,
                        })?;
                    }
                    Ok(())
                },
            )
            .await
    }

    /// Move `download`'s person to the queue's end, to be asked about at
    /// `retry_at`: their download failed.
    pub(super) async fn requeue_download(
        &self,
        download: &QueuedDownload,
        retry_at: i64,
    ) -> Result<(), DbError> {
        let queued = download.queued_id.clone();
        let now = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| {
                sql.run(&MoveToQueueEndParams {
                    queued: &queued,
                    queued_at: &now,
                    retry_at: Some(retry_at),
                })?;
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

    /// Store `fetched` as the download of the queued person `person_id`, whom
    /// the sources were asked about by `records`.
    pub async fn store_download_for_test(
        &self,
        person_id: &str,
        records: PersonRecords,
        fetched: FetchedPerson,
    ) {
        let download = QueuedDownload {
            queued_id: person_id.to_owned(),
            person_id: person_id.to_owned(),
            records,
            picture: false,
        };
        let retry_at = fetched.unanswered.then_some(0);
        self.store_download(&download, fetched, retry_at).await.expect("the download is stored");
    }

    /// Queue the person `person_id` as their page opening does.
    pub async fn queue_opened_person_for_test(&self, person_id: &str) {
        self.queue_opened_person(person_id).await.expect("the person is queued");
    }

    /// Have MusicBrainz keep the download of the queued person `person_id`
    /// waiting.
    pub async fn set_musicbrainz_busy_for_test(&self, person_id: &str) {
        self.set_musicbrainz_busy(person_id, true).await.expect("the wait is recorded");
    }

    /// Make the people whose backoff has passed by `now` people to ask about
    /// now.
    pub async fn end_due_retries_for_test(&self, now: i64) {
        self.end_due_retries(now).await.expect("the backoffs end");
    }

    /// Forget the waits, as the library's opening does.
    pub async fn forget_download_waits_for_test(&self) {
        self.forget_download_waits().await.expect("the waits are forgotten");
    }

    /// Wait until the queue holds nobody, for a library whose downloads run.
    pub async fn people_downloaded_for_test(&self) {
        // Every entry, not [`Self::follow_download_queue`]'s newest one to ask
        // about now, which reads the same while someone waits out a backoff as
        // once they are gone.
        let entries = self
            .store
            .subscribe(PeopleQueuedParams {})
            .process(|rows| Ok(rows.into_iter().map(|row| row.id).collect::<Vec<String>>()));
        let mut queue = self.store.results(entries);
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            while !queue
                .next()
                .await
                .expect("the queue is followed")
                .expect("the queue reads")
                .is_empty()
            {}
        })
        .await
        .expect("the queued people are downloaded");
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

/// Plant, in the library file under `directory`, a trigger that fails each
/// write that queues a person, as a full disk would.
#[cfg(test)]
pub(crate) fn plant_failing_queue_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "person_download_queue",
        "CREATE TRIGGER planted_full_queue BEFORE INSERT ON person_download_queue \
         BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;",
    );
}

/// Take away what [`plant_failing_queue_for_test`] planted.
#[cfg(test)]
pub(crate) fn mend_failing_queue_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "person_download_queue",
        "DROP TRIGGER planted_full_queue;",
    );
}

/// Have each update of a row of the queue in the library under `directory`
/// fail, as a full disk fails a write.
#[cfg(test)]
pub(super) fn refuse_queue_updates(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "person_download_queue",
        "CREATE TRIGGER person_download_queue_refused BEFORE UPDATE ON person_download_queue
         BEGIN SELECT RAISE(ABORT, 'planted: the disk is full'); END;",
    );
}

#[cfg(test)]
#[path = "person_download_queue_tests.rs"]
mod tests;
