//! A library release editor's save as a screen follows it: the save can wait
//! on a MusicBrainz that turns everyone away while it looks up the people it
//! creates, and the person can stop it then, before it writes anything.

use tokio_util::sync::CancellationToken;

/// The id of one save of a release editor that a screen shows: the key of the
/// row that says the save waits on a busy MusicBrainz. Each save gets a new
/// one as it starts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReleaseSaveId(String);

impl ReleaseSaveId {
    /// A new id from `ids`, which no other save has.
    pub fn new(ids: &dyn coven::IdSource) -> Self {
        Self(ids.new_id().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where one save that a screen shows says that it waits on a busy
/// MusicBrainz, and how the person stops it while it looks people up.
#[derive(Clone)]
pub struct ReleaseSaveWait {
    id: ReleaseSaveId,
    stop: CancellationToken,
}

impl ReleaseSaveWait {
    /// The wait of the save `id` names, which [`Self::stop`] stops.
    pub fn new(id: ReleaseSaveId) -> Self {
        Self { id, stop: CancellationToken::new() }
    }

    /// The save whose row the screen reads.
    pub fn id(&self) -> &ReleaseSaveId {
        &self.id
    }

    /// Stop the save, which then writes nothing. A save that has begun to
    /// write goes on to its end.
    pub fn stop(&self) {
        self.stop.cancel();
    }

    /// Returns once the save is stopped.
    pub async fn stopped(&self) {
        self.stop.cancelled().await;
    }
}
