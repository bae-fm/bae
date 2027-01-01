//! The transfers area's reads: the SQL of the Storage Manager, the transfer
//! queues and the phones' Releases page over the domains' fragments, with the
//! record each read generates for the app.

pub mod download_queue;
#[cfg(desktop)]
pub(crate) mod original_place;
#[cfg(desktop)]
pub mod output_rows;
pub mod phone_releases;
#[cfg(desktop)]
pub mod storage_inspector;
pub(crate) mod storage_list;
pub mod storage_queues;
pub mod storage_row;
pub mod storage_selection;
pub mod transfer_rows;
