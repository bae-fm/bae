//! What each transfer queue is doing as a whole: how many entries it holds in
//! each phase, which one runs, and what holds it back.

use crate::release_queue::QueueWait;
use bae_records::TransferWait;

// How many downloads are in each phase, and whether there is any download and
// any failed one. `waiting` counts the pins that wait for an original on the
// computer that keeps the library, and `queued` the downloads that wait their
// turn or their next try, or for what holds the queue, with a pin that waits
// for an original of a release that the library no longer has, whose row shows
// as queued too ([`crate::DownloadEntry`]).
coven::fragment!(
    DownloadQueueTally {
        queued: sql,
        active: sql,
        waiting: sql,
        failed: sql,
        has_entries: sql,
        has_failures: sql,
    },
    r#"
    SELECT COUNT(*) FILTER (WHERE doing.step IN ('queued', 'retrying')) AS queued,
           COUNT(*) FILTER (WHERE doing.step = 'running') AS active,
           COUNT(*) FILTER (WHERE doing.step = 'original_unavailable') AS waiting,
           COUNT(*) FILTER (WHERE doing.step = 'failed') AS failed,
           COUNT(*) > 0 AS has_entries,
           COUNT(*) FILTER (WHERE doing.step = 'failed') > 0 AS has_failures
    FROM (SELECT CASE WHEN asked.name IN (SELECT active.name
                                          FROM coven_running_download AS active)
                      THEN 'running'
                     WHEN asked.state = 'original_unavailable'
                          AND NOT EXISTS (
                              SELECT 1
                              FROM @bae_records::records::spread_fragments::ReleaseFileRow AS filed
                              WHERE filed.stored_file = asked.file)
                      THEN 'queued'
                     ELSE asked.state END AS step
          FROM coven_downloads AS asked) AS doing
"#
);

// What the download queue is doing: whether it holds a download that waits or
// runs, which a failed one and a pin that waits for an original don't count
// for, the release it runs, whether the person paused it, and what holds
// it back.
coven::fragment!(
    DownloadQueueWork complete { download_working: bool },
    r#"
    SELECT hold.download_active IS NOT NULL
               OR EXISTS (SELECT 1 FROM coven_downloads AS held
                          WHERE held.state IN ('queued', 'retrying')) AS download_working,
           hold.*
    FROM @crate::queue_counts::DownloadQueueHold AS hold
"#
);

impl DownloadQueueWork {
    /// What holds the queue back; `None` when nothing does.
    pub fn wait(&self) -> Result<Option<QueueWait>, bae_store::DbError> {
        self.hold.wait()
    }

    /// The release the queue runs, if it runs one.
    pub fn active_release(&self) -> Option<&str> {
        self.hold.download_active.as_deref()
    }
}

// What the export and save queue is doing, as [`DownloadQueueWork`] reads the
// download queue; it needs no network.
coven::fragment!(
    OutputQueueWork complete { output_working: bool, output_paused: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM output_queue AS held
                   WHERE held.state IN ('queued', 'active')) AS output_working,
           pause.paused AS output_paused,
           (SELECT running.release_id FROM output_queue AS running
            WHERE running.state = 'active') AS output_active
    FROM output_queue_pause AS pause
"#
);

impl OutputQueueWork {
    /// What holds the queue back; `None` when nothing does.
    pub fn wait(&self) -> Option<QueueWait> {
        self.output_paused.then_some(QueueWait::Transfer(TransferWait::Paused))
    }

    /// The release the queue runs, if it runs one.
    pub fn active_release(&self) -> Option<&str> {
        self.output_active.as_deref()
    }
}

// What the library's downloads are doing together, as one row: the release
// downloading now and as which kind, NULL while none is, whether the person
// paused them, and what holds them back. `download_wait` names the wait
// ([`DownloadQueueHold::wait`] gives what it names), the first that holds:
// `paused` while the person paused downloads or sync isn't running; nothing
// while a release downloads; `offline` while coven says that the device can't
// reach storage; `computer` while the computer that keeps the library does not
// answer, whose name is in `storage_location`; `metered` while a pin waits for
// an unmetered network; and `retrying` while a download waits for its next try
// or a provider's cooldown to end, the earliest at `download_wait_at`. NULL when
// nothing holds them. Each download's wait is coven's, as
// `coven_download_phases` gives it.
coven::fragment!(
    DownloadQueueHold complete {
        download_active: Option<String>,
        download_active_kind: Option<coven::DownloadKind>,
        download_paused: bool,
        download_wait: Option<String>,
        download_wait_at: Option<i64>,
        storage_location: Option<coven::StorageConfig>,
    },
    r#"
    SELECT doing.active AS download_active, doing.active_kind AS download_active_kind,
           pause.paused AS download_paused,
           CASE WHEN pause.paused OR doing.not_syncing THEN 'paused'
                WHEN doing.active IS NOT NULL THEN NULL
                WHEN doing.offline THEN 'offline'
                WHEN doing.waiting AND keeper.computer_away THEN 'computer'
                WHEN doing.metered THEN 'metered'
                WHEN doing.wait_at IS NOT NULL THEN 'retrying'
           END AS download_wait, doing.wait_at AS download_wait_at,
           keeper.storage_location
    FROM coven_download_pause AS pause
    JOIN @bae_store::network::KeepingComputer AS keeper ON 1
    JOIN (SELECT MAX(phases.name) FILTER (WHERE phases.phase = 'downloading') AS active,
                 MAX(phases.kind) FILTER (WHERE phases.phase = 'downloading') AS active_kind,
                 MAX(phases.phase = 'waiting') AS waiting,
                 MAX(phases.wait = 'not_syncing') AS not_syncing,
                 MAX(phases.wait = 'offline') AS offline,
                 MAX(phases.wait = 'metered') AS metered,
                 MIN(phases.at) AS wait_at
          FROM coven_download_phases AS phases) AS doing ON 1
"#
);

impl DownloadQueueHold {
    /// What holds the downloads back; `None` when nothing does.
    pub fn wait(&self) -> Result<Option<QueueWait>, bae_store::DbError> {
        let unreadable = |name: &str| {
            bae_store::DbError::unreadable("what the library's downloads wait for", name)
        };
        self.download_wait
            .as_deref()
            .map(|name| match name {
                "computer" => {
                    let location =
                        self.storage_location.as_ref().ok_or_else(|| unreadable(name))?;
                    let computer = bae_store::network::keeping_computer_name(location)?;
                    Ok(QueueWait::Computer(computer.to_owned()))
                }
                _ => TransferWait::named(name, self.download_wait_at)
                    .map(QueueWait::Transfer)
                    .ok_or_else(|| unreadable(name)),
            })
            .transpose()
    }
}

// What holds the download queue back.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    DownloadHeldBy,
    r#"
    SELECT hold.*
    FROM @crate::queue_counts::DownloadQueueHold AS hold
"#
);

/// Follow what holds the download queue back, for a test that waits for it.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_download_wait(
    store: &bae_store::Store,
) -> coven::LiveQuery<Option<QueueWait>, bae_store::DbError> {
    store.subscribe_row(DownloadHeldByParams {}).process(|row| row.hold.wait())
}
