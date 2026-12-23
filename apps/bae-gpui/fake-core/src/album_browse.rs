use std::{collections::BTreeSet, future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumPlace, BridgeAlbumSelectionSnapshot, BridgeAlbumsList,
    BridgeAlbumsListCountExtra, BridgeAlbumsListRows, BridgeArtistSortCriterion,
    BridgeArtistSummary, BridgeComposerSortCriterion, BridgeComposerSummary, BridgeError,
    BridgeLibraryBrowseSection, BridgeSortCriterion,
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGrouping, AlbumSelectionQuery, BridgeListQueries, BrowseQueries,
    LibraryListCount, ListViewDelivery, ListViewQuery,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue, RecordedCall};

type Rows = dyn Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync;

/// The test supplies ordered list rows, sections and the results of range and play commands.
pub struct FakeAlbumBrowse {
    line: OwedAnswers,
    rows: Arc<Rows>,
    sections: Arc<Vec<BridgeLibraryBrowseSection>>,
    pub selection: BTreeSet<String>,
    pub release_order: Vec<String>,
    pub range: Vec<String>,
}

impl FakeAlbumBrowse {
    pub fn new(
        line: OwedAnswers,
        rows: impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync + 'static,
        sections: Vec<BridgeLibraryBrowseSection>,
    ) -> Self {
        Self {
            line,
            rows: Arc::new(rows),
            sections: Arc::new(sections),
            selection: BTreeSet::new(),
            release_order: Vec::new(),
            range: Vec::new(),
        }
    }

    /// The same rows and answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self {
            line,
            rows: self.rows.clone(),
            sections: self.sections.clone(),
            selection: self.selection.clone(),
            release_order: self.release_order.clone(),
            range: self.range.clone(),
        })
    }

    fn grid_reads<Row: Clone + Send + Sync + 'static>(
        &self,
        list: BridgeAlbumsList,
        rows: Result<Vec<Row>, BridgeError>,
        items: usize,
        extra: BridgeAlbumsListCountExtra,
        grouped: bool,
    ) -> BrowseQueries<Row> {
        let sections = grouped.then(|| {
            let line = self.line.clone();
            let sections = self.sections.clone();
            Box::new(move || {
                Ok(fixed(&line, "subscribe_album_sections", "", Ok((*sections).clone())))
            }) as Box<dyn Fn() -> _>
        });
        list_reads(&self.line, format!("{list:?}"), rows, items, extra, sections)
    }

    pub fn album_list(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
    ) -> BrowseQueries<BridgeAlbumAppearance> {
        let list = BridgeAlbumsList::AlbumGrid { sort, group_by_artist: grouping.by_artist };
        let rows = albums((self.rows)(list.clone()));
        let items = rows
            .as_ref()
            .map_or(0, |rows| rows.iter().map(|row| &row.album.id).collect::<BTreeSet<_>>().len());
        let extra = BridgeAlbumsListCountExtra::AlbumGrid {
            can_shuffle: items > 0,
            grouped: grouping.by_artist,
            every_card_shows_artist_line: !grouping.by_artist,
        };
        self.grid_reads(list, rows, items, extra, grouping.by_artist)
    }

    pub fn artist_list(
        &self,
        sort: Vec<BridgeArtistSortCriterion>,
    ) -> BrowseQueries<BridgeArtistSummary> {
        let list = BridgeAlbumsList::Artists { sort };
        let rows = match (self.rows)(list.clone()) {
            BridgeAlbumsListRows::Artists { rows } => Ok(rows),
            _ => Err(wrong_rows()),
        };
        let items = rows.as_ref().map_or(0, Vec::len);
        self.grid_reads(list, rows, items, BridgeAlbumsListCountExtra::None, false)
    }

    pub fn composer_list(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
    ) -> BrowseQueries<BridgeComposerSummary> {
        let list = BridgeAlbumsList::Composers { sort };
        let rows = match (self.rows)(list.clone()) {
            BridgeAlbumsListRows::Composers { rows } => Ok(rows),
            _ => Err(wrong_rows()),
        };
        let items = rows.as_ref().map_or(0, Vec::len);
        self.grid_reads(list, rows, items, BridgeAlbumsListCountExtra::None, false)
    }

    pub fn album_place_reads(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> {
        let list = BridgeAlbumsList::AlbumGrid { sort, group_by_artist: grouping.by_artist };
        let answer = albums((self.rows)(list.clone())).map(|rows| {
            let section_at = |position: usize| {
                grouping
                    .by_artist
                    .then(|| {
                        self.sections.iter().find(|section| {
                            (section.first_position..section.first_position + section.album_count)
                                .contains(&(position as u64))
                        })
                    })
                    .flatten()
                    .map(|section| section.id.clone())
            };
            let matches =
                rows.iter().enumerate().filter(|(_, row)| row.album.id == card.album_id).map(
                    |(position, _)| BridgeAlbumPlace {
                        position: position as u64,
                        section_id: section_at(position),
                    },
                );
            if let Some(section) = &card.section_id {
                if let Some(found) =
                    matches.clone().find(|place| place.section_id.as_ref() == Some(section))
                {
                    return Some(found);
                }
            }
            matches.into_iter().next()
        });
        fixed(&self.line, "subscribe_album_place", &format!("{list:?}, {card:?}"), answer)
    }

    pub fn album_selection(&self) -> AlbumSelectionQuery {
        let read = PullQueue::new(&self.line, "subscribe_album_selection");
        let changed = read.clone();
        read.owe(Ok(BridgeAlbumSelectionSnapshot { requested: Vec::new(), gone: Vec::new() }));
        let line = self.line.clone();
        let selection = self.selection.clone();
        AlbumSelectionQuery {
            set_albums: Box::new(move |requested| {
                line.record(&RecordedCall::new(
                    "album_selection.set_albums",
                    &format!("{requested:?}"),
                ))?;
                let gone =
                    requested.iter().filter(|id| !selection.contains(*id)).cloned().collect();
                changed.owe(Ok(BridgeAlbumSelectionSnapshot { requested, gone }));
                Ok(())
            }),
            values: PulledValues::map(read, std::convert::identity),
        }
    }

    pub fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        let line = self.line.clone();
        let range = self.range.clone();
        async move {
            line.call(
                "album_ids_between",
                &format!("{sort:?}, {grouping:?}, {from:?}, {to:?}"),
                || Ok(range),
            )
            .await
        }
    }

    pub fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        let line = self.line.clone();
        let releases = self.release_order.clone();
        async move {
            line.call(
                "release_ids_in_browse_order",
                &format!("{sort:?}, {grouping:?}, {albums:?}"),
                || Ok(releases),
            )
            .await
        }
    }
}

