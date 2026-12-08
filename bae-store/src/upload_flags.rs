//! The two settings of coven's upload queue that a read shows by themselves.

use crate::{DbError, Store};

impl Store {
    /// Whether the person paused uploads, live, whether or not anything is
    /// queued.
    pub fn subscribe_uploads_paused(&self) -> coven::LiveQuery<bool, DbError> {
        self.subscribe_row(UploadsPausedParams {}).process(|row| Ok(row.paused))
    }

    /// Whether files move only on unmetered networks, live.
    pub fn subscribe_unmetered_only(&self) -> coven::LiveQuery<bool, DbError> {
        self.subscribe_row(UnmeteredOnlyParams {}).process(|row| Ok(row.unmetered_only))
    }
}

// Whether the person paused uploads, whether or not anything is queued.
coven::read!(
    UploadsPaused { paused: bool },
    r#"
    SELECT pause.paused AS paused
    FROM coven_upload_pause AS pause
"#
);

// Whether files move only on unmetered networks.
coven::read!(
    UnmeteredOnly { unmetered_only: bool },
    r#"
    SELECT network.unmetered_only AS unmetered_only
    FROM coven_network AS network
"#
);
