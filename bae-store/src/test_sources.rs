//! The clock and ids a test builds a library on.

use crate::Store;
use coven::{ClockRef, FileBudget, IdSourceRef};
use std::sync::Arc;

/// The clock, the ids it times and the budget of open files that one test
/// library runs on, made once as the app's composition makes them for a
/// process. `store` builds the library's store from them, and the store
/// carries them; its services open on the store's, and `installation` makes
/// its installation with the same budget, so a test cannot give them
/// different ones.
#[derive(Clone)]
pub struct TestSources {
    clock: ClockRef,
    ids: IdSourceRef,
    files: FileBudget,
}

impl TestSources {
    /// The real clock and the app's time-ordered ids it times.
    pub fn system() -> Self {
        Self::on(&(Arc::new(coven::SystemClock) as ClockRef))
    }

    /// `clock` and the app's time-ordered ids it times.
    pub fn on(clock: &ClockRef) -> Self {
        Self::on_budget(clock, FileBudget::for_test())
    }

    /// [`Self::on`], opening files within `files`, a budget a test sizes and
    /// watches.
    pub fn on_budget(clock: &ClockRef, files: FileBudget) -> Self {
        let ids = Arc::new(bae_util::time_ordered_ids::TimeOrderedIds::new(clock.clone()));
        Self { clock: clock.clone(), ids, files }
    }

    /// Makes an installation for a test, with its stores under `app_dir`, its
    /// bugs going to the store's test sink, and these sources' budget of open
    /// files.
    pub fn installation(&self, app_dir: std::path::PathBuf) -> coven::Coven {
        coven::Coven::in_memory_sharing(
            app_dir,
            coven::task::HeardBugs::shared(),
            self.files.clone(),
        )
    }

    /// [`Self::installation`] over the device keychain saved at `keychain`: the
    /// same device again, which opens the stores it had.
    pub(crate) fn installation_over_saved_keychain(
        &self,
        app_dir: std::path::PathBuf,
        keychain: &std::path::Path,
    ) -> coven::Coven {
        coven::Coven::in_memory_with_saved_keychain_sharing(
            app_dir,
            keychain,
            coven::task::HeardBugs::shared(),
            self.files.clone(),
        )
        .expect("load the blank store's keychain")
    }

    /// A builder over `installation` on these sources.
    pub fn builder(&self, installation: &coven::Coven) -> coven::CovenBuilder {
        crate::store_builder(installation, self.clock.clone(), self.ids.clone())
    }

    /// The store over `handle`, which a builder from these sources made. A
    /// bug one of its calls carries back fails the test as the store drops.
    pub fn store(&self, handle: coven::CovenHandle) -> Store {
        Store::new_on(handle, self.clone(), coven::task::HeardBugs::shared())
    }

    /// The clock.
    pub fn clock(&self) -> &ClockRef {
        &self.clock
    }

    /// The ids.
    pub fn ids(&self) -> &IdSourceRef {
        &self.ids
    }

    /// The budget of open files, which the library's holders open the
    /// person's files within.
    pub fn files(&self) -> &FileBudget {
        &self.files
    }
}
