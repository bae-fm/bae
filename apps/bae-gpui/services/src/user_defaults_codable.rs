use std::{
    collections::BTreeMap,
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    time::SystemTime,
};

use bae_gpui_bae_kit::{BridgeImportListOrder, BridgeSortDirection};
use serde::{Deserialize, Serialize};

use crate::sort_criterion_representable::{SortCriteria, SortCriterionField};

const IMPORT_ORDER_FILE: &str = "importCandidateSortOrder.json";

const IMPORT_ORDERS: [BridgeImportListOrder; 4] = [
    BridgeImportListOrder::NewestFirst,
    BridgeImportListOrder::OldestFirst,
    BridgeImportListOrder::PathAscending,
    BridgeImportListOrder::PathDescending,
];

fn import_order_key(order: BridgeImportListOrder) -> &'static str {
    match order {
        BridgeImportListOrder::NewestFirst => "newestFirst",
        BridgeImportListOrder::OldestFirst => "oldestFirst",
        BridgeImportListOrder::PathAscending => "pathAscending",
        BridgeImportListOrder::PathDescending => "pathDescending",
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum Direction {
    Ascending {},
    Descending {},
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct StoredCriterion {
    field: BTreeMap<String, Empty>,
    direction: Direction,
}

/// Sorts belong to the device edition. The caller retains its current choice if saving fails.
#[derive(Clone)]
pub struct BrowseSortPreferences(PathBuf);

impl BrowseSortPreferences {
    /// The folder the edition keeps its preferences in.
    pub fn edition_config(&self) -> &Path {
        &self.0
    }

    pub fn new(edition_config: &Path) -> Self {
        Self(edition_config.to_owned())
    }

    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn import_order(&self) -> io::Result<BridgeImportListOrder> {
        let path = self.0.join(IMPORT_ORDER_FILE);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(BridgeImportListOrder::NewestFirst);
            }
            Err(error) => return Err(error),
        };
        if let Ok(value) = serde_json::from_slice::<&str>(&bytes) {
            if let Some(order) =
                IMPORT_ORDERS.into_iter().find(|order| import_order_key(*order) == value)
            {
                return Ok(order);
            }
        }
        tracing::warn!(path = %path.display(), "The import sort is invalid");
        Ok(BridgeImportListOrder::NewestFirst)
    }

    pub fn set_import_order(&self, order: BridgeImportListOrder) -> io::Result<()> {
        replace_preference_file(
            &self.0,
            IMPORT_ORDER_FILE,
            &serde_json::to_vec(import_order_key(order))?,
        )
    }

    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn read<F: SortCriterionField>(&self) -> io::Result<SortCriteria<F>> {
        let path = self.0.join(F::FILE);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(SortCriteria::default())
            }
            Err(error) => return Err(error),
        };
        let decoded = serde_json::from_slice::<Vec<StoredCriterion>>(&bytes)
            .map_err(|error| error.to_string())
            .and_then(|terms| Self::decode::<F>(terms).map_err(str::to_owned));
        match decoded {
            Ok(criteria) => Ok(criteria),
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "The device sort is invalid");
                Ok(SortCriteria::default())
            }
        }
    }

    fn decode<F: SortCriterionField>(
        terms: Vec<StoredCriterion>,
    ) -> Result<SortCriteria<F>, &'static str> {
        let mut criteria = SortCriteria(Vec::with_capacity(terms.len()));
        if terms.is_empty() {
            return Err("The sort has no fields");
        }
        for term in terms {
            if term.field.len() != 1 {
                return Err("A criterion needs one field");
            }
            let field = F::FIELDS
                .iter()
                .find_map(|(field, key)| term.field.contains_key(*key).then_some(*field))
                .ok_or("The sort field is unknown")?;
            if criteria.has(field) {
                return Err("A sort field repeats");
            }
            let direction = match term.direction {
                Direction::Ascending {} => BridgeSortDirection::Ascending,
                Direction::Descending {} => BridgeSortDirection::Descending,
            };
            criteria.0.push((field, direction));
        }
        Ok(criteria)
    }

    pub fn write<F: SortCriterionField>(&self, criteria: &SortCriteria<F>) -> io::Result<()> {
        let stored = criteria
            .0
            .iter()
            .map(|(field, direction)| {
                let direction = match direction {
                    BridgeSortDirection::Ascending => Direction::Ascending {},
                    BridgeSortDirection::Descending => Direction::Descending {},
                };
                StoredCriterion {
                    field: BTreeMap::from([(field.name().to_owned(), Empty {})]),
                    direction,
                }
            })
            .collect::<Vec<_>>();
        let bytes = serde_json::to_vec(&stored)?;
        replace_preference_file(&self.0, F::FILE, &bytes)
    }
}

/// Replace `file` in `directory` with `bytes` whole, or leave it as it was.
#[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
pub fn replace_preference_file(directory: &Path, file: &str, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let temp = directory.join(format!(".{file}-{}-{timestamp}", std::process::id()));
    let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
    let written = out.write_all(bytes).and_then(|()| out.sync_all());
    drop(out);
    let result = written.and_then(|()| fs::rename(&temp, directory.join(file)));
    if result.is_err() {
        if let Err(error) = fs::remove_file(&temp) {
            tracing::warn!(path = %temp.display(), %error, "Could not remove a temporary preference file");
        }
    }
    result
}
