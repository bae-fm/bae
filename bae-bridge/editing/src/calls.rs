//! The calls that open a release editor's form, change it from a source and
//! save it.

use crate::{BridgeEditing, BridgeReleaseEditForm};

forward! {
    BridgeEditing: save this => {
        /// Save `form` into the album it files the release under: every
        /// value, in one write. Returns the album the release is on after
        /// the save and the form opened on what the save wrote. Core refuses
        /// the save and writes nothing when the form holds a value core
        /// can't save, when the release changed after the form opened on it
        /// (`BridgeErrorCategory::ReleaseChangedSinceOpened`), or, unless
        /// `accepts_track_data_loss`, when the save deletes a track that has
        /// a rating, a play or a playlist entry
        /// (`BridgeErrorCategory::TrackDataWouldBeLost`).
        fn save_release_edit(
            form: std::sync::Arc<BridgeReleaseEditForm>,
            accepts_track_data_loss: bool,
        ) -> crate::BridgeReleaseEditSaved {
            let lost = if accepts_track_data_loss {
                bae_import::LostTrackData::Accept
            } else {
                bae_import::LostTrackData::Refuse
            };
            let saved = this
                .library
                .release_editor()
                .save_release_edit(
                    form.inner.clone(),
                    bae_import::GonePick::Unpick,
                    lost,
                )
                .await?;
            let album_id = saved.opened.album_id.clone();
            Ok(crate::BridgeReleaseEditSaved { album_id, form: BridgeReleaseEditForm::of(saved) })
        }
    }
}

forward! {
    BridgeEditing: read this => {
        /// The form an editor opens with on a library release: its values
        /// as the library holds them now, with nothing edited, applied or
        /// picked. Cancel opens the form again.
        fn open_release_edit(release_id: String) -> std::sync::Arc<BridgeReleaseEditForm> {
            Ok(BridgeReleaseEditForm::of(
                this.library.release_editor().open_release_edit(&release_id).await?,
            ))
        }

        /// `form` with the catalog release `link` picks applied: every value
        /// it gives replaces the form's, held in the form until a save. When
        /// the app shows the apply's step, core writes each network read it
        /// waits on to `apply`'s row while the read runs.
        fn apply_release_edit_catalog(
            form: std::sync::Arc<BridgeReleaseEditForm>,
            link: bae_bridge_shared::BridgePressingLink,
            apply: Option<std::sync::Arc<bae_bridge_shared::BridgeCatalogApply>>,
        ) -> std::sync::Arc<BridgeReleaseEditForm> {
            let steps = bae_bridge_shared::catalog_apply_steps(apply.as_deref());
            Ok(BridgeReleaseEditForm::of(
                this.library
                    .release_editor()
                    .apply_release_edit_catalog(form.inner.clone(), &link.into_core(), &steps)
                    .await?,
            ))
        }

        /// `form` with what the release's audio files and CUE sheets say
        /// about it in place of its values, held until a save. Core refuses
        /// when this device has neither the original of one of the audio
        /// files nor, as the computer that keeps the library, the file in the
        /// shared copy.
        fn apply_release_edit_file_tags(
            form: std::sync::Arc<BridgeReleaseEditForm>,
        ) -> std::sync::Arc<BridgeReleaseEditForm> {
            let values = this.library.import().release_file_tag_values(&form.inner).await?;
            Ok(BridgeReleaseEditForm::of(form.inner.clone().applying_values(values)))
        }

        /// `form` with its metadata cleared: no album title, artist, year or
        /// pressing, and each track untitled, with no role, work or listed
        /// length, at the places the release holds. The records stay, and
        /// nothing is written until a save.
        fn clear_release_edit(
            form: std::sync::Arc<BridgeReleaseEditForm>,
        ) -> std::sync::Arc<BridgeReleaseEditForm> {
            Ok(BridgeReleaseEditForm::of(
                this.library.release_editor().clear_release_edit(form.inner.clone()).await?,
            ))
        }
    }
}

#[uniffi::export]
impl BridgeEditing {
    /// A new object that follows one catalog apply the editor shows. The app
    /// subscribes to its step, then passes it as `apply` to
    /// `apply_release_edit_catalog`.
    pub fn catalog_apply(&self) -> std::sync::Arc<bae_bridge_shared::BridgeCatalogApply> {
        bae_bridge_shared::BridgeCatalogApply::new(self.library.import().new_catalog_apply())
    }

    /// The network read `apply` waits on, now and as it changes; `None`
    /// before it starts one, between reads, and once it ends.
    pub fn subscribe_catalog_apply_step(
        &self,
        apply: std::sync::Arc<bae_bridge_shared::BridgeCatalogApply>,
    ) -> std::sync::Arc<bae_bridge_shared::CatalogApplyStepSubscription> {
        bae_bridge_shared::CatalogApplyStepSubscription::new(
            self.library.import().subscribe_catalog_apply_step(apply.id()),
            self.runtime.pulls(),
        )
    }
}
