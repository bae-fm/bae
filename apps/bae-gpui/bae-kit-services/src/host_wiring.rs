use std::{
    io,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use bae_bridge::{BridgeAppDir, BridgeDiagnostics, BridgeHost};
use bae_gpui_bae_kit::{
    strings::Strings, text, BridgeError, BridgeLibrary, BridgeUnfinishedRemoval, OAuthLinking,
};
use gpui::BackgroundExecutor;

use crate::{ActivityProblemId, AppProblem, LibraryHost, LibrarySessionHandle};

/// What went wrong as bae started that leaves it usable.
#[derive(Default)]
pub struct LaunchProblems {
    pub sign_in_settings: Option<BridgeError>,
}

impl LaunchProblems {
    pub fn sign_in_problem(&self, strings: &Strings) -> Option<AppProblem> {
        Some(AppProblem {
            id: ActivityProblemId::SignInSettings,
            title: text!(strings, Core, "ui.load_error.sign_in_settings.title").into_owned(),
            advice: Some(text!(strings, Core, "ui.load_error.sign_in_settings.line").into_owned()),
            error: self.sign_in_settings.as_ref()?.clone(),
        })
    }
}

pub struct BaeHost {
    oauth: Option<&'static str>,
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
    pub fn new(
        diagnostics: Arc<BridgeDiagnostics>,
        home: io::Result<PathBuf>,
        oauth: Option<&'static str>,
    ) -> Self {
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
        Self { diagnostics, home, host: OnceLock::new(), oauth }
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
                        let mut wiring = HostWiring::new(host);
                        wiring.oauth = register_sign_in(wiring.host.as_ref(), self.oauth);
                        Ok(wiring)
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

pub struct HostWiring<H: LibraryHost> {
    host: Arc<H>,
    oauth: Result<OAuthLinking, BridgeError>,
}

impl<H: LibraryHost> Clone for HostWiring<H> {
    fn clone(&self) -> Self {
        Self { host: self.host.clone(), oauth: self.oauth.clone() }
    }
}

impl<H: LibraryHost> HostWiring<H> {
    pub fn new(host: Arc<H>) -> Self {
        Self { host, oauth: Ok(OAuthLinking::default()) }
    }

    pub fn host(&self) -> Arc<H> {
        self.host.clone()
    }

    pub fn oauth_linking(&self) -> Result<&OAuthLinking, &BridgeError> {
        self.oauth.as_ref()
    }

    pub fn launch_problems(&self) -> LaunchProblems {
        LaunchProblems { sign_in_settings: self.oauth.as_ref().err().cloned() }
    }

    pub async fn discover(&self) -> Result<LibraryDiscovery, BridgeError> {
        if let Some(removal) = self.host().unfinished_removal().await? {
            return Ok(LibraryDiscovery::UnfinishedRemoval(removal));
        }
        let listing = self.host().list_libraries().await?;
        Ok(match listing.libraries.into_iter().next() {
            Some(first) => LibraryDiscovery::First(first),
            None => LibraryDiscovery::Empty,
        })
    }

    pub async fn finish_removals(&self, setup: Arc<H::Setup>) -> Result<(), BridgeError> {
        self.host().finish_removals(setup).await
    }

    pub fn setup(&self) -> Arc<H::Setup> {
        self.host().setup()
    }

    pub fn opening(&self) -> Arc<H::Opening> {
        self.host().opening()
    }

    pub fn closing(&self) -> Arc<<H::Handle as LibrarySessionHandle>::Closing> {
        self.host().closing()
    }
}

#[cfg(feature = "oauth-providers")]
fn register_sign_in(host: &BridgeHost, config: Option<&str>) -> Result<OAuthLinking, BridgeError> {
    let config =
        config.ok_or_else(|| BridgeError::config("The build supplied no sign-in settings"))?;
    let linking = OAuthLinking::parse(config.as_bytes())?;
    host.set_oauth_clients(bae_bridge::BridgeOAuthClients {
        dropbox_app_key: linking.dropbox_app_key.clone(),
        onedrive_client_id: linking.onedrive_client_id.clone(),
    });
    Ok(linking)
}

#[cfg(not(feature = "oauth-providers"))]
fn register_sign_in(
    _host: &BridgeHost,
    _config: Option<&str>,
) -> Result<OAuthLinking, BridgeError> {
    Ok(OAuthLinking::default())
}
