//! What holds a transfer queue back, as the Storage Manager and the Activity
//! panel show it.

/// What holds a queue back. Mirrors `QueueWait`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueWait {
    /// The person paused the queue.
    Paused,
    /// The device has no usable network.
    Offline,
}

mirror_enum! {
    BridgeQueueWait = bae_transfers::QueueWait,
    from_core: pub fn,
    variants: {
        Paused,
        Offline,
    },
}

/// Localization key for what holds a queue back ("Paused", "Waiting for
/// network"). The UI resolves it against the `Core` table.
#[uniffi::export]
pub fn bridge_queue_wait_key(wait: BridgeQueueWait) -> String {
    match wait {
        BridgeQueueWait::Paused => "core.queue.wait.paused",
        BridgeQueueWait::Offline => "core.queue.wait.offline",
    }
    .to_string()
}

/// What keeps the upload queue from sending its waiting files. Mirrors
/// `UploadQueueWait`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeUploadQueueWait {
    /// Nothing sends the queue's files: the person paused uploads, or sync
    /// isn't running. The queue offers Resume only while the person paused
    /// it.
    Paused { by: BridgePausedBy },
    /// The device has no usable network.
    Offline,
    /// Files move only on unmetered networks, and this one is metered.
    Metered,
    /// A failed attempt is held until `at_ms`, in milliseconds since the
    /// epoch; the surface words the time.
    Retrying { at_ms: i64 },
}

/// Who holds a paused upload queue. Mirrors `PausedBy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePausedBy {
    Person,
    SyncStopped,
}

/// Localization key for what holds the upload queue back ("Paused", "Retrying
/// at {time}"). The UI resolves it against the `Core` table; `Retrying`
/// takes the clock time as its `time` argument.
#[uniffi::export]
pub fn bridge_upload_queue_wait_key(wait: BridgeUploadQueueWait) -> String {
    match wait {
        BridgeUploadQueueWait::Paused { .. } => "core.queue.wait.paused",
        BridgeUploadQueueWait::Offline => "core.queue.wait.offline",
        BridgeUploadQueueWait::Metered => "core.queue.wait.metered",
        BridgeUploadQueueWait::Retrying { .. } => "core.queue.wait.retrying",
    }
    .to_string()
}

mirror_enum! {
    crate::BridgePausedBy = bae_records::PausedBy,
    from_core: pub fn,
    variants: {
        Person,
        SyncStopped,
    },
}

mirror_enum! {
    crate::BridgeUploadQueueWait = bae_records::UploadQueueWait,
    from_core: pub fn,
    variants: {
        Paused { by: (crate::BridgePausedBy) },
        Offline,
        Metered,
        Retrying { at_ms },
    },
}
