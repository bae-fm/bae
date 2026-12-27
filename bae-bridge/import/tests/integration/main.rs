//! bae-bridge-import's integration tests, built as one test binary: Mac
//! import's calls over an open library.
//!
//! Run one area with a filter on its module: `builds-next bazel test
//! //bae-bridge/import:test_integration --test_arg=test_import_pane::`.

mod import_services;
mod test_import_live_query_reruns;
mod test_import_pane;
mod test_import_selection;

pub(crate) use import_services::{start_services, TestImport};
