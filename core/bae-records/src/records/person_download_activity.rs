//! What the Activity panel reads of the downloads of people's data (§6.4):
//! how many of the batch's people are done, and what the downloads wait for.

use bae_store::DbError;

// How many people the download batch holds, and how many of them are done. A
// person merged into another counts as the one they show as. A queued person
// is not done; every other person of the batch is.
coven::fragment!(
    PersonDownloadCounts complete { metadata_total: u32, metadata_done: u32 },
    r#"
    SELECT counts.total AS metadata_total, counts.total - counts.queued AS metadata_done
    FROM (SELECT
              (SELECT COUNT(*)
               FROM person_download_batch AS batch
               CROSS JOIN person_shown_as AS shown ON shown.person_id = batch.id
               WHERE shown.shown_person_id = batch.id) AS total,
              (SELECT COUNT(DISTINCT shown.shown_person_id)
               FROM person_download_queue AS queued
               CROSS JOIN person_shown_as AS shown ON shown.person_id = queued.id) AS queued)
         AS counts
"#
);

// Whether anyone is left to download, and what the downloads wait for, as one
// row ([`PersonDownloadState::wait`] gives what `metadata_wait` names). The
// first that holds names the wait: `offline` while coven says the device has no
// usable network; `musicbrainz_busy` while MusicBrainz keeps the person asked
// about waiting; `retrying` while every person left waits to be asked about
// again, `metadata_wait_at` being the soonest of those times. NULL while a
// download runs, and once nobody is left.
coven::fragment!(
    PersonDownloadState complete {
        metadata_queued: bool,
        metadata_wait: Option<String>,
        metadata_wait_at: Option<i64>,
    },
    r#"
    SELECT EXISTS (SELECT 1 FROM person_download_queue) AS metadata_queued,
           CASE
               WHEN NOT EXISTS (SELECT 1 FROM person_download_queue) THEN NULL
               WHEN network.network_usable = 0 THEN 'offline'
               WHEN EXISTS (SELECT 1 FROM person_download_queue
                            WHERE musicbrainz_busy = 1) THEN 'musicbrainz_busy'
               WHEN NOT EXISTS (SELECT 1 FROM person_download_queue
                                WHERE retry_at IS NULL) THEN 'retrying'
           END AS metadata_wait,
           (SELECT retry_at FROM person_download_queue WHERE retry_at IS NOT NULL
            ORDER BY retry_at LIMIT 1) AS metadata_wait_at
    FROM @crate::records::network::NetworkUsable AS network
"#
);

/// What the downloads of people's data wait for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonDownloadWait {
    /// The device has no usable network.
    Offline,
    /// MusicBrainz is turning everyone away.
    MusicBrainzBusy,
    /// Every person left is asked about again later, the soonest of them at
    /// `at_ms`, in milliseconds since the Unix epoch.
    Retrying { at_ms: i64 },
}

impl PersonDownloadState {
    /// What the downloads wait for; `None` when they wait for nothing.
    pub fn wait(&self) -> Result<Option<PersonDownloadWait>, DbError> {
        let Some(name) = self.metadata_wait.as_deref() else { return Ok(None) };
        let wait = match (name, self.metadata_wait_at) {
            ("offline", _) => PersonDownloadWait::Offline,
            ("musicbrainz_busy", _) => PersonDownloadWait::MusicBrainzBusy,
            ("retrying", Some(at_ms)) => PersonDownloadWait::Retrying { at_ms },
            _ => return Err(DbError::unreadable("the downloads' wait", name)),
        };
        Ok(Some(wait))
    }
}

// The batch's counts and the downloads' state: one row.
#[cfg(test)]
coven::read!(
    PersonDownloadActivityRead(),
    r#"
    SELECT counts.*, state.*
    FROM @crate::records::person_download_activity::PersonDownloadCounts AS counts
    JOIN @crate::records::person_download_activity::PersonDownloadState AS state ON 1
"#
);

/// The downloads of people's data as the Activity panel reads them.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PersonDownloadActivity {
    pub done: u32,
    pub total: u32,
    pub wait: Option<PersonDownloadWait>,
}

/// Follow the downloads of people's data as the Activity panel reads them.
#[cfg(test)]
pub(super) fn follow_person_download_activity(
    store: &bae_store::Store,
) -> coven::LiveQuery<PersonDownloadActivity, DbError> {
    store.subscribe_row(PersonDownloadActivityReadParams {}).process(|row| {
        Ok(PersonDownloadActivity {
            done: row.counts.metadata_done,
            total: row.counts.metadata_total,
            wait: row.state.wait()?,
        })
    })
}

#[cfg(test)]
#[path = "person_download_activity_tests.rs"]
mod tests;
