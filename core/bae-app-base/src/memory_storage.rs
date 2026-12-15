//! Which of a host's libraries keep their storage in coven's in-memory
//! storage, in the builds that have it. The phones' build on a desktop host
//! (`bae_phone`) keeps every library's there. The Mac's debug build keeps
//! there each library a test opens on a fixture that asks for storage, and
//! every library of a second device a test makes.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

const KEPT_LOCK: &str = "libraries kept in memory lock";

/// The libraries of one host that keep their storage in memory.
pub struct MemoryStorage {
    /// The in-memory storage at each location, which every host built over
    /// the same diagnostics reaches.
    locations: Arc<coven::MemoryLocations>,
    libraries: Libraries,
}

enum Libraries {
    Every,
    /// The libraries whose fixtures asked for storage.
    Fixtures(Mutex<HashSet<coven::StoreId>>),
}

impl MemoryStorage {
    /// What this build's own host keeps in memory, over `locations`.
    pub fn of_build(locations: Arc<coven::MemoryLocations>) -> Self {
        let libraries =
            if cfg!(bae_phone) { Libraries::Every } else { Libraries::Fixtures(Mutex::default()) };
        Self { locations, libraries }
    }

    /// Every library's storage, over `locations`.
    pub fn of_every_library(locations: Arc<coven::MemoryLocations>) -> Self {
        Self { locations, libraries: Libraries::Every }
    }

    /// Keep `store`'s storage in memory from now on, and connect `builder`,
    /// `store`'s, to it.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    pub(crate) fn keep(
        &self,
        builder: coven::CovenBuilder,
        store: coven::StoreId,
    ) -> coven::CovenBuilder {
        if let Libraries::Fixtures(stores) = &self.libraries {
            stores.lock().expect(KEPT_LOCK).insert(store);
        }
        self.connect(builder, Some(store))
    }

    /// `builder`, connecting to the in-memory storage when it is kept there:
    /// `store` names the library the builder is for, or is `None` for a
    /// library new to the host.
    pub fn connect(
        &self,
        builder: coven::CovenBuilder,
        store: Option<coven::StoreId>,
    ) -> coven::CovenBuilder {
        let kept = match &self.libraries {
            Libraries::Every => true,
            Libraries::Fixtures(stores) => {
                store.is_some_and(|store| stores.lock().expect(KEPT_LOCK).contains(&store))
            }
        };
        if kept {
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
