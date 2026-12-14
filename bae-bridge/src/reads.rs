//! The apps' reads: each screen's SQL over the domains' fragments, with the
//! record the read generates for the app.

pub mod admin_changes;
pub mod download_queue;
pub mod invites;
pub mod members;
#[cfg(desktop)]
pub mod output_rows;
pub mod phone_releases;
pub mod playback;
pub mod preferences;
pub mod recorded_storage;
pub mod saving;
#[cfg(desktop)]
pub mod storage_inspector;
pub(crate) mod storage_list;
pub mod storage_queues;
pub mod storage_row;
pub mod storage_selection;
pub mod sync_activity;
pub mod sync_status;
pub mod transfer_rows;
