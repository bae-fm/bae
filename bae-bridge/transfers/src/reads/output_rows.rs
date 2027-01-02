//! An entry of the export and save queue, as the Storage Manager's inspector
//! shows one.

use crate::types::{BridgeOutputKind, BridgeOutputState};
use bae_store::DbError;
use bae_transfers::output_rows;

// Each entry of the export and save queue: the release, where it writes and
// what, the release's album title while the library holds it, and where the
// entry stands.
coven::fragment!(
    ShownOutput {
        release_id: String,
        file_count: u64,
        total_size: u64,
        created_at: i64,
        output_folder: Vec<u8>,
        preset: json<Option<bae_preferences::SavePreset>>,
        entry_state: String,
        entry_category: Option<String>,
        entry_error: Option<String>,
    }
    record BridgeOutputOp {
        release_id,
        target_dir: String =
            crate::reads::output_rows::output_folder(release_id, output_folder)?,
        file_count,
        total_size,
        release: Option<crate::types::BridgeQueuedRelease> =
            crate::reads::transfer_rows::release(release_id, held, album)?,
        created_at,
        state: crate::types::BridgeOutputState =
            crate::reads::output_rows::output_state(
                release_id,
                entry_state,
                entry_category,
                entry_error,
            )?,
        kind: crate::types::BridgeOutputKind =
            crate::reads::output_rows::output_kind(preset),
    },
    r#"
    SELECT entry.release_id, entry.file_count, entry.total_size, entry.created_at,
           entry.target_dir AS output_folder, entry.preset,
           entry.state AS entry_state, entry.category AS entry_category,
           entry.error AS entry_error, held.*, album.*
    FROM @bae_transfers::output_rows::OutputQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS held
           ON held.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = held.album_id
"#
);

pub(crate) fn output_state(
    release_id: String,
    state: String,
    category: Option<String>,
    error: Option<String>,
) -> Result<BridgeOutputState, DbError> {
    Ok(BridgeOutputState::from_core(output_rows::entry_phase(
        &release_id,
        &state,
        category,
        error,
    )?))
}

/// The chosen folder as text.
pub(crate) fn output_folder(release_id: String, folder: Vec<u8>) -> Result<String, DbError> {
    let folder = bae_store::path_column::decode(folder).map_err(|error| {
        DbError::unreadable(format!("the queue entry of release {release_id}"), error.to_string())
    })?;
    Ok(coven::path_text(&folder))
}

/// What the output produces, from the preset it saves with; an export has
/// none.
pub(crate) fn output_kind(preset: Option<bae_preferences::SavePreset>) -> BridgeOutputKind {
    match preset {
        None => BridgeOutputKind::Export,
        Some(preset) => BridgeOutputKind::Save { preset_name: preset.name },
    }
}
