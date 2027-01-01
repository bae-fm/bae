//! Each queue's pause, and what the download queue's counts are read from.

use crate::release_queue::QueueWait;

// Whether the person paused each queue.
coven::fragment!(
    QueuePause { paused: sql, queue: sql },
    r#"
    SELECT kept.queue, kept.paused
    FROM release_queues AS kept
"#
);

// How many entries of the download queue are in each phase, and whether it
// holds any entry and any failed one. `waiting` counts the pins that wait for
// an original on the computer that keeps the library.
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
    SELECT COUNT(*) FILTER (WHERE kept.state = 'queued') AS queued,
           COUNT(*) FILTER (WHERE kept.state = 'active') AS active,
           COUNT(*) FILTER (WHERE kept.state = 'waiting') AS waiting,
           COUNT(*) FILTER (WHERE kept.state = 'failed') AS failed,
           COUNT(*) > 0 AS has_entries,
           COUNT(*) FILTER (WHERE kept.state = 'failed') > 0 AS has_failures
    FROM download_queue AS kept
"#
);

// What the download queue is doing: whether it holds an entry that is queued or
// runs, which a failed one and a pin that waits for an original don't count
// for, the release it runs, whether the person paused it, and what holds
// it back.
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

// What the Activity panel and its indicator read of the download queue: the
// kind of the entry downloading now, NULL while none is, whether the person
// paused the queue, and what holds it back. `download_wait` names the wait ([`DownloadQueueHold::wait`]
// gives what it names): `paused` while the person paused the queue, `offline`
// while coven says the device has no usable network, `computer` while the
// computer that keeps the library does not answer, whose name is in
// `storage_location`; NULL when nothing holds the queue, or no network state
// tells.
coven::fragment!(
    DownloadQueueHold complete {
        download_active_kind: Option<String>,
        download_paused: bool,
        download_wait: Option<String>,
        storage_location: Option<coven::StorageConfig>,
    },
    r#"
    SELECT (SELECT running.kind FROM download_queue AS running
            WHERE running.state = 'active') AS download_active_kind,
           pause.paused AS download_paused,
           CASE WHEN pause.paused THEN 'paused'
                WHEN way.network_usable = 0 THEN 'offline'
                WHEN way.computer_away THEN 'computer'
           END AS download_wait,
           way.storage_location
    FROM @crate::queue_counts::QueuePause AS pause
    JOIN @bae_store::network::DownloadWay AS way ON 1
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
                "computer" => {
                    let location = self.storage_location.as_ref().ok_or_else(|| {
                        bae_store::DbError::unreadable("the download queue's wait", name)
                    })?;
                    let computer = bae_store::network::keeping_computer_name(location)?;
                    Ok(QueueWait::Computer(computer.to_owned()))
                }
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