type OpenSections<V> = Box<dyn Fn() -> Result<Arc<PulledValues<V>>, BridgeError>>;

/// A list's window and count over `rows`, recorded under `key`.
pub(super) fn list_reads<Row, Extra, Sections>(
    line: &OwedAnswers,
    key: String,
    rows: Result<Vec<Row>, BridgeError>,
    items: usize,
    extra: Extra,
    sections: Option<OpenSections<Sections>>,
) -> BridgeListQueries<Row, Extra, Sections>
where
    Row: Clone + Send + Sync + 'static,
    Extra: Clone + Send + Sync + 'static,
    Sections: Send + 'static,
{
    let rows = rows.map(Arc::<[Row]>::from);
    let count_rows = rows.clone();
    let count_line = line.clone();
    let view_line = line.clone();
    let count_key = key.clone();
    BridgeListQueries {
        view: Box::new(move |first, last| {
            let read = PullQueue::with_arguments(
                &view_line,
                "subscribe_list_view",
                &format!("{key}, {first}, {last}"),
            );
            let rows = rows.clone();
            let window = read.clone();
            let line = view_line.clone();
            let deliver = move |first: u64, last: u64| {
                window.owe(rows.as_ref().map_err(Clone::clone).map(|rows| {
                    let start = (first as usize).min(rows.len());
                    let end = (last as usize).saturating_add(1).min(rows.len());
                    ListViewDelivery { start, rows: rows[start..end].to_vec() }
                }));
            };
            deliver(first, last);
            Ok(ListViewQuery {
                set_visible: Box::new(move |first, last| {
                    line.record_infallible_with(
                        "albums_list_view.set_visible",
                        &format!("{first}, {last}"),
                    );
                    deliver(first, last);
                }),
                values: PulledValues::map(read, std::convert::identity),
            })
        }),
        count: Box::new(move || {
            let value = count_rows.as_ref().map_err(Clone::clone).map(|rows| LibraryListCount {
                rows: rows.len(),
                items,
                extra: extra.clone(),
            });
            Ok(fixed(&count_line, "subscribe_list_count", &count_key, value))
        }),
        sections,
    }
}

fn albums(rows: BridgeAlbumsListRows) -> Result<Vec<BridgeAlbumAppearance>, BridgeError> {
    match rows {
        BridgeAlbumsListRows::Albums { rows } => Ok(rows),
        _ => Err(wrong_rows()),
    }
}

fn wrong_rows() -> BridgeError {
    BridgeError::internal("The list fixture supplied the wrong row type")
}

fn fixed<V: Send + 'static>(
    line: &OwedAnswers,
    operation: &str,
    arguments: &str,
    value: Result<V, BridgeError>,
) -> Arc<PulledValues<V>> {
    let source = PullQueue::with_arguments(line, operation, arguments);
    source.owe(value);
    PulledValues::map(source, std::convert::identity)
}
