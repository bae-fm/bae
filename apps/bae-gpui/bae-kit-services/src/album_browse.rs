use std::{future::Future, sync::Arc};

use bae_bridge_albums::{
    BridgeAlbumPlace, BridgeAlbumSelectionSnapshot, BridgeAlbumsList, BridgeAlbumsListCountExtra,
    BridgeAlbumsListRows, BridgeArtistSortCriterion, BridgeComposerSortCriterion,
    BridgeLibraryBrowseSection,
};
use bae_bridge_shared::{BridgeAlbumAppearance, BridgeArtistSummary, BridgeComposerSummary};
use bae_gpui_bae_kit::{AppHandle, BridgeError, BridgeSortCriterion};
use bae_gpui_bae_kit_store::PulledValues;

use super::Library;
use crate::{bridge_list_queries::values, AlbumCard, BridgeListQueries};

pub type BrowseQueries<Row> =
    BridgeListQueries<Row, BridgeAlbumsListCountExtra, Vec<BridgeLibraryBrowseSection>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlbumGrouping {
    pub by_artist: bool,
}

/// One live read for the album IDs the grid has picked.
pub struct AlbumSelectionQuery {
    pub set_albums: Box<dyn Fn(Vec<String>) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<BridgeAlbumSelectionSnapshot>>,
}

pub trait AlbumBrowseReads {
    fn album_grid(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
    ) -> BrowseQueries<BridgeAlbumAppearance>;

    fn artists(&self, sort: Vec<BridgeArtistSortCriterion>) -> BrowseQueries<BridgeArtistSummary>;

    fn composers(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
    ) -> BrowseQueries<BridgeComposerSummary>;

    fn album_place(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>>;

    fn album_selection(&self) -> AlbumSelectionQuery;

    fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static;

    fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static;
}

impl AlbumBrowseReads for Library<AppHandle> {
    fn album_grid(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
    ) -> BrowseQueries<BridgeAlbumAppearance> {
        BridgeListQueries::albums(
            self.handle.albums(),
            BridgeAlbumsList::AlbumGrid { sort, group_by_artist: grouping.by_artist },
            |value| match value {
                BridgeAlbumsListRows::Albums { rows } => rows,
                _ => unreachable!("The album grid subscription delivers album cards"),
            },
        )
    }

    fn artists(&self, sort: Vec<BridgeArtistSortCriterion>) -> BrowseQueries<BridgeArtistSummary> {
        BridgeListQueries::albums(
            self.handle.albums(),
            BridgeAlbumsList::Artists { sort },
            |value| match value {
                BridgeAlbumsListRows::Artists { rows } => rows,
                _ => unreachable!("The artists subscription delivers artist rows"),
            },
        )
    }

    fn composers(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
    ) -> BrowseQueries<BridgeComposerSummary> {
        BridgeListQueries::albums(
            self.handle.albums(),
            BridgeAlbumsList::Composers { sort },
            |value| match value {
                BridgeAlbumsListRows::Composers { rows } => rows,
                _ => unreachable!("The composers subscription delivers composer rows"),
            },
        )
    }

    fn album_place(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> {
        values!(
            self.handle.albums().subscribe_album_place(
                sort,
                card.album_id,
                grouping.by_artist,
                card.section_id,
            ),
            std::convert::identity
        )
    }

    fn album_selection(&self) -> AlbumSelectionQuery {
        let source = self.handle.albums().subscribe_album_selection();
        let target = source.clone();
        AlbumSelectionQuery {
            set_albums: Box::new(move |ids| target.set_albums(ids)),
            values: values!(source, std::convert::identity),
        }
    }

    fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        self.handle.albums().album_ids_between(
            sort,
            grouping.by_artist,
            from.album_id,
            from.section_id,
            to.album_id,
            to.section_id,
        )
    }

    fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        self.handle.albums().release_ids_in_browse_order(sort, albums, grouping.by_artist)
    }
}
