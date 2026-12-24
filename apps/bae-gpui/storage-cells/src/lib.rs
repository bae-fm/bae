//! The Storage Manager's table cells: a release's cover and title, its storage state and the
//! table's columns.

mod release_cell;
mod storage_cell;
mod storage_chip;
mod storage_table_column;
mod storage_table_layout;

pub use release_cell::GpuiReleaseCell;
pub use storage_cell::{GpuiStorageCell, StorageCellParts};
pub use storage_chip::{transfer_chip_box, GpuiStorageChip, StorageChipParts, StorageChipRelease};
pub use storage_table_column::StorageTableColumn;
pub use storage_table_layout::{StorageColumnPlace, StorageTableLayout, StorageTableLayoutFile};
