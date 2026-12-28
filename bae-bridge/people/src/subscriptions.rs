//! The people pages' and artist picker's live subscriptions.

use std::sync::Arc;

use crate::lists::{BridgePeopleList, BridgePeoplePagedList};
use crate::screens::*;
use crate::BridgePeople;
use bae_bridge_shared::BridgeError;

#[uniffi::export]
impl BridgePeople {
    /// Read the window around the rows `rows` on screen.
    pub fn subscribe_list_view(
        &self,
        list: BridgePeopleList,
        rows: bae_bridge_shared::lists::view::BridgeRowsOnScreen,
    ) -> Result<Arc<PeopleListViewSubscription>, BridgeError> {
        let reads = match list {
            BridgePeopleList::ComposerPage { person_id } => {
                self.services.composer_page_list(person_id)
            }
            BridgePeopleList::PersonSection { person_id, section } => {
                self.services.person_section_list(person_id, section.into_core()?)
            }
            BridgePeopleList::ArtistSearch { text } => {
                self.services.artist_search_list(bae_views::LibrarySearchQuery::parse(&text))
            }
            BridgePeopleList::PersonMerge { person_id, text } => self
                .services
                .person_merge_list(person_id, bae_views::LibrarySearchQuery::parse(&text)),
        };
        Ok(list_view(self.services.open_list_view(reads, rows), self.runtime.clone()))
    }

    /// The sections the page of the person `person_id` has, with their counts
    /// and how many of their tiles or rows the page shows, for a page that
    /// lays its albums out as `album_layout`.
    pub fn subscribe_person_sections(
        &self,
        person_id: String,
        album_layout: crate::types::BridgeAlbumLayout,
    ) -> Arc<crate::PersonSectionsSubscription> {
        crate::screens::person_sections(
            self.services.subscribe_person_sections(&person_id, album_layout),
            self.runtime.clone(),
        )
    }

    /// The sections the page of the person `person_id` lists, each with how
    /// many albums, works or people it lists and how many the library holds,
    /// for a page that lays its albums out as `album_layout`, and whether each
    /// list of what the catalogs list is saved whole.
    pub fn subscribe_person_listing(
        &self,
        person_id: String,
        album_layout: crate::types::BridgeAlbumLayout,
    ) -> Arc<crate::PersonListingSubscription> {
        crate::screens::person_listing(
            self.services.subscribe_person_listing(&person_id, album_layout),
            self.runtime.clone(),
        )
    }

    /// Read the window around the rows `rows` on screen of the list of one
    /// section of the page of the person `person_id`: the library's items,
    /// then what the catalogs list beyond them.
    pub fn subscribe_person_listing_view(
        &self,
        person_id: String,
        section: crate::types::BridgeCataloguedSection,
        rows: bae_bridge_shared::lists::view::BridgeRowsOnScreen,
    ) -> Result<Arc<crate::PersonListingViewSubscription>, BridgeError> {
        let kind = section.into_kind()?;
        let reads = self.services.person_listing_list(person_id, kind);
        let handle = self.services.open_list_view(reads, rows);
        Ok(crate::screens::listing::list_view(handle, self.runtime.clone()))
    }

    /// How many rows the list of one section of the page of the person
    /// `person_id` has, and how many items they show.
    pub fn subscribe_person_listing_count(
        &self,
        person_id: String,
        section: crate::types::BridgeCataloguedSection,
    ) -> Result<Arc<PeopleListCountSubscription>, BridgeError> {
        let kind = section.into_kind()?;
        let live = self.services.subscribe_person_listing_count(&person_id, &kind);
        Ok(list_count(live, self.runtime.clone()))
    }

    /// The pictures kept for the person `person_id`.
    pub fn subscribe_person_pictures(
        &self,
        person_id: String,
    ) -> Arc<crate::PersonPicturesSubscription> {
        crate::screens::person_pictures(
            self.services.subscribe_person_pictures(&person_id),
            self.runtime.clone(),
        )
    }

    /// The picture `picture_id` kept for the person `person_id`.
    pub fn subscribe_person_picture(
        &self,
        person_id: String,
        picture_id: String,
    ) -> Arc<crate::PersonPictureSubscription> {
        crate::screens::person_picture(
            self.services.subscribe_person_picture(&person_id, &picture_id),
            self.runtime.clone(),
        )
    }

    /// Whether the library keeps a copy of the source picture at `url` for the
    /// person `person_id`.
    pub fn subscribe_source_picture_kept(
        &self,
        person_id: String,
        url: String,
    ) -> Arc<crate::SourcePictureKeptSubscription> {
        crate::screens::source_picture_kept(
            self.services.subscribe_source_picture_kept(&person_id, &url),
            self.runtime.clone(),
        )
    }

    /// What merging the people `first_id` and `second_id` shows before
    /// anything merges.
    pub fn subscribe_merge_preview(
        &self,
        first_id: String,
        second_id: String,
    ) -> Arc<crate::MergePreviewSubscription> {
        crate::screens::merge_preview(
            self.services.subscribe_merge_preview(&first_id, &second_id),
            self.runtime.clone(),
        )
    }

