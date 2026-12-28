//! The reads and the cover fetch of a person page's listing.

use super::PeopleServices;
use crate::lists::BridgePeopleListCount;
use crate::reads::person_listing::{self, ListingWindow};
use crate::types::{BridgeAlbumLayout, BridgeListedRows, BridgePersonListing};
use bae_bridge_shared::lists::reads::{list_reads, list_window};
use bae_bridge_shared::lists::values::ListWindowValue;
use bae_bridge_shared::lists::view::ListReads;
use bae_bridge_shared::BridgeError;
use bae_store::live_query::LiveValues;
use bae_views::person_page::PersonSectionKind;

impl PeopleServices {
    /// The sections the page of `person_id` lists, with what the catalogs list
    /// for them, for a page that lays its albums out as `layout`.
    pub(crate) fn subscribe_person_listing(
        &self,
        person_id: &str,
        layout: BridgeAlbumLayout,
    ) -> LiveValues<BridgePersonListing> {
        self.library.manager().values_until_closed(person_listing::subscribe_person_listing(
            self.library.store(),
            person_id,
            layout,
        ))
    }

    /// The reads of the list of `section` of the page of `person_id`.
    pub(crate) fn person_listing_list(
        &self,
        person_id: String,
        section: PersonSectionKind,
    ) -> ListReads<BridgeListedRows> {
        let (window_id, window_section) = (person_id.clone(), section.clone());
        list_reads(
            self,
            move |services: &Self, window| {
                list_window(
                    services.library.manager(),
                    person_listing::subscribe_person_listing_window(
                        services.library.store(),
                        &window_id,
                        window_section.clone(),
                        window,
                    ),
                    |window| match window {
                        ListingWindow::Albums { read, count, discogs_page } => {
                            ListWindowValue::of(read, |rows| BridgeListedRows::Albums {
                                rows,
                                count,
                                discogs_page,
                            })
                        }
                        ListingWindow::Works { read, shown } => ListWindowValue::of(read, |rows| {
                            BridgeListedRows::Works { rows, shown }
                        }),
                    },
                )
            },
            move |services: Self, position| {
                let (person_id, section) = (person_id.clone(), section.clone());
                async move {
                    person_listing::person_listing_key_at(
                        services.library.store(),
                        &person_id,
                        section,
                        position,
                    )
                    .await
                }
            },
        )
    }

    /// How many rows the list of `section` of the page of `person_id` has, and
    /// how many items they show.
    pub(crate) fn subscribe_person_listing_count(
        &self,
        person_id: &str,
        section: &PersonSectionKind,
    ) -> LiveValues<BridgePeopleListCount> {
        self.library.manager().values_until_closed(
            person_listing::subscribe_person_listing_count(
                self.library.store(),
                person_id,
                section,
            )
            .process(|(rows, items)| Ok(BridgePeopleListCount { rows, items })),
        )
    }

    /// The cover a catalog serves at `url` for an album the library lacks;
    /// none when the address serves no image.
    pub(crate) async fn catalog_cover(&self, url: &str) -> Result<Option<Vec<u8>>, BridgeError> {
        Ok(self.library.person_downloads().catalog_cover(url, self.library.files()).await?)
    }
}
