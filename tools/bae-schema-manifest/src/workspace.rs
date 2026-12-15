//! Where the workspace's crates are: the root `Cargo.toml` names the workspace,
//! and its `[workspace.dependencies]` table gives each crate that another
//! crate uses the `path` of its folder.

use crate::ManifestError;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The folder of each workspace crate that the root `Cargo.toml` declares, as
/// a path from the workspace's root.
#[derive(Debug, PartialEq, Eq)]
pub struct CrateFolders(BTreeMap<String, PathBuf>);

#[derive(Deserialize)]
struct RootFile {
    workspace: WorkspaceTable,
}

#[derive(Deserialize)]
struct WorkspaceTable {
    #[serde(default)]
    dependencies: BTreeMap<String, toml::Value>,
}

impl CrateFolders {
    /// The folders that the root `Cargo.toml`'s text gives.
    pub fn from_root_manifest(text: &str) -> Result<Self, ManifestError> {
        let root: RootFile = crate::parse("Cargo.toml", text)?;
        let folders = root
            .workspace
            .dependencies
            .into_iter()
            .filter_map(|(name, dependency)| {
                // A version string, or a table that has a `path` for a crate of
                // the workspace.
                let path = dependency.get("path")?.as_str()?;
                Some((name, PathBuf::from(path)))
            })
            .collect();
        Ok(Self(folders))
    }

    /// The folder of the crate `name`, from the workspace's root.
    pub fn of(&self, name: &str) -> Result<&Path, ManifestError> {
        self.0.get(name).map(PathBuf::as_path).ok_or_else(|| {
            ManifestError(format!(
                "Cargo.toml's [workspace.dependencies] gives no path for the crate {name}"
            ))
        })
    }
}

/// The workspace's root: the nearest folder above `crate_folder` whose
/// `Cargo.toml` has a `[workspace]` table, as cargo finds it. `read` gives the
/// text of the file at a path, none when there is no such file, and an error
/// when the file cannot be read.
pub fn workspace_root(
    crate_folder: &Path,
    read: &dyn Fn(&Path) -> Result<Option<String>, ManifestError>,
) -> Result<PathBuf, ManifestError> {
    for folder in crate_folder.ancestors().skip(1) {
        let Some(text) = read(&folder.join("Cargo.toml"))? else { continue };
        let table: toml::Table = toml::from_str(&text).map_err(|error| {
            ManifestError(format!("{}: {error}", folder.join("Cargo.toml").display()))
        })?;
        if table.contains_key("workspace") {
            return Ok(folder.to_path_buf());
        }
    }
    Err(ManifestError(format!(
        "no folder above {} has a Cargo.toml with a [workspace] table",
        crate_folder.display()
    )))
}

#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;
