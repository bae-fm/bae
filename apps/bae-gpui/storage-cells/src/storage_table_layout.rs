//! The order, widths and visibility of the table's columns, kept on this computer.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use bae_gpui_services::user_defaults_codable::replace_preference_file;
use serde::{Deserialize, Serialize};

use crate::StorageTableColumn;

/// One column's place in the table: its width, and whether it is hidden.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageColumnPlace {
    pub column: StorageTableColumn,
    pub width: f32,
    pub hidden: bool,
}

/// Every column once, in the order the table shows them. The release column always shows, and
/// no column is narrower than its least width.
#[derive(Clone, Debug, PartialEq)]
pub struct StorageTableLayout(Vec<StorageColumnPlace>);

impl StorageTableLayout {
    /// Every column in its declared order at its standard width, shown.
    pub fn standard() -> Self {
        Self(
            StorageTableColumn::ALL
                .into_iter()
                .map(|column| StorageColumnPlace {
                    column,
                    width: f32::from(column.width()),
                    hidden: false,
                })
                .collect(),
        )
    }

    /// A layout of `places`, none unless they have every column once, each at least as wide as
    /// its least width, and the release column shows.
    pub fn holding(places: Vec<StorageColumnPlace>) -> Option<Self> {
        let each_once = places.len() == StorageTableColumn::ALL.len()
            && StorageTableColumn::ALL
                .iter()
                .all(|column| places.iter().any(|place| place.column == *column));
        let fits = places.iter().all(|place| {
            place.width >= f32::from(place.column.min_width())
                && (place.column.hideable() || !place.hidden)
        });
        (each_once && fits).then_some(Self(places))
    }

    pub fn places(&self) -> &[StorageColumnPlace] {
        &self.0
    }

    pub fn is_hidden(&self, column: StorageTableColumn) -> bool {
        self.0.iter().any(|place| place.column == column && place.hidden)
    }

    /// The same layout with `column` in the place that `onto` has, the columns between them
    /// moved one place toward where `column` was.
    pub fn moving(&self, column: StorageTableColumn, onto: StorageTableColumn) -> Self {
        let mut places = self.0.clone();
        let at = |places: &[StorageColumnPlace], column| {
            places
                .iter()
                .position(|place| place.column == column)
                .expect("a layout has every column")
        };
        let target = at(&places, onto);
        let moved = places.remove(at(&places, column));
        places.insert(target, moved);
        Self(places)
    }

    /// The same layout with `column` as wide as `width`, or its least width when that is more.
    pub fn resizing(&self, column: StorageTableColumn, width: f32) -> Self {
        let width = width.max(f32::from(column.min_width()));
        let places = self.0.iter().map(|place| match place.column == column {
            true => StorageColumnPlace { width, ..*place },
            false => *place,
        });
        Self(places.collect())
    }

    /// The same layout with `column` shown or hidden. The release column always shows.
    pub fn setting(&self, column: StorageTableColumn, hidden: bool) -> Self {
        let places = self.0.iter().map(|place| {
            let hidden = match place.column == column {
                true => hidden && column.hideable(),
                false => place.hidden,
            };
            StorageColumnPlace { hidden, ..*place }
        });
        Self(places.collect())
    }
}

const FILE: &str = "storage-columns.json";

/// The file in the app's preferences folder that keeps the layout.
#[derive(Clone)]
pub struct StorageTableLayoutFile(PathBuf);

impl StorageTableLayoutFile {
    pub fn new(edition_config: &Path) -> Self {
        Self(edition_config.to_owned())
    }

    /// The saved layout, the standard one before any is saved or when the file has no layout
    /// of every column, which is logged.
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn read(&self) -> io::Result<StorageTableLayout> {
        let path = self.0.join(FILE);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(StorageTableLayout::standard());
            }
            Err(error) => return Err(error),
        };
        let stored = serde_json::from_slice::<Vec<StorageColumnPlace>>(&bytes)
            .map_err(|error| error.to_string())
            .and_then(|places| {
                StorageTableLayout::holding(places)
                    .ok_or_else(|| "The columns are not a layout".to_owned())
            });
        Ok(stored.unwrap_or_else(|error| {
            tracing::warn!(path = %path.display(), %error, "The saved storage columns are invalid");
            StorageTableLayout::standard()
        }))
    }

    pub fn write(&self, layout: &StorageTableLayout) -> io::Result<()> {
        replace_preference_file(&self.0, FILE, &serde_json::to_vec(&layout.0)?)
    }
}
