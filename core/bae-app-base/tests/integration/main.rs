//! bae-app-base's integration tests, one module per area, built as one test
//! binary: one link and one copy on disk instead of one per area.
//!
//! Bazel runs the binary in shards (`bazel/rust_test.bzl`), each a process
//! that runs its part of the tests. The tests of a shard share its process. A
//! test that changes something process-wide or can take the process down runs
//! its body in a process of its own (`own_process`). The playback CPU test is
//! a binary of its own (`tests/test_playback_cpu.rs`): it reads the process's
//! CPU time and runs in the release profile.
//!
//! Run one area with a filter on its module: `builds bazel test
//! //core/bae-app-base:test_integration --test_arg=test_members::`.

mod own_process;

mod alac_fixtures;
mod dropbox_sign_in;
mod test_bootstrap_fixture;
mod test_bootstrap_pointer;
mod test_candidate_text_fixtures;
mod test_close_open_files;
mod test_collections;
mod test_coven_contract;
mod test_cue_ape;
mod test_cue_drop;
mod test_cue_flac;
mod test_cue_rebind;
mod test_delete;
mod test_export;
mod test_gap_appended_rip;
mod test_history;
mod test_image_track_audio;
mod test_import_open_files;
mod test_import_service;
mod test_imported_release;
mod test_joined_library;
mod test_library_create_cost;
mod test_members;
mod test_open_failure;
mod test_open_progress;
mod test_playback_behavior;
mod test_release_edit_commands;
mod test_release_edit_validation;
mod test_restore_cost;
mod test_restore_resume;
mod test_save_names;
mod test_save_s3_config;
mod test_scrub_points;
mod test_sql_read_tripwire;
mod test_startup_sync;
mod test_storage;
mod test_sync_identity;
