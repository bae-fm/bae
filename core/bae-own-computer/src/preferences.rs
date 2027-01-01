//! How the computer that keeps a library serves it: the person's choices,
//! which belong to this computer and never sync.
//!
//! They are in a file of bae's own beside the library and not in the library's
//! database: a reset and a restore in place replace the database, and with
//! defaults in their place the codes and the devices that know the external
//! address would lose the computer.

use std::path::PathBuf;

use bae_diagnostics::{error_kind, Diagnostics, ErrorFields, TypedError};
use bae_networks::ChosenNetwork;
use serde::{Deserialize, Serialize};

/// The port devices connect to until the person chooses another.
pub const DEFAULT_PORT: u16 = 4610;

/// The networks devices connect on: one, by its interface, or every one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServedNetwork {
    Every,
    Interface(String),
}

impl ServedNetwork {
    pub(crate) fn chosen(&self) -> ChosenNetwork {
        match self {
            Self::Every => ChosenNetwork::Every,
            Self::Interface(interface) => ChosenNetwork::Interface(interface.clone()),
        }
    }
}

/// How this computer serves the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Stored", into = "Stored")]
pub struct ServingPreferences {
    pub network: ServedNetwork,
    /// The port bae listens on, never 0.
    pub port: u16,
    /// Where devices reach this computer from away: a host name or an IP
    /// address, with a port where it isn't `port`.
    pub external: Option<coven::ServingAddress>,
    /// Whether devices also reach this computer through bae's relay. A build
    /// that has no relay keeps the choice and serves without one.
    pub relay: bool,
}

impl Default for ServingPreferences {
    fn default() -> Self {
        Self { network: ServedNetwork::Every, port: DEFAULT_PORT, external: None, relay: false }
    }
}

/// The preferences as the file has them.
#[derive(Serialize, Deserialize)]
struct Stored {
    network: ServedNetwork,
    port: std::num::NonZeroU16,
    external: Option<String>,
    relay: bool,
}

impl TryFrom<Stored> for ServingPreferences {
    type Error = coven::InvalidAddress;

    fn try_from(stored: Stored) -> Result<Self, coven::InvalidAddress> {
        let Stored { network, port, external, relay } = stored;
        let external = external.map(|text| text.parse()).transpose()?;
        Ok(Self { network, port: port.get(), external, relay })
    }
}

impl From<ServingPreferences> for Stored {
    fn from(preferences: ServingPreferences) -> Self {
        let ServingPreferences { network, port, external, relay } = preferences;
        let port = std::num::NonZeroU16::new(port).expect("no setter takes port 0");
        Self { network, port, external: external.map(|address| address.to_string()), relay }
    }
}

/// Why the serving preferences were not read or changed.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ServingPreferencesError {
    /// The text is no address of a computer.
    #[error(transparent)]
    NotAnAddress(#[from] coven::InvalidAddress),
    /// No program listens on port 0.
    #[error("port 0 is no port that devices can connect to")]
    NoPort,
    #[error("{}: {error}", path.display())]
    File { path: PathBuf, error: std::sync::Arc<std::io::Error> },
    #[error(transparent)]
    NotSaved(std::sync::Arc<coven::FileError>),
    #[error("{} has no preferences bae can read: {error}", path.display())]
    Unreadable { path: PathBuf, error: std::sync::Arc<serde_json::Error> },
    /// The thread that reads and writes the file failed.
    #[error("the serving preferences were not read or written: {0}")]
    Unfinished(String),
}

impl TypedError for ServingPreferencesError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            ServingPreferencesError {
                NotAnAddress,
                NoPort,
                File,
                NotSaved,
                Unreadable,
                Unfinished
            }
        ));
        match self {
            Self::File { error, .. } => error.record(fields),
            Self::NotSaved(error) => fields.cause(error.as_ref()),
            Self::NotAnAddress(_)
            | Self::NoPort
            | Self::Unreadable { .. }
            | Self::Unfinished(_) => {}
        }
    }
}

