//! The library's migration as a build script reads it: the SQL of every
//! crate's parts in crate order, and the SQL functions and collations that
//! SQL names. A build that checks SQL against the schema applies it to a
//! database of its own, which has none of bae's crates linked.

use crate::{parse, CrateFile, CrateFolders, LibraryFile, ManifestError};
use std::path::{Path, PathBuf};

/// A SQL function a crate's `schema.toml` declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredFunction {
    /// The name SQL calls it by.
    pub name: String,
    /// How many arguments it takes.
    pub arguments: u8,
}

/// One part of a crate's `schema.toml` as the migration runs it: which of the
/// migration's SQL texts, functions and collations this device uses for the part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationPart {
    /// The crate that declares the part.
    pub crate_name: String,
    /// The part's place in its crate, counting from 1.
    pub number: usize,
    /// The indexes in `Migration::sql` of the part's SQL texts.
    pub sql: std::ops::Range<usize>,
    /// The indexes in `Migration::host_tables` of the part's host tables.
    pub host_tables: std::ops::Range<usize>,
    /// The indexes in `Migration::functions` of the part's functions.
    pub functions: Vec<usize>,
    /// The indexes in `Migration::collations` of the part's collations.
    pub collations: Vec<usize>,
}

/// A test part of a crate's `schema.toml`: SQL that a test library runs after
/// the schema, and that no library's migration holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationTestPart {
    /// The crate that declares the test part.
    pub crate_name: String,
    /// The static the part is declared as.
    pub static_name: String,
    /// The SQL files' texts, in the order they run.
    pub sql: Vec<String>,
}

/// The library's migration for one kind of device.
#[derive(Debug, PartialEq, Eq)]
pub struct Migration {
    /// The SQL files' texts, in the order they run.
    pub sql: Vec<String>,
    /// The SQL functions the crates declare that this device has.
    pub functions: Vec<DeclaredFunction>,
    /// The names of the collations the crates declare.
    pub collations: Vec<String>,
    /// The texts that declare the crates' host tables, in crate order: tables
    /// whose rows the process keeps in memory, which the migration doesn't
    /// make.
    pub host_tables: Vec<String>,
    /// Every file the migration was read from, relative to the workspace.
    pub files: Vec<PathBuf>,
    /// The crates' parts in the order they run.
    pub parts: Vec<MigrationPart>,
    /// The crates' test parts, whose files `files` lists too.
    pub test_parts: Vec<MigrationTestPart>,
}

/// Which crates' parts make the library's migration.
#[derive(Debug, PartialEq, Eq)]
pub struct Members {
    /// Where the workspace keeps each crate.
    pub folders: CrateFolders,
    /// Every crate of the migration, in order.
    pub crates: Vec<String>,
    /// The crates a phone's library leaves out.
    pub desktop_only: Vec<String>,
    /// The crates outside the migration that only a desktop's library has to
    /// serve.
    pub desktop_readers: Vec<String>,
}

impl Members {
    /// Whether the migration lists a part of `crate_name`, so that a library
    /// creates the crate's views.
    pub fn lists(&self, crate_name: &str) -> bool {
        self.crates.iter().any(|name| name == crate_name)
    }

    /// Whether `crate_name` belongs to the migration of a phone's library, or
    /// is no member and so is built for every device, unless the list names
    /// it a reader that only a desktop's library has to serve.
    pub fn on_phone(&self, crate_name: &str) -> bool {
        !self.desktop_only.iter().chain(&self.desktop_readers).any(|name| name == crate_name)
    }
}

/// How the migration's files are read: the text of the file at a path
/// relative to the workspace's root.
pub(crate) type Reader<'a> = &'a dyn Fn(&Path) -> Result<String, ManifestError>;

/// The workspace's manifest, whose `[workspace.dependencies]` table places
/// every crate that another crate uses.
const ROOT_MANIFEST: &str = "Cargo.toml";

/// The members of the library's migration, from bae-app-base's `schema.toml`,
/// which the root `Cargo.toml` places.
pub fn members(reader: Reader<'_>) -> Result<Members, ManifestError> {
    let folders = CrateFolders::from_root_manifest(&reader(Path::new(ROOT_MANIFEST))?)?;
    let file = folders.of("bae-app-base")?.join("schema.toml");
    let manifest: LibraryFile = parse(&file.to_string_lossy(), &reader(&file)?)?;
    Ok(Members {
        folders,
        crates: manifest.crates,
        desktop_only: manifest.desktop_only,
        desktop_readers: manifest.desktop_readers,
    })
}

