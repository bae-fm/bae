//! The Storage Manager inspector's live read on [`TransfersServices`].

use super::*;

impl TransfersServices {
    /// What the inspector shows of the request the subscription is set to, as
    /// it changes; see [`crate::live_reads::subscribe_storage_inspector`].
    pub fn subscribe_storage_inspector(
        &self,
    ) -> bae_bridge_shared::live_reads::LiveDetail<
        crate::types::BridgeStorageInspector,
        crate::types::BridgeStorageInspectorRequest,
    > {
        crate::live_reads::subscribe_storage_inspector(self.library.manager(), self.library.store())
    }

    /// The release file the subscription is set to, as the inspector's file
    /// details show it; see [`crate::live_reads::subscribe_storage_file`].
    pub fn subscribe_storage_file(
        &self,
    ) -> bae_bridge_shared::live_reads::LiveDetail<bae_bridge_shared::BridgeFile> {
        crate::live_reads::subscribe_storage_file(self.library.manager(), self.library.store())
    }

    /// The original of a release's file, or the nearest folder above it that is
    /// there; see [`crate::reads::original_place::original_place`].
    pub async fn original_place(
        &self,
        release_id: String,
        file_name: String,
    ) -> Result<Option<std::path::PathBuf>, bae_store::DbError> {
        crate::reads::original_place::original_place(self.library.store(), release_id, file_name)
            .await
    }
}
