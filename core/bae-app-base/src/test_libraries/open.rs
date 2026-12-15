//! A test library's services, started through the composition root's own
//! step, for the tests of this crate and the crates above it.

use super::TestLibrary;
use crate::{OpenLibrary, ServicesStartError};
use std::sync::Arc;

/// `library`'s services, started through the composition root's own step,
/// with playback on a device that plays nothing and no stored queue restored.
pub async fn start_services(library: &TestLibrary) -> Result<OpenLibrary, ServicesStartError> {
    start_services_on(library, Box::new(bae_playback::audio_output::FailingAudioDevice)).await
}

/// [`start_services`] with playback on `device`.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub async fn start_services_on(
    library: &TestLibrary,
    device: Box<dyn bae_playback::AudioOutputDevice>,
) -> Result<OpenLibrary, ServicesStartError> {
    crate::start_library_services(
        crate::LibraryManager::clone(library.manager()),
        library.transfers().clone(),
        library.store().clone(),
        library.records().clone(),
        library.cover_lists().clone(),
        library.profiles().clone(),
        library.membership().clone(),
        library.sync_status().clone(),
        library.catalogs().clone(),
        library.import_tables().clone(),
        library.import_list().clone(),
        library.closing().clone(),
        library.clock().clone(),
        library.ids().clone(),
        library.files().clone(),
        library.diagnostics().clone(),
        tokio::runtime::Handle::current(),
        library.remote_images().clone(),
        library.tiles().clone(),
        50,
        false,
        Arc::new(bae_playback::WallPlaybackClock::new(library.clock().clone())),
        crate::PlaybackOutput::Device(device),
        bae_cast::renderer::RendererDiscovery::reported(Vec::new()),
        coven::Coven::in_memory(library.manager().library_path().join("device-keychain")),
    )
    .await
}

/// [`super::multi_thread_runtime`] with a fresh library opened and its
/// services started on it. The `TestFolder` owns the library's files, so it
/// must outlive both.
pub fn runtime_with_open_library(
) -> (tokio::runtime::Runtime, OpenLibrary, bae_util::test_files::TestFolder) {
    let runtime = super::multi_thread_runtime();
    let (library, tmp) = super::setup_fresh_library(&runtime);
    let open = runtime.block_on(async move {
        start_services(&library).await.expect("the test library's services start")
    });
    (runtime, open, tmp)
}
