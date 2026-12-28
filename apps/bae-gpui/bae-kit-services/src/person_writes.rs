use std::{future::Future, sync::Arc};

use bae_bridge_people::{BridgeKeptName, BridgePeople, BridgePersonEdit, BridgePersonRecordLink};
use bae_bridge_shared::{BridgeError, BridgeLookupCatalog};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::PersonEditDraft;

pub trait PersonWrites: Sized + Send + Sync + 'static {
    fn edit_person(
        self: Arc<Self>,
        person_id: String,
        edit: BridgePersonEdit,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    fn keep_person_picture(
        self: Arc<Self>,
        person_id: String,
        bytes: Vec<u8>,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send;
    fn set_main_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    fn remove_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    /// One link of a person to a catalog record that a sheet shows as it runs.
    type Link: Send + 'static;
    /// A new link, and whether it waits on a busy MusicBrainz, now and as that changes.
    fn person_record_link(self: &Arc<Self>) -> (Self::Link, Arc<PulledValues<bool>>);
    /// Link the person to the record, `link` saying while a busy MusicBrainz keeps it waiting.
    fn link_person_catalog_record(
        self: Arc<Self>,
        person_id: String,
        catalog: BridgeLookupCatalog,
        record_id: String,
        link: Self::Link,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    fn keep_person_source_picture(
        self: Arc<Self>,
        person_id: String,
        url: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send;
    fn merge_people(
        self: Arc<Self>,
        person_id: String,
        other_id: String,
        kept: BridgeKeptName,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    /// Submit the pending changes together. The editor can keep its draft on failure.
    fn save(
        self: Arc<Self>,
        person_id: String,
        draft: &PersonEditDraft,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + use<Self> {
        let edit = draft.edit();
        async move {
            if let Some(edit) = edit {
                self.edit_person(person_id, edit).await?;
            }
            Ok(())
        }
    }
}

impl PersonWrites for BridgePeople {
    async fn edit_person(
        self: Arc<Self>,
        person_id: String,
        edit: BridgePersonEdit,
    ) -> Result<(), BridgeError> {
        BridgePeople::edit_person(self, person_id, edit).await
    }

    async fn keep_person_picture(
        self: Arc<Self>,
        person_id: String,
        bytes: Vec<u8>,
    ) -> Result<String, BridgeError> {
        BridgePeople::keep_person_picture(self, person_id, bytes, None).await
    }

    async fn set_main_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> Result<(), BridgeError> {
        BridgePeople::set_main_person_picture(self, person_id, picture_id).await
    }

    async fn remove_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> Result<(), BridgeError> {
        BridgePeople::remove_person_picture(self, person_id, picture_id).await
    }

    type Link = Arc<BridgePersonRecordLink>;

    fn person_record_link(self: &Arc<Self>) -> (Self::Link, Arc<PulledValues<bool>>) {
        let link = BridgePeople::person_record_link(self);
        let waits = pulled!(self.subscribe_person_record_link_wait(link.clone()));
        (link, waits)
    }

    async fn link_person_catalog_record(
        self: Arc<Self>,
        person_id: String,
        catalog: BridgeLookupCatalog,
        record_id: String,
        link: Self::Link,
    ) -> Result<(), BridgeError> {
        BridgePeople::link_person_catalog_record(self, person_id, catalog, record_id, Some(link))
            .await
    }

    async fn keep_person_source_picture(
        self: Arc<Self>,
        person_id: String,
        url: String,
    ) -> Result<String, BridgeError> {
        BridgePeople::keep_person_source_picture(self, person_id, url).await
    }

    async fn merge_people(
        self: Arc<Self>,
        person_id: String,
        other_id: String,
        kept: BridgeKeptName,
    ) -> Result<(), BridgeError> {
        BridgePeople::merge_people(self, person_id, other_id, kept).await
    }
}
