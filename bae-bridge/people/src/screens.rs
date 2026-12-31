//! The pulls that the people pages and the artist picker use.

use bae_bridge_shared::{BridgeError, PulledRead};

mod detail;
pub(crate) mod listing;
mod lists;
pub use detail::*;
pub use listing::{BridgePersonListingView, PersonListingViewSubscription};
pub use lists::*;

impl<S, L, V> PulledRead for crate::AnswerWatch<S, L, V>
where
    S: Clone + Send + Sync + 'static,
    L: Clone + PartialEq + Send + Sync + 'static,
    V: Send + Sync + 'static,
{
    type Value = V;

    async fn next(&self) -> Result<V, BridgeError> {
        crate::AnswerWatch::next(self).await.map_err(BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        crate::AnswerWatch::cancel(self);
        Ok(())
    }

    fn delivery(&self) -> Option<&bae_store::live_query::ReadDelivery> {
        crate::AnswerWatch::delivery(self)
    }
}

pulled_read! {
    /// The sections a person's page lists with what the catalogs list for the
    /// person, read live.
    PersonListingSubscription:
        bae_store::live_query::LiveValues<crate::types::BridgePersonListing>
            => crate::types::BridgePersonListing,
    converted by std::convert::identity,
    built by person_listing
}

pulled_read! {
    /// What merging two people shows before anything merges, read live; none
    /// when the library lacks either as a person of their own.
    MergePreviewSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgeMergePreview>>
            => Option<crate::types::BridgeMergePreview>,
    converted by std::convert::identity,
    built by merge_preview
}

pulled_read! {
    /// The pictures kept for a person, read live.
    PersonPicturesSubscription:
        bae_store::live_query::LiveValues<crate::types::BridgePersonPictures>
            => crate::types::BridgePersonPictures,
    converted by std::convert::identity,
    built by person_pictures
}

pulled_read! {
    /// One picture kept for a person, read live; none once the person keeps no
    /// such picture.
    PersonPictureSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgePersonPicture>>
            => Option<crate::types::BridgePersonPicture>,
    converted by std::convert::identity,
    built by person_picture
}

pulled_read! {
    /// The bio and links a person's page shows in the language of the device
    /// it opened on, read live.
    PersonShownTextSubscription:
        bae_store::live_query::LiveValues<crate::types::BridgePersonShownText>
            => crate::types::BridgePersonShownText,
    converted by std::convert::identity,
    built by person_shown_text
}

pulled_read! {
    /// The source menus of a person's editor for the library language it
    /// shows, as each source answers.
    PersonSourceMenusSubscription:
        crate::PersonSourceMenusWatch
            => crate::types::BridgePersonSourceMenus,
    converted by crate::types::BridgePersonSourceMenus::from_core,
    built by person_source_menus
}

pulled_read! {
    /// The pictures the sources of a person's linked records show, as each
    /// source answers.
    PersonSourcePicturesSubscription:
        crate::PersonSourcePicturesWatch
            => crate::types::BridgePersonSourcePictures,
    converted by crate::types::BridgePersonSourcePictures::from_core,
    built by person_source_pictures
}

pulled_read! {
    /// What the lightbox over a person's page shows: the kept pictures, then
    /// those of the sources of the person's linked records, as each source
    /// answers.
    PersonGallerySubscription:
        crate::PersonGalleryWatch
            => crate::types::BridgePersonGallery,
    converted by std::convert::identity,
    built by person_gallery
}

pulled_read! {
    /// Whether the library keeps a copy of a source picture for a person, read
    /// live.
    SourcePictureKeptSubscription:
        bae_store::live_query::LiveValues<bool> => bool,
    converted by |kept| kept,
    built by source_picture_kept
}

pulled_read! {
    /// Where a search of a catalog's artists stands, from searching to the
    /// answer.
    CatalogArtistSearchSubscription:
        crate::CatalogSearchWatch
            => crate::types::BridgeCatalogSearchState,
    converted by crate::types::BridgeCatalogSearchState::from_core,
    built by catalog_artist_search
}

pulled_read! {
    /// Where the catalogs' search for a name typed into an artist picker
    /// stands, from searching to the people the library doesn't hold.
    CatalogPeopleSubscription:
        crate::CatalogPeopleWatch
            => crate::types::BridgeCatalogPeopleState,
    converted by crate::types::BridgeCatalogPeopleState::from_core,
    built by catalog_people
}
