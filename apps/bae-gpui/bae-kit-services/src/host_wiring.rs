use std::{
    io,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use bae_bridge::{BridgeAppDir, BridgeDiagnostics, BridgeHost};
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeLibrary, BridgeUnfinishedRemoval};
use gpui::BackgroundExecutor;

use crate::{LibraryHost, LibrarySessionHandle};

pub struct BaeHost {
    diagnostics: Arc<BridgeDiagnostics>,
    home: Result<String, Arc<io::Error>>,
    host: OnceLock<Result<HostWiring<BridgeHost>, HostStartError>>,
}

#[derive(Clone)]
pub enum HostStartError {
    Directory(BridgeError),
    Host(BridgeError),
    Home(Arc<io::Error>),
}

impl BaeHost {
    pub fn new(diagnostics: Arc<BridgeDiagnostics>, home: io::Result<PathBuf>) -> Self {
        let home = home
            .and_then(|home| {
                home.into_os_string().into_string().map_err(|path| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("The home directory path {path:?} has invalid Unicode"),
                    )
                })
            })
            .map_err(Arc::new);
        Self { diagnostics, home, host: OnceLock::new() }
    }

    pub async fn start(
        self: Arc<Self>,
        background: &BackgroundExecutor,
    ) -> Result<HostWiring<BridgeHost>, HostStartError> {
        background
            .spawn(async move {
                self.host
                    .get_or_init(|| {
                        let home = self.home.clone().map_err(HostStartError::Home)?;
                        let directory =
                            BridgeAppDir::new(home).map_err(HostStartError::Directory)?;
                        let host = BridgeHost::new(self.diagnostics.clone(), directory)
                            .map_err(HostStartError::Host)?;
                        Ok(HostWiring::new(host))
                    })
                    .clone()
            })
            .await
    }
}

pub enum LibraryDiscovery {
    Empty,
    First(BridgeLibrary),
    UnfinishedRemoval(BridgeUnfinishedRemoval),
}

pub struct HostWiring<H: LibraryHost>(Arc<H>);

impl<H: LibraryHost> Clone for HostWiring<H> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<H: LibraryHost> HostWiring<H> {
    pub fn new(host: Arc<H>) -> Self {
        Self(host)
    }

    pub fn host(&self) -> Arc<H> {
        self.0.clone()
    }

    pub async fn discover(&self) -> Result<LibraryDiscovery, BridgeError> {
        if let Some(removal) = self.host().unfinished_removal().await? {
            return Ok(LibraryDiscovery::UnfinishedRemoval(removal));
        }
        let listing = self.host().list_libraries().await?;
        if !listing.has_libraries {
            return Ok(LibraryDiscovery::Empty);
        }
        listing.libraries.into_iter().next().map(LibraryDiscovery::First).ok_or_else(|| {
            BridgeError::diagnostic(
                BridgeErrorCategory::Internal,
                "The device reports libraries without a first entry",
            )
        })
    }

    pub async fn finish_removals(&self) -> Result<(), BridgeError> {
        self.host().finish_removals().await
    }

    pub fn opening(&self) -> Arc<H::Opening> {
        self.host().opening()
    }

    pub fn closing(&self) -> Arc<<H::Handle as LibrarySessionHandle>::Closing> {
        self.host().closing()
    }
}
