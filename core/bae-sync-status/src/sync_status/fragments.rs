//! What the sync status offers to reads: coven's sync state with what the
//! library holds beside it, and its two parts, why this device's last start
//! failed and where its storage setup stands. A read composes them as
//! fragments, so no other domain reads the sync status's table.

coven::fragment!(
    StartFailure,
    r#"
    SELECT failure.category, failure.storage_failure, failure.required_access,
           failure.size_bytes, failure.limit_bytes, failure.detail
    FROM sync_start_failure AS failure
"#
);

// The newest storage setup that ended undone, if any. coven names how an
// operation ended in `outcome_kind`.
coven::fragment!(
    UndoneSetup {
        operation: i64,
        outcome: Option<coven::StorageSetupOutcome>,
    },
    r#"
    SELECT setup.operation, setup.outcome
    FROM coven_operations AS setup
    WHERE setup.kind = 'StorageSetup' AND setup.outcome_kind IN ('undone', 'rejected')
    ORDER BY setup.operation DESC
    LIMIT 1
"#
);

// One row always: whether a storage setup runs, which is one in
// `coven_operations` with no outcome yet, beside the newest one that ended
// undone.
coven::fragment!(
    StorageSetup { setup_running: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM coven_operations AS setup
                   WHERE setup.kind = 'StorageSetup' AND setup.outcome IS NULL)
               AS setup_running,
           undone.*
    FROM (SELECT 1) AS one
    LEFT JOIN @crate::sync_status::fragments::UndoneSetup AS undone ON 1
"#
);

// The location recorded on this device with its account and folder labels, as
// coven's sync status row holds it; none while no storage is set up. One row.
coven::fragment!(
    RecordedLocation complete { location: Option<coven::StorageConfig> },
    r#"
    SELECT status.location FROM coven_sync_status AS status
"#
);

// A failure of this device's own that coven's state leaves unsaid while the
// computer that keeps the library does not answer, since coven ranks that
// state higher: the first pending record that names one, such as a full disk.
// A failed download is on its release, where the person retries it, and is no
// failure of sync.
coven::fragment!(
    OwnFailure {
        record: coven::PendingRecord,
        cause: Option<String>,
    },
    r#"
    SELECT pending.record, pending.cause
    FROM coven_sync_state AS unanswered
    JOIN coven_pending AS pending ON unanswered.state = 'computer_not_reached'
    WHERE pending.subject_kind <> 'download'
      AND (json_type(CAST(pending.record AS TEXT), '$.reason.Refused') IS NOT NULL
           OR json_extract(CAST(pending.record AS TEXT), '$.reason') = 'RebuildFailed'
           OR json_extract(CAST(pending.record AS TEXT), '$.reason.Failed') <> 'Shutdown')
    ORDER BY pending.position
    LIMIT 1
"#
);

// One row: coven's sync state, whether it says this device is offline, with or
// without unsent changes, and when sync last finished, what a retry would
// do, the recorded location, which way leads to the computer that keeps the
// library, where another one does, what keeps this device and the others from
// each other, this device's own failure that the state leaves unsaid, the
// failed start while one stands, and the storage setup. `coven_sync_state` is a live query's own: coven runs a query
// that reads it again as a file starts or ends a transfer.
coven::fragment!(
    CurrentSyncStatus complete {
        state: coven::SyncState,
        offline: bool,
        last_synced: Option<i64>,
        effect: String,
        cooling_until: Option<i64>,
        location: Option<coven::StorageConfig>,
        route: Option<coven::ComputerRoute>,
    },
    r#"
    SELECT shown.detail AS state,
           shown.state IN ('offline', 'offline_with_unsent_changes') AS offline,
           shown.last_synced, retry.effect, retry.cooling_until,
           status.location, status.route,
           barriers.*, own.*, failure.*, setup.*
    FROM coven_sync_state AS shown
    JOIN coven_sync_status AS status
    JOIN coven_retry_effect AS retry
    JOIN @crate::sync_status::kept_by::StandingBarriers AS barriers ON 1
    LEFT JOIN @crate::sync_status::fragments::OwnFailure AS own ON 1
    LEFT JOIN @crate::sync_status::fragments::StartFailure AS failure ON 1
    JOIN @crate::sync_status::fragments::StorageSetup AS setup ON 1
"#
);
