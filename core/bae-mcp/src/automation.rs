//! The MCP server's tools: each tool's inputs and answers, and what each calls.

use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::MetadataRef;
use bae_catalogs::remote_image::{CoverService, RemoteCover};
use bae_catalogs::search::MetadataResult;
use bae_catalogs::SearchQuery;
use bae_identify::release_group::ReleaseGroup;
use bae_identify::PressingLink;
use bae_import::triage::InvalidRow;
use bae_import::{
    CandidateEditField, CandidateImportStatus, CandidateKey, CandidateRuntimeSnapshot,
    CoverSelection, GroupedSearchResults, ImportError, ImportInFlight, ImportPhase, ImportStep,
    PrepareStep, TrackUserEdit,
};
use bae_preferences::McpConfig;
use bae_records::ImageRef;
use bae_records::LibraryStatus;
use bae_types::audio_format::AudioFormat;
use bae_types::mediums::{TrackPosition, TrackSide};
use bae_types::release_storage::ReleaseStorageAction;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

mod calls;
mod convert;
mod tool;
mod types;

use convert::*;
pub use tool::AutomationTool;
pub use types::AutomationError;
pub(crate) use types::*;

#[derive(Clone)]
pub struct Automation {
    /// The store the tools' reads run on.
    store: bae_store::Store,
    /// bae's own directory for the library.
    library_path: PathBuf,
    import: bae_import::ImportServiceHandle,
    release_editor: bae_import::ReleaseEditor,
    transfers: bae_transfers::Transfers,
}