impl ServingPreferencesError {
    /// The class the person is shown: a full disk, a file that can't be read or
    /// written, which is a configuration to fix, and work that never finished is bae's fault.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        let category = match self {
            Self::NotAnAddress(_)
            | Self::NoPort
            | Self::File { .. }
            | Self::NotSaved(_)
            | Self::Unreadable { .. } => C::Config,
            Self::Unfinished(_) => C::Internal,
        };
        category.unless_full_disk(&ErrorFields::of(self))
    }
}

/// The file the preferences are in. This computer has it from before it comes
/// to keep the library, so a computer that keeps one without it lost it.
#[derive(Clone)]
pub(crate) struct PreferencesFile {
    path: PathBuf,
    diagnostics: Diagnostics,
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: bae's own file beside the library, which coven does not own"
)]
impl PreferencesFile {
    pub(crate) fn new(path: PathBuf, diagnostics: Diagnostics) -> Self {
        Self { path, diagnostics }
    }

    pub(crate) async fn read(&self) -> Result<ServingPreferences, ServingPreferencesError> {
        self.work("read the serving preferences", |path| {
            let bytes = std::fs::read(&path).map_err(|error| file_error(&path, error))?;
            serde_json::from_slice(&bytes)
                .map_err(|error| ServingPreferencesError::Unreadable { path, error: error.into() })
        })
        .await
    }

    pub(crate) async fn write(
        &self,
        preferences: ServingPreferences,
    ) -> Result<(), ServingPreferencesError> {
        self.work("write the serving preferences", move |path| {
            let json = serde_json::to_vec_pretty(&preferences)
                .expect("the preferences are text, a number, a flag and an enum");
            if let Some(directory) = path.parent() {
                std::fs::create_dir_all(directory).map_err(|error| file_error(&path, error))?;
            }
            coven::write_atomic(&path, &json)
                .map_err(|error| ServingPreferencesError::NotSaved(error.into()))
        })
        .await
    }

    /// The preferences to change: the file's, or the defaults when the file is
    /// gone or what it had can't be made out, so that no read would bring it
    /// back. A file that can't be read now is a failure.
    pub(crate) async fn read_unless_lost(
        &self,
    ) -> Result<ServingPreferences, ServingPreferencesError> {
        match self.read().await {
            Err(ServingPreferencesError::Unreadable { .. }) => Ok(ServingPreferences::default()),
            Err(ServingPreferencesError::File { error, .. })
                if error.kind() == std::io::ErrorKind::NotFound =>
            {
                Ok(ServingPreferences::default())
            }
            read => read,
        }
    }

    /// Write the defaults where there is no file yet. Returns whether it did.
    pub(crate) async fn write_first(&self) -> Result<bool, ServingPreferencesError> {
        match self.read().await {
            Ok(_) => Ok(false),
            Err(ServingPreferencesError::File { error, .. })
                if error.kind() == std::io::ErrorKind::NotFound =>
            {
                self.write(ServingPreferences::default()).await?;
                Ok(true)
            }
            Err(error) => Err(error),
        }
    }

    /// Delete the file [`Self::write_first`] wrote for a setup that failed.
    pub(crate) async fn delete(&self) -> Result<(), ServingPreferencesError> {
        self.work("delete the serving preferences", |path| {
            std::fs::remove_file(&path).map_err(|error| file_error(&path, error))
        })
        .await
    }

    async fn work<T: Send + 'static>(
        &self,
        operation: &'static str,
        work: impl FnOnce(PathBuf) -> Result<T, ServingPreferencesError> + Send + 'static,
    ) -> Result<T, ServingPreferencesError> {
        let path = self.path.clone();
        self.diagnostics
            .blocking(operation, move || work(path))
            .await
            .map_err(|failed| ServingPreferencesError::Unfinished(failed.to_string()))?
    }
}

fn file_error(path: &std::path::Path, error: std::io::Error) -> ServingPreferencesError {
    ServingPreferencesError::File { path: path.to_owned(), error: error.into() }
}

#[cfg(test)]
#[path = "preferences_tests.rs"]
mod tests;