/// The migration of a desktop's library when `desktop` holds, and of a
/// phone's otherwise. A function the crate marks desktop-only exists only on
/// a desktop.
pub fn migration(reader: Reader<'_>, desktop: bool) -> Result<Migration, ManifestError> {
    let members = members(reader)?;
    let mut migration = Migration {
        sql: Vec::new(),
        functions: Vec::new(),
        collations: Vec::new(),
        host_tables: Vec::new(),
        files: vec![
            PathBuf::from(ROOT_MANIFEST),
            members.folders.of("bae-app-base")?.join("schema.toml"),
        ],
        parts: Vec::new(),
        test_parts: Vec::new(),
    };
    // bae-store comes first in the list: it declares the functions every
    // crate's SQL calls and holds no table, only a view.
    let crates = members
        .crates
        .iter()
        .filter(|name| desktop || members.on_phone(name))
        .cloned()
        .collect::<Vec<_>>();
    let mut manifests = Vec::new();
    for name in &crates {
        let toml_path = members.folders.of(name)?.join("schema.toml");
        let text = reader(&toml_path)?;
        let manifest: CrateFile = parse(&toml_path.to_string_lossy(), &text)?;
        migration.files.push(toml_path);
        manifests.push((name, manifest));
    }
    let statics = StaticIndexes::register(&manifests, desktop, &mut migration)?;
    for (name, manifest) in &manifests {
        for (index, part) in manifest.parts.iter().enumerate() {
            let first = migration.sql.len();
            for file in &part.sql {
                let path = members.folders.of(name)?.join(file);
                migration.sql.push(reader(&path)?);
                migration.files.push(path);
            }
            let first_host_table = migration.host_tables.len();
            for file in &part.host_tables {
                let path = members.folders.of(name)?.join(file);
                migration.host_tables.push(reader(&path)?);
                migration.files.push(path);
            }
            migration.parts.push(MigrationPart {
                crate_name: (*name).clone(),
                number: index + 1,
                sql: first..migration.sql.len(),
                host_tables: first_host_table..migration.host_tables.len(),
                functions: statics.functions(&part.functions)?,
                collations: statics.collations(&part.collations)?,
            });
        }
        for test_part in &manifest.test_parts {
            let mut sql = Vec::new();
            for file in &test_part.sql {
                let path = members.folders.of(name)?.join(file);
                sql.push(reader(&path)?);
                migration.files.push(path);
            }
            migration.test_parts.push(MigrationTestPart {
                crate_name: (*name).clone(),
                static_name: test_part.static_name.clone(),
                sql,
            });
        }
    }
    Ok(migration)
}

/// The position in the migration of each function and collation, by its static.
struct StaticIndexes {
    functions: std::collections::BTreeMap<String, Option<usize>>,
    collations: std::collections::BTreeMap<String, usize>,
}

impl StaticIndexes {
    /// Register declarations in migration order. Keep the desktop-only
    /// statics on a phone so a reference can distinguish them from typos.
    fn register(
        manifests: &[(&String, CrateFile)],
        desktop: bool,
        migration: &mut Migration,
    ) -> Result<Self, ManifestError> {
        let mut indexes = Self { functions: Default::default(), collations: Default::default() };
        // coven registers app SQL functions by name, ignoring ASCII case.
        let mut arguments_by_name = std::collections::BTreeMap::new();
        for (crate_name, manifest) in manifests {
            for function in &manifest.functions {
                let index = if desktop || !function.desktop {
                    let name = function.name.to_ascii_lowercase();
                    if let Some(arguments) =
                        arguments_by_name.insert(name.clone(), function.arguments)
                    {
                        return Err(ManifestError(format!(
                            "{crate_name}/schema.toml: SQL function {name} appears with {arguments} and {} arguments",
                            function.arguments,
                        )));
                    }
                    let index = migration.functions.len();
                    migration.functions.push(DeclaredFunction {
                        name: function.name.clone(),
                        arguments: function.arguments,
                    });
                    Some(index)
                } else {
                    None
                };
                if indexes.functions.insert(function.static_name.clone(), index).is_some() {
                    return Err(ManifestError(format!(
                        "{crate_name}/schema.toml: the static {} is declared twice",
                        function.static_name
                    )));
                }
            }
            for collation in &manifest.collations {
                let index = migration.collations.len();
                migration.collations.push(collation.name.clone());
                if indexes.collations.insert(collation.static_name.clone(), index).is_some() {
                    return Err(ManifestError(format!(
                        "{crate_name}/schema.toml: the static {} is declared twice",
                        collation.static_name
                    )));
                }
            }
        }
        Ok(indexes)
    }

    /// Resolve a part's functions, leaving out the ones this device lacks.
    fn functions(&self, paths: &[String]) -> Result<Vec<usize>, ManifestError> {
        let mut found = Vec::new();
        for path in paths {
            match self.functions.get(crate::last_segment(path)) {
                Some(index) => found.extend(index),
                None => return Err(ManifestError(format!("no schema.toml declares {path}"))),
            }
        }
        Ok(found)
    }

    fn collations(&self, paths: &[String]) -> Result<Vec<usize>, ManifestError> {
        paths
            .iter()
            .map(|path| {
                self.collations
                    .get(crate::last_segment(path))
                    .copied()
                    .ok_or_else(|| ManifestError(format!("no schema.toml declares {path}")))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "migration_tests.rs"]
mod tests;
