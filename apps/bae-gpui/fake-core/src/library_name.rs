use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::library_name_store::LibraryNameCalls;

use crate::session_read::SessionRead;
use crate::{FakeLibrary, FakeSettings, OwedAnswers};

/// The open library's name, its reads and its renames.
pub struct FakeLibraryName {
    line: OwedAnswers,
    name: Mutex<SessionRead<String>>,
    rename: Result<(), BridgeError>,
    renamed: Arc<Mutex<Option<String>>>,
}

impl FakeLibraryName {
    pub(super) fn new(line: OwedAnswers, library: &FakeLibrary) -> Self {
        let name = library
            .library
            .name
            .clone()
            .ok_or_else(|| BridgeError::internal("The fixture needs a library name"));
        Self {
            line,
            name: Mutex::new(SessionRead::new(name)),
            rename: library.rename.clone(),
            renamed: library.renamed.clone(),
        }
    }

    pub fn subscribe_library_name(&self) -> Arc<PulledValues<String>> {
        self.name.lock().unwrap().subscribe(&self.line, "subscribe_library_name")
    }

    pub async fn library_name(&self) -> Result<String, BridgeError> {
        self.line.call("library_name", "", || self.name.lock().unwrap().get()).await
    }

    /// The library takes `name`, which its name reads and the list of libraries give.
    pub fn publish_library_name(&self, name: Result<String, BridgeError>) {
        if let Ok(name) = &name {
            *self.renamed.lock().unwrap() = Some(name.clone());
        }
        self.name.lock().unwrap().deliver(name);
    }

    /// What the name reads that start from now on answer. The reads already running hear nothing
    /// of it.
    pub fn answer_next_library_name(&self, name: Result<String, BridgeError>) {
        self.name.lock().unwrap().answer_next(name);
    }

    pub async fn rename_library(&self, name: String) -> Result<(), BridgeError> {
        self.line
            .write("rename_library", &name, || {
                self.rename.clone()?;
                self.publish_library_name(Ok(name.clone()));
                Ok(())
            })
            .await
    }
}

impl LibraryNameCalls for FakeSettings {
    fn subscribe_library_name(&self) -> Arc<PulledValues<String>> {
        self.library_name.subscribe_library_name()
    }

    async fn library_name(self: Arc<Self>) -> Result<String, BridgeError> {
        self.library_name.library_name().await
    }
}
