use std::{
    collections::BTreeMap,
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    time::SystemTime,
};

use bae_bridge_albums::{
    BridgeArtistSortCriterion, BridgeArtistSortField, BridgeComposerSortCriterion,
    BridgeComposerSortField,
};
use serde::{Deserialize, Serialize};

use crate::{
    BridgeError, BridgeImportListOrder, BridgeSortCriterion, BridgeSortDirection, BridgeSortField,
};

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
/// The supported fields, defaults and file name of a library view's sort.
pub trait BrowseSortField: Copy + Eq + 'static {
    type Criterion;
    const FIELDS: &'static [(Self, &'static str)];
    const FILE: &'static str;
    const DEFAULT: (Self, BridgeSortDirection);

    fn criterion(field: Self, direction: BridgeSortDirection) -> Self::Criterion;
}

macro_rules! sort_fields {
    ($field:ident, $criterion:ident, $file:literal, $default:ident, $direction:ident;
        $($variant:ident => $name:literal),+ $(,)?) => {
        impl BrowseSortField for $field {
            type Criterion = $criterion;
            const FIELDS: &'static [(Self, &'static str)] = &[$((Self::$variant, $name),)+];
            const FILE: &'static str = $file;
            const DEFAULT: (Self, BridgeSortDirection) = (Self::$default, BridgeSortDirection::$direction);

            fn criterion(field: Self, direction: BridgeSortDirection) -> Self::Criterion {
                $criterion { field, direction }
            }
        }
    };
}

sort_fields! {
    BridgeSortField, BridgeSortCriterion, "librarySortCriteria.json", DateAdded, Descending;
    Title => "title", Artist => "artist", Year => "year", DateAdded => "dateAdded",
}
sort_fields! {
    BridgeArtistSortField, BridgeArtistSortCriterion, "libraryArtistSortCriteria.json", Name, Ascending;
    Name => "name", AlbumCount => "albumCount",
}
sort_fields! {
    BridgeComposerSortField, BridgeComposerSortCriterion, "libraryComposerSortCriteria.json", Name, Ascending;
    Name => "name", WorkCount => "workCount", LinkedReleaseCount => "linkedReleaseCount",
}

#[derive(Clone, PartialEq, Eq)]
pub struct SortCriteria<F>(Vec<(F, BridgeSortDirection)>);

impl<F: BrowseSortField> Default for SortCriteria<F> {
    fn default() -> Self {
        Self(vec![F::DEFAULT])
    }
}

impl<F: BrowseSortField> SortCriteria<F> {
    pub fn terms(&self) -> &[(F, BridgeSortDirection)] {
        &self.0
    }

    pub fn bridge(&self) -> Vec<F::Criterion> {
        self.0.iter().map(|(field, direction)| F::criterion(*field, *direction)).collect()
    }

    pub fn add(&mut self, field: F) {
        if !self.has(field) {
            self.0.push((field, BridgeSortDirection::Ascending));
        }
    }

    pub fn replace(&mut self, field: F, with: F) -> Result<(), BridgeError> {
        let index = self.index(field)?;
        if !self.has(with) {
            self.0[index].0 = with;
        }
        Ok(())
    }

    pub fn set_direction(
        &mut self,
        field: F,
        direction: BridgeSortDirection,
    ) -> Result<(), BridgeError> {
        let index = self.index(field)?;
        self.0[index].1 = direction;
        Ok(())
    }

    fn index(&self, field: F) -> Result<usize, BridgeError> {
        self.0
            .iter()
            .position(|term| term.0 == field)
            .ok_or_else(|| BridgeError::internal("The current sort does not include that field"))
    }

    pub fn remove(&mut self, field: F) {
        if self.0.len() > 1 {
            self.0.retain(|term| term.0 != field);
        }
    }

    fn has(&self, field: F) -> bool {
        self.0.iter().any(|term| term.0 == field)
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
        self.replace(IMPORT_ORDER_FILE, &serde_json::to_vec(import_order_key(order))?)
    }

    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn read<F: BrowseSortField>(&self) -> io::Result<SortCriteria<F>> {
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

    fn decode<F: BrowseSortField>(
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

    pub fn write<F: BrowseSortField>(&self, criteria: &SortCriteria<F>) -> io::Result<()> {
        let stored = criteria
            .0
            .iter()
            .map(|(field, direction)| {
                let key = F::FIELDS
                    .iter()
                    .find_map(|(known, key)| (known == field).then_some(*key))
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "The sort field is unknown")
                    })?;
                let direction = match direction {
                    BridgeSortDirection::Ascending => Direction::Ascending {},
                    BridgeSortDirection::Descending => Direction::Descending {},
                };
                Ok(StoredCriterion {
                    field: BTreeMap::from([(key.to_owned(), Empty {})]),
                    direction,
                })
            })
            .collect::<io::Result<Vec<_>>>()?;
        let bytes = serde_json::to_vec(&stored)?;
        self.replace(F::FILE, &bytes)
    }

    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    fn replace(&self, file: &str, bytes: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let temp = self.0.join(format!(".{file}-{}-{timestamp}", std::process::id()));
        let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
        let written = out.write_all(bytes).and_then(|()| out.sync_all());
        drop(out);
        let result = written.and_then(|()| fs::rename(&temp, self.0.join(file)));
        if result.is_err() {
            if let Err(error) = fs::remove_file(&temp) {
                tracing::warn!(path = %temp.display(), %error, "Could not remove a temporary sort file");
            }
        }
        result
    }
}
