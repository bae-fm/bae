//! The profile a debug build's dev reset recreates its library from: the
//! library's name, its creator's name, the S3 storage it connects to, the Discogs token, and the
//! two metadata preferences. The file holds credentials, so it is read only
//! when no one but its owner can read or write it, and no error repeats its
//! contents.

use bae_sync_status::S3ConfigData;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// A dev library's profile, read from its TOML file.
pub struct DevResetProfile {
    pub library_name: bae_store::EnteredName,
    /// The name of the person the library's first profile is made for.
    pub creator_name: bae_store::EnteredName,
    /// The storage setup the library connects to, with the profile coven
    /// picks from the endpoint, as the storage setup form's default does.
    pub s3: S3ConfigData,
    pub discogs_token: String,
    pub identify_automatically: bool,
    pub import_when_identified: bool,
}

/// Why a profile couldn't be read. None of these carries a value from the
/// file, since any of them could be a credential.
#[derive(Debug, thiserror::Error)]
pub enum DevResetProfileError {
    #[error("read dev profile {path}: {error}")]
    Read {
        path: PathBuf,
        #[source]
        error: std::io::Error,
    },
    /// Anyone but the owner can read or write the file.
    #[error("dev profile {path} has mode {mode:o}; it must be 600")]
    Exposed { path: PathBuf, mode: u32 },
    /// The TOML is malformed or doesn't have the profile's fields.
    #[error(
        "dev profile {path}: {message}{}",
        .line.map(|line| format!(" (line {line})")).unwrap_or_default()
    )]
    Malformed {
        path: PathBuf,
        /// Where toml found the problem, when it points at a place.
        line: Option<usize>,
        message: String,
    },
    #[error("dev profile {path}: {field} is empty")]
    Empty { path: PathBuf, field: &'static str },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileFile {
    library_name: String,
    creator_name: String,
    identify_automatically: bool,
    import_when_identified: bool,
    s3: S3Section,
    discogs: DiscogsSection,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct S3Section {
    endpoint: String,
    region: String,
    bucket: String,
    access_key_id: String,
    secret_access_key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiscogsSection {
    token: String,
}

impl DevResetProfile {
    /// Read the profile at `path`, which must be mode 600.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: the dev profile in bae's own directory, which coven does not own"
    )]
    pub fn read(path: &Path) -> Result<Self, DevResetProfileError> {
        let read_error = |error| DevResetProfileError::Read { path: path.to_path_buf(), error };
        let mode = std::fs::metadata(path).map_err(read_error)?.permissions();
        let mode = unix_mode(&mode);
        if mode != 0o600 {
            return Err(DevResetProfileError::Exposed { path: path.to_path_buf(), mode });
        }
        let text = std::fs::read_to_string(path).map_err(read_error)?;
        Self::parse(path, &text)
    }

    fn parse(path: &Path, text: &str) -> Result<Self, DevResetProfileError> {
        // toml's own message quotes the offending source line, which may be a
        // credential's, so only its description and line number are kept.
        let file: ProfileFile =
            toml::from_str(text).map_err(|error| DevResetProfileError::Malformed {
                path: path.to_path_buf(),
                line: error.span().map(|span| text[..span.start].matches('\n').count() + 1),
                message: error.message().to_string(),
            })?;
        let required = |field: &'static str, value: String| {
            if value.trim().is_empty() {
                Err(DevResetProfileError::Empty { path: path.to_path_buf(), field })
            } else {
                Ok(value)
            }
        };
        // The refusal carries nothing beyond the field being empty.
        let library_name =
            bae_store::EnteredName::parse(&file.library_name).map_err(|bae_store::BlankName| {
                DevResetProfileError::Empty { path: path.to_path_buf(), field: "library_name" }
            })?;
        let creator_name =
            bae_store::EnteredName::parse(&file.creator_name).map_err(|bae_store::BlankName| {
                DevResetProfileError::Empty { path: path.to_path_buf(), field: "creator_name" }
            })?;
        Ok(Self {
            library_name,
            creator_name,
            s3: S3ConfigData {
                bucket: required("s3.bucket", file.s3.bucket)?,
                region: required("s3.region", file.s3.region)?,
                endpoint: Some(required("s3.endpoint", file.s3.endpoint)?),
                access_key: required("s3.access_key_id", file.s3.access_key_id)?,
                secret_key: required("s3.secret_access_key", file.s3.secret_access_key)?,
                profile: None,
            },
            discogs_token: required("discogs.token", file.discogs.token)?,
            identify_automatically: file.identify_automatically,
            import_when_identified: file.import_when_identified,
        })
    }
}

fn unix_mode(permissions: &std::fs::Permissions) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    permissions.mode() & 0o777
}

#[cfg(test)]
#[path = "dev_reset_tests.rs"]
mod tests;
