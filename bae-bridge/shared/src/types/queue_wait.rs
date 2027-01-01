//! What holds a transfer queue back, as the Storage Manager and the Activity
//! panel show it.

/// What holds a queue back. Mirrors `QueueWait`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueWait {
    /// The person paused the queue.
    Paused,
    /// The device has no usable network.
    Offline,
    /// The computer that keeps the library does not answer.
    Computer {
        /// The computer's name.
        computer: String,
    },
}

mirror_enum! {
    BridgeQueueWait = bae_transfers::QueueWait,
    from_core: pub fn,
    variants: {
        Paused,
        Offline,
        Computer(computer),
    },
}

/// Localization key for what holds a queue back ("Paused", "Waiting for
/// network"). The UI resolves it against the `Core` table; `Computer` takes
/// the computer's name as its `computer` argument.
#[uniffi::export]
pub fn bridge_queue_wait_key(wait: BridgeQueueWait) -> String {
    match wait {
        BridgeQueueWait::Paused => "core.queue.wait.paused",
        BridgeQueueWait::Offline => "core.queue.wait.offline",
        BridgeQueueWait::Computer { .. } => "core.queue.wait.computer",
    }
    .to_string()
}

/// What keeps the upload queue from sending its waiting files. Mirrors
/// `UploadQueueWait`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeUploadQueueWait {
    /// Nothing sends the queue's files: the person paused uploads, or sync
    /// isn't running.
    Paused,
    /// The device has no usable network.
    Offline,
    /// Files move only on unmetered networks, and this one is metered.
    Metered,
    /// A failed attempt is held until `at_ms`, in milliseconds since the
    /// epoch; the surface words the time.
    Retrying { at_ms: i64 },
}

/// Localization key for what holds the upload queue back ("Paused", "Retrying
/// at {time}"). The UI resolves it against the `Core` table; `Retrying`
/// takes the clock time as its `time` argument.
#[uniffi::export]
pub fn bridge_upload_queue_wait_key(wait: BridgeUploadQueueWait) -> String {
    match wait {
        BridgeUploadQueueWait::Paused => "core.queue.wait.paused",
        BridgeUploadQueueWait::Offline => "core.queue.wait.offline",
        BridgeUploadQueueWait::Metered => "core.queue.wait.metered",
        BridgeUploadQueueWait::Retrying { .. } => "core.queue.wait.retrying",
    }
    .to_string()
}

mirror_enum! {
    crate::BridgeUploadQueueWait = bae_records::UploadQueueWait,
    from_core: pub fn,
    variants: {
        Paused,
        Offline,
        Metered,
        Retrying { at_ms },
    },
}

/// What the downloads of people's data wait for. Mirrors
/// `PersonDownloadWait`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMetadataWait {
    /// The device has no usable network.
    Offline,
    /// MusicBrainz is turning everyone away.
    MusicBrainzBusy,
    /// A source did not answer, and bae asks again at `at_ms`, in
    /// milliseconds since the epoch; the surface words the time.
    Retrying { at_ms: i64 },
}

/// Localization key for what the downloads of people's data wait for
/// ("MusicBrainz is busy", "Retrying at {time}"). The UI resolves it against
/// the `Core` table; `Retrying` takes the clock time as its `time` argument.
#[uniffi::export]
pub fn bridge_metadata_wait_key(wait: BridgeMetadataWait) -> String {
    match wait {
        BridgeMetadataWait::Offline => "core.queue.wait.offline",
        BridgeMetadataWait::MusicBrainzBusy => "core.activity.musicbrainz_busy",
        BridgeMetadataWait::Retrying { .. } => "core.queue.wait.retrying",
    }
    .to_string()
}

mirror_enum! {
    crate::BridgeMetadataWait = bae_records::PersonDownloadWait,
    from_core: pub fn,
    variants: {
        Offline,
        MusicBrainzBusy,
        Retrying { at_ms },
    },
}
