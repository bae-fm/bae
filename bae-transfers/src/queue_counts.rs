//! Each queue's pause, and what the download queue's counts are read from. A
//! composed read spreads [`StoredDownloadCounts`] to count the queue in its
//! own statement.

use crate::release_queue::{QueueWait, ReleaseQueueCounts, ReleaseQueueProgress};

// Whether the person paused each queue.
coven::fragment!(
    QueuePause { paused: bool, queue: sql },
    r#"
    SELECT kept.queue, kept.paused
    FROM release_queues AS kept
"#
);

// How many entries of the download queue are in each phase, and whether it
// holds any entry and any failed one.
coven::fragment!(
    DownloadQueueTally {
        queued: u32,
        active: u32,
        failed: u32,
        has_entries: bool,
        has_failures: bool,
    },
    r#"
    SELECT COUNT(*) FILTER (WHERE kept.state = 'queued') AS queued,
           COUNT(*) FILTER (WHERE kept.state = 'active') AS active,
           COUNT(*) FILTER (WHERE kept.state = 'failed') AS failed,
           COUNT(*) > 0 AS has_entries,
           COUNT(*) FILTER (WHERE kept.state = 'failed') > 0 AS has_failures
    FROM download_queue AS kept
"#
);

// Whether coven says the device has a usable network: one row, NULL where
// nothing tells.
coven::fragment!(
    NetworkUsable { network_usable: Option<bool> },
    r#"
    SELECT (SELECT usable FROM coven_network) AS network_usable
"#
);

// What the download queue is doing: whether it holds an entry waiting or
// running, the release it runs, and what holds it back.
coven::fragment!(
    DownloadQueueWork complete { download_working: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM download_queue AS held
                   WHERE held.state IN ('queued', 'active')) AS download_working,
           (SELECT running.release_id FROM download_queue AS running
            WHERE running.state = 'active') AS download_active,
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
        self.download_active.as_deref()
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
    FROM @crate::queue_counts::QueuePause AS pause
    WHERE pause.queue = 'output'
"#
);

impl OutputQueueWork {
    /// What holds the queue back; `None` when nothing does.
    pub fn wait(&self) -> Option<QueueWait> {
        QueueWait::of(self.output_paused, None)
    }

    /// The release the queue runs, if it runs one.
    pub fn active_release(&self) -> Option<&str> {
        self.output_active.as_deref()
    }
}

// The download queue's counts and what holds it back.
coven::fragment!(
    StoredDownloadCounts,
    r#"
    SELECT tally.*, hold.*
    FROM @crate::queue_counts::DownloadQueueTally AS tally
    JOIN @crate::queue_counts::DownloadQueueHold AS hold ON 1
"#
);

impl StoredDownloadCounts {
    /// How many entries the download queue holds in each phase, and what
    /// holds it back.
    pub fn into_counts(self) -> Result<ReleaseQueueCounts, bae_store::DbError> {
        let Self { tally, hold } = self;
        Ok(ReleaseQueueCounts {
            total: ReleaseQueueProgress {
                queued: tally.queued,
                active: tally.active,
                failed: tally.failed,
            },
            has_entries: tally.has_entries,
            has_failures: tally.has_failures,
            wait: hold.wait()?,
        })
    }
}

// What the Activity panel and its indicator read of the download queue: whether
// an entry is downloading now, and what holds the queue back. `download_wait`
// names the wait ([`DownloadQueueHold::wait`] gives what it names): `paused`
// while the person paused the queue, `offline` while coven says the device has
// no usable network; NULL when nothing holds the queue, or no network state
// tells.
coven::fragment!(
    DownloadQueueHold complete { download_moving: bool, download_wait: Option<String> },
    r#"
    SELECT EXISTS (SELECT 1 FROM download_queue AS running
                   WHERE running.state = 'active') AS download_moving,
           CASE WHEN pause.paused THEN 'paused'
                WHEN network.network_usable = 0 THEN 'offline'
           END AS download_wait
    FROM @crate::queue_counts::QueuePause AS pause
    JOIN @crate::queue_counts::NetworkUsable AS network ON 1
    WHERE pause.queue = 'download'
"#
);

impl DownloadQueueHold {
    /// What holds the download queue back; `None` when nothing does.
    pub fn wait(&self) -> Result<Option<QueueWait>, bae_store::DbError> {
        self.download_wait
            .as_deref()
            .map(|name| match name {
                "paused" => Ok(QueueWait::Paused),
                "offline" => Ok(QueueWait::Offline),
                _ => Err(bae_store::DbError::unreadable("the download queue's wait", name)),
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
