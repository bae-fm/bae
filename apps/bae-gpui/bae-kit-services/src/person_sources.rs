use std::{future::Future, sync::Arc};

use bae_bridge_people::{
    BridgeCatalogPeopleState, BridgeCatalogSearchState, BridgePeople, BridgePersonGallery,
    BridgePersonSourceMenus, BridgePersonSourcePictures,
};
use bae_bridge_shared::{BridgeError, BridgeLookupCatalog};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

pub trait PersonSources: Send + Sync + 'static {
    fn source_menus(
        self: Arc<Self>,
        person_id: String,
        language: Option<String>,
    ) -> impl Future<Output = Result<Arc<PulledValues<BridgePersonSourceMenus>>, BridgeError>> + Send;
    fn source_pictures(
        self: Arc<Self>,
        person_id: String,
    ) -> impl Future<Output = Result<Arc<PulledValues<BridgePersonSourcePictures>>, BridgeError>> + Send;
    /// The pictures the lightbox over a person's page shows: the kept ones, then each source's
    /// as it answers.
    fn person_gallery(
        self: Arc<Self>,
        person_id: String,
    ) -> impl Future<Output = Result<Arc<PulledValues<BridgePersonGallery>>, BridgeError>> + Send;
    fn catalog_artist_search(
        self: Arc<Self>,
        catalog: BridgeLookupCatalog,
        name: String,
    ) -> impl Future<Output = Result<Arc<PulledValues<BridgeCatalogSearchState>>, BridgeError>> + Send;
    fn catalog_people(
        self: Arc<Self>,
        name: String,
    ) -> impl Future<Output = Result<Arc<PulledValues<BridgeCatalogPeopleState>>, BridgeError>> + Send;
    fn picture_bytes(
        self: Arc<Self>,
        url: String,
    ) -> impl Future<Output = Result<Vec<u8>, BridgeError>> + Send;
}

impl PersonSources for BridgePeople {
    async fn source_menus(
        self: Arc<Self>,
        person_id: String,
        language: Option<String>,
    ) -> Result<Arc<PulledValues<BridgePersonSourceMenus>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_source_menus(person_id, language).await?))
    }

    async fn source_pictures(
        self: Arc<Self>,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonSourcePictures>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_source_pictures(person_id).await?))
    }

    async fn person_gallery(
        self: Arc<Self>,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonGallery>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_gallery(person_id).await?))
    }

    async fn catalog_artist_search(
        self: Arc<Self>,
        catalog: BridgeLookupCatalog,
        name: String,
    ) -> Result<Arc<PulledValues<BridgeCatalogSearchState>>, BridgeError> {
        Ok(pulled!(self.subscribe_catalog_artist_search(catalog, name).await?))
    }

    async fn catalog_people(
        self: Arc<Self>,
        name: String,
    ) -> Result<Arc<PulledValues<BridgeCatalogPeopleState>>, BridgeError> {
        Ok(pulled!(self.subscribe_catalog_people(name).await?))
    }

    async fn picture_bytes(self: Arc<Self>, url: String) -> Result<Vec<u8>, BridgeError> {
        self.source_picture_bytes(url).await
    }
}
