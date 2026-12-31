use crate::BridgePeople;
use bae_bridge_shared::BridgeError;

forward! { BridgePeople: save this => {
    /// Change the person `person_id` as `edit` says, in one write: their name, other names and the bio and links of each language it changes.
    fn edit_person(person_id: String, edit: crate::types::BridgePersonEdit) -> () {
        Ok(this.library.records().edit_person(&person_id, edit.into_core()?).await.map_err(bae_app_base::LibraryError::from)?)
    }

    /// Link the person `person_id` to the record `record_id` in `catalog`. A
    /// person links at most one record in each catalog, and no call removes
    /// one; another person already linking the record is merged with them.
    fn link_person_catalog_record(
        person_id: String,
        catalog: bae_bridge_shared::BridgeLookupCatalog,
        record_id: String,
    ) -> () {
        Ok(this.services.link_person_catalog_record(&person_id, catalog.into_core(), &record_id).await?)
    }

    /// Keep a picture for the person `person_id`: the image in `bytes`, in any
    /// format bae reads. `origin_url` is the address of the source picture a
    /// Keep copied, none for a picked file. The person's first picture is
    /// their main picture. Returns the picture's id.
    fn keep_person_picture(
        person_id: String,
        bytes: Vec<u8>,
        origin_url: Option<String>,
    ) -> String {
        Ok(this.library.records().keep_person_image(this.library.diagnostics(), &person_id, bytes, origin_url).await.map_err(bae_app_base::LibraryError::from)?)
    }

    /// Keep the picture a source shows at `url` for the person `person_id`;
    /// the person's first picture is their main picture. Returns the picture's
    /// id.
    fn keep_person_source_picture(person_id: String, url: String) -> String {
        Ok(this.services.keep_person_picture_from_url(&person_id, &url).await?)
    }

    /// Make the kept picture `picture_id` the main picture of the person
    /// `person_id`.
    fn set_main_person_picture(person_id: String, picture_id: String) -> () {
        Ok(this.library.records().set_main_person_picture(&person_id, &picture_id).await.map_err(bae_app_base::LibraryError::from)?)
    }

    /// Remove the kept picture `picture_id` of the person `person_id`.
    fn remove_person_picture(person_id: String, picture_id: String) -> () {
        Ok(this.library.records().remove_person_picture(&person_id, &picture_id).await.map_err(bae_app_base::LibraryError::from)?)
    }

    /// Merge the artists `person_id` and `other_person_id`, which the person
    /// says are one, under the name `kept` names. The page of either shows
    /// the artist both show as.
    fn merge_people(
        person_id: String,
        other_person_id: String,
        kept: crate::types::BridgeKeptName,
    ) -> () {
        Ok(this.library.records().merge_people(&person_id, &other_person_id, kept.into_core()).await.map_err(bae_app_base::LibraryError::from)?)
    }
}}

forward! { BridgePeople: read this => {
    /// One work as a browse item shows it, read once; `None` when the work
    /// doesn't exist.
    fn read_work_item(work_id: String) -> Option<crate::types::BridgeWorkSummary> {
        this.services.find_work_item(&work_id).await.map_err(BridgeError::from)
    }

    /// The source menus of the editor of the person `person_id` for the
    /// library language `language`, or the library's first when it is none,
    /// each source's row as it answers. Asking again for another language asks
    /// the sources again.
    fn subscribe_person_source_menus(
        person_id: String,
        language: Option<String>,
    ) -> std::sync::Arc<crate::PersonSourceMenusSubscription> {
        let watch =
            this.services.subscribe_person_source_menus(&person_id, language.as_deref()).await?;
        Ok(crate::screens::person_source_menus(watch, this.runtime.clone()))
    }

    /// The pictures the sources the records of the person `person_id` lead to
    /// show, each section as its source answers, each picture with whether a
    /// picture kept for the person copies it.
    fn subscribe_person_source_pictures(
        person_id: String,
    ) -> std::sync::Arc<crate::PersonSourcePicturesSubscription> {
        let watch = this.services.subscribe_person_source_pictures(&person_id).await?;
        Ok(crate::screens::person_source_pictures(watch, this.runtime.clone()))
    }

    /// What the lightbox over the page of the person `person_id` shows: the
    /// kept pictures, then those each source shows as it answers.
    fn subscribe_person_gallery(
        person_id: String,
    ) -> std::sync::Arc<crate::PersonGallerySubscription> {
        let watch = this.services.subscribe_person_gallery(&person_id).await?;
        Ok(crate::screens::person_gallery(watch, this.runtime.clone()))
    }

    /// The bytes of the cover a catalog serves at `url` for an album the
    /// library lacks, fetched once and kept from then on; none when the address
    /// serves no image.
    fn fetch_catalog_cover_bytes(url: String) -> Option<Vec<u8>> {
        this.services.catalog_cover(&url).await
    }

    /// The bytes of the picture a source shows at `url`, which core fetches
    /// and caches on every platform.
    fn source_picture_bytes(url: String) -> Vec<u8> {
        Ok(this.services.source_picture_bytes(&url).await?)
    }

    /// Search `catalog` for the artists listed under `name`, for a person to
    /// pick the artist to link: the search's state from searching to the
    /// artists, best match first, the missing Discogs key or a catalog out of
    /// reach.
    fn subscribe_catalog_artist_search(
        catalog: bae_bridge_shared::BridgeLookupCatalog,
        name: String,
    ) -> std::sync::Arc<crate::CatalogArtistSearchSubscription> {
        let watch = this.services.subscribe_catalog_artist_search(catalog.into_core(), &name).await?;
        Ok(crate::screens::catalog_artist_search(watch, this.runtime.clone()))
    }

    /// Search MusicBrainz and Discogs for the people listed under `name`, for
    /// an artist picker: the search's state from searching to the people the
    /// library doesn't hold, with the catalogs bae could not reach.
    fn subscribe_catalog_people(name: String) -> std::sync::Arc<crate::CatalogPeopleSubscription> {
        let watch = this.services.subscribe_catalog_people(&name).await?;
        Ok(crate::screens::catalog_people(watch, this.runtime.clone()))
    }
}}