    /// The bio and links the page of the person `person_id` shows for a
    /// device set to the language `device_language`, a language tag. Fails
    /// for a tag that is no language.
    pub fn subscribe_person_shown_text(
        &self,
        person_id: String,
        device_language: String,
    ) -> Result<Arc<crate::PersonShownTextSubscription>, BridgeError> {
        Ok(crate::screens::person_shown_text(
            self.services.subscribe_person_shown_text(&person_id, &device_language).map_err(
                |error| BridgeError::categorized(bae_diagnostics::UiErrorCategory::Config, &error),
            )?,
            self.runtime.clone(),
        ))
    }

    /// The text the person editor's fields show, nothing until `set_id` names
    /// the person and the library language.
    pub fn subscribe_person_edit_text(&self) -> Arc<crate::PersonEditTextSubscription> {
        crate::screens::person_edit_text(
            self.services.subscribe_person_edit_text(),
            self.runtime.clone(),
        )
    }

    /// The person page's header read, showing nothing until `set_id`.
    pub fn subscribe_person_head(&self) -> Arc<crate::PersonHeadSubscription> {
        crate::screens::person_head(self.services.subscribe_person_head(), self.runtime.clone())
    }

    /// The title of the page of a work the library lacks, by its MusicBrainz id, showing
    /// nothing until `set_id`.
    pub fn subscribe_lacked_work_title(&self) -> Arc<crate::LackedWorkTitleSubscription> {
        crate::screens::lacked_work_title(
            self.services.subscribe_lacked_work_title(),
            self.runtime.clone(),
        )
    }

    /// The page of a work the library lacks, by its MusicBrainz id, showing nothing until
    /// `set_id`.
    pub fn subscribe_lacked_work(&self) -> Arc<crate::LackedWorkSubscription> {
        crate::screens::lacked_work(self.services.subscribe_lacked_work(), self.runtime.clone())
    }

    /// The work page's head read, showing nothing until `set_id`.
    pub fn subscribe_work_head(&self) -> Arc<crate::WorkHeadSubscription> {
        crate::screens::work_head(self.services.subscribe_work_head(), self.runtime.clone())
    }

    /// The work page's parts read, showing nothing until `set_id`.
    pub fn subscribe_work_parts(&self) -> Arc<crate::WorkPartsSubscription> {
        crate::screens::work_parts(self.services.subscribe_work_parts(), self.runtime.clone())
    }

    /// The work page's releases read, showing nothing until `set_id`.
    pub fn subscribe_work_releases(&self) -> Arc<crate::WorkReleasesSubscription> {
        crate::screens::work_releases(self.services.subscribe_work_releases(), self.runtime.clone())
    }

    /// The work page's tracks read, showing nothing until `set_id`.
    pub fn subscribe_work_tracks(&self) -> Arc<crate::WorkTracksSubscription> {
        crate::screens::work_tracks(self.services.subscribe_work_tracks(), self.runtime.clone())
    }

    /// The work page's sections read, showing nothing until `set_id`.
    pub fn subscribe_work_sections(&self) -> Arc<crate::WorkSectionsSubscription> {
        crate::screens::work_sections(self.services.subscribe_work_sections(), self.runtime.clone())
    }
}

#[uniffi::export]
impl BridgePeople {
    /// Read how many rows and items the list shows.
    pub fn subscribe_list_count(
        &self,
        list: BridgePeopleList,
    ) -> Result<Arc<PeopleListCountSubscription>, BridgeError> {
        let live = match list {
            BridgePeopleList::ComposerPage { person_id } => {
                self.services.subscribe_composer_page_count(
                    &person_id,
                    crate::reads::composer_page::PageParts::Whole,
                )
            }
            BridgePeopleList::PersonSection { person_id, section } => {
                self.services.subscribe_person_section_count(&person_id, &section.into_core()?)
            }
            BridgePeopleList::ArtistSearch { text } => self
                .services
                .subscribe_artist_search_count(bae_views::LibrarySearchQuery::parse(&text)),
            BridgePeopleList::PersonMerge { person_id, text } => {
                self.services.subscribe_person_merge_count(
                    person_id,
                    bae_views::LibrarySearchQuery::parse(&text),
                )
            }
        };
        Ok(list_count(live, self.runtime.clone()))
    }

    /// Read up to `limit` rows from position `offset`, again after each write that changes them.
    pub fn subscribe_list_page(
        &self,
        list: BridgePeoplePagedList,
        offset: u64,
        limit: u64,
    ) -> Arc<PeopleListPageSubscription> {
        let page = bae_store::ListPage { offset, limit };
        let live = match list {
            BridgePeoplePagedList::ComposerPage { person_id } => {
                self.services.subscribe_composer_page_rows(&person_id, page)
            }
            BridgePeoplePagedList::WorkChildren { work_id } => {
                self.services.subscribe_work_child_page(&work_id, page)
            }
        };
        list_page(live, self.runtime.clone())
    }

    /// Read the number of rows the paged list has.
    pub fn subscribe_list_page_count(
        &self,
        list: BridgePeoplePagedList,
    ) -> Arc<PeopleListCountSubscription> {
        let live = match list {
            BridgePeoplePagedList::ComposerPage { person_id } => {
                self.services.subscribe_composer_page_count(
                    &person_id,
                    crate::reads::composer_page::PageParts::Whole,
                )
            }
            BridgePeoplePagedList::WorkChildren { work_id } => {
                self.services.subscribe_work_child_count(&work_id)
            }
        };
        list_count(live, self.runtime.clone())
    }
}
