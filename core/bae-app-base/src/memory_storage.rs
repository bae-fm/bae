//! Whether a host's libraries keep their storage in coven's in-memory
//! storage, in the builds that have it. The phones' build on a desktop host
//! (`bae_phone`) keeps every library's there, and the other builds keep none
//! there.

use std::sync::Arc;

/// A host whose libraries keep their storage in memory, or do not.
pub struct MemoryStorage {
    /// The in-memory storage at each location, which every host built over
    /// the same diagnostics reaches.
    locations: Arc<coven::MemoryLocations>,
    kept: bool,
}

impl MemoryStorage {
    /// What this build's own host keeps in memory, over `locations`.
    pub fn of_build(locations: Arc<coven::MemoryLocations>) -> Self {
        Self { locations, kept: cfg!(bae_phone) }
    }

    /// `builder`, connecting to the in-memory storage when this host keeps
    /// its libraries' storage there.
    pub fn connect(&self, builder: coven::CovenBuilder) -> coven::CovenBuilder {
        if self.kept {
            builder.storage_connector(self.locations.clone())
        } else {
            builder
        }
    }

    /// The storage at each location.
    pub fn locations(&self) -> &coven::MemoryLocations {
        &self.locations
    }
}
