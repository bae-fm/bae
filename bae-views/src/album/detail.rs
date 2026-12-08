//! The album page's reads: the album's head, the choices among its releases
//! and the shown release's track list. Each is a live query of its own, so a
//! rating reruns only the head and another release reruns only what changes
//! with it. The shown release's own detail is the release detail read
//! (`crate::release`), which the page points at the release the choices
//! show.

use super::*;
use crate::album_detail::{AlbumDetailRequest, AlbumHead, AlbumRating, AlbumSummary, ReleaseName};
use bae_store::{at_most_one, statement_optional};

// The album `album` as its page's head shows it: the album a list shows, and
// the library's rating system for albums with the ratings it shows; no row for
// an album the library does not hold or that has no releases.
coven::read!(
    AlbumHeadOf(album: String),
    r#"
    SELECT summary.*, ratings.*
    FROM @bae_records::records::fragments::AlbumSummary AS summary
    JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS held
      ON held.primary_of_album_id = summary.summary_album_id
    JOIN @bae_members::profiles::fragments::AlbumRatingsShown(album: :album) AS ratings ON 1
    WHERE summary.summary_album_id = :album
"#
);

// A release as the album's release picker lists it: its id, the name the
// person gave it, its year, its media and its number in its album, which name
// it where it has no name.
coven::fragment!(
    ListedReleaseChoice {
        media: json<Vec<bae_types::pressing::MediaCount>>,
        release_number: Option<i64>,
    },
    r#"
    SELECT choice.choice_release_id, choice.release_name, choice.year, choice.media,
           choice.release_number
    FROM @bae_records::records::release_detail::ReleaseChoice AS choice
"#
);

// What the release picker of the album `album` shows once: the place of the
// release its page shows (the one that holds the track `track`, else `chosen`,
// else the primary release; `track` and `chosen` name nothing when empty),
// whether that release is not the primary one, which is first, and whether
// the album has more than one release to choose among.
coven::fragment!(
    ReleaseChoicesHead(album: String, chosen: String, track: String) {
        shown_release_index: i64,
        shown_release_can_become_primary: bool,
        shows_release_choices: bool,
    },
    r#"
    SELECT shown.shown_release_index,
           shown.shown_release_index > 0 AS shown_release_can_become_primary,
           counted.shows_release_choices
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseCount(album: :album) AS counted ON 1
"#
);

// The releases of the album `album` as its release picker lists them, in the
// album's order, with what the picker shows once (`ReleaseChoicesHead`); no
// row for an album the library does not hold or that has no releases. The
// shown release's place is the place of one of the rows, since both come from
// the album's order.
coven::read!(
    AlbumReleaseChoicesOf(album: String, chosen: String, track: String)
    record Option<BridgeAlbumReleaseChoices> {
        releases: Vec<BridgeReleaseChoice> {
            id = choice.choice_release_id,
            name: crate::album_detail::WordedReleaseName = crate::album::detail::release_choice_name(
                choice.choice_release_id, choice.release_name, choice.year, choice.media,
                choice.release_number
            )?,
        },
        shown_release_index: u32 = checked head.shown_release_index,
        shown_release_can_become_primary = head.shown_release_can_become_primary,
        shows_release_choices = head.shows_release_choices,
    },
    r#"
    SELECT choice.*, head.*
    FROM @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
    JOIN @crate::album::detail::ListedReleaseChoice AS choice
      ON choice.choice_release_id = ordered.ordered_id
    JOIN @crate::album::detail::ReleaseChoicesHead(
        album: :album, chosen: :chosen, track: :track) AS head ON 1
    ORDER BY ordered.ordered_index
"#
);

/// What the release picker calls the release `release_id`: the name the person
/// gave it, else its year and media, else its number in its album, which every
/// release has.
pub(crate) fn release_choice_name(
    release_id: String,
    release_name: Option<String>,
    year: Option<i64>,
    media: Vec<bae_types::pressing::MediaCount>,
    release_number: Option<i64>,
) -> Result<crate::album_detail::WordedReleaseName, DbError> {
    let year = year
        .map(|year| {
            i32::try_from(year).map_err(|_error| DbError::unreadable("a release's year", year))
        })
        .transpose()?;
    let release_number = release_number
        .ok_or_else(|| DbError::unreadable("a release's number in its album", release_id))?;
    Ok(ReleaseName::of(release_name.as_deref(), year, &media, release_number).into())
}

// The tracks, by side, of the release the page of the album `album` shows (the
// one that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty), each with the rating it shows,
// beside the album's compilation flag; no row for an album the library does not hold or
// that has no releases.
coven::read!(
    AlbumTrackListOf(album: String, chosen: String, track: String),
    r#"
    SELECT list.*, facts.*
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @bae_records::records::release_detail::ReleaseTrackList(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS list
      ON list.track_list_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = :album
"#
);

// What the page of the album `album` shows of the release it shows (the one
// that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty), its album's year and where its
// audio is; no row for an album the library does not hold or that has no
// releases.
coven::read!(
    AlbumReleaseOf(album: String, chosen: String, track: String),
    r#"
    SELECT release.*, facts.*, storage.*
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @bae_records::records::release_detail::AlbumPageRelease AS release
      ON release.page_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = :album
    JOIN @bae_records::release_storage::ReleaseBandStorage AS storage
      ON storage.release_id = ordered.ordered_id
"#
);

// The tracks, by side, of the release `release`, each with the rating it shows,
// beside its album's compilation flag; no row for a release the library does not hold.
coven::read!(
    ReleaseTrackListOf(release: String),
    r#"
    SELECT list.*, facts.*
    FROM @bae_records::records::release_detail::ReleaseTrackList(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS list
    JOIN @bae_records::records::fragments::ReleaseAlbum AS filed
      ON filed.release_id = list.track_list_release_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = filed.album_id
    WHERE list.track_list_release_id = :release
"#
);

fn choices_read(request: &AlbumDetailRequest) -> AlbumReleaseChoicesOfParams {
    AlbumReleaseChoicesOfParams {
        album: request.album_id.clone(),
        chosen: request.chosen_release_id.clone().unwrap_or_default(),
        track: request.track_id.clone().unwrap_or_default(),
    }
}

fn release_read(request: &AlbumDetailRequest) -> AlbumReleaseOfParams {
    AlbumReleaseOfParams {
        album: request.album_id.clone(),
        chosen: request.chosen_release_id.clone().unwrap_or_default(),
        track: request.track_id.clone().unwrap_or_default(),
    }
}

fn track_list_read(request: &AlbumDetailRequest) -> AlbumTrackListOfParams {
    AlbumTrackListOfParams {
        album: request.album_id.clone(),
        chosen: request.chosen_release_id.clone().unwrap_or_default(),
        track: request.track_id.clone().unwrap_or_default(),
    }
}

/// The album's head as its row reads; `None` for no row.
fn head_of(row: Option<AlbumHeadOfRow>) -> Result<Option<AlbumHead>, DbError> {
    row.map(|row| {
        let summary = row.summary.into_row()?;
        // The page links each credit's name, which a list's line does not.
        let credits = summary.credits()?;
        let artist_line = bae_records::credits::linked_library_line(&credits);
        let mut album = summary.process_with(&credits)?;
        album.artist_line = artist_line;
        let (system, ratings) = row.ratings.into_ratings()?;
        Ok(AlbumHead {
            album: AlbumSummary::from_raw(album),
            rating: AlbumRating::of(system, ratings),
        })
    })
    .transpose()
}

/// What the page shows of the shown release, from its row.
fn release_of(row: AlbumReleaseOfRow) -> Result<crate::album_detail::AlbumRelease, DbError> {
    Ok(crate::album_detail::AlbumRelease::from_raw(
        row.release.decoded()?,
        row.facts.year()?,
        crate::album_detail::ReleasePlayability::of(row.storage.other_device()?),
    ))
}

/// The shown release's tracks as their row reads, beside the track the request
/// named.
#[derive(Clone, PartialEq)]
pub struct AlbumTrackListRows {
    groups: Vec<bae_records::DbTrackGroup>,
    is_compilation: bool,
    requested_track_id: Option<String>,
}

impl AlbumTrackListRows {
    /// The rows of a release's tracks, the track `requested_track_id` named
    /// among them.
    fn of(
        list: bae_records::records::release_detail::ReleaseTrackList,
        facts: bae_records::records::release_detail::ReleaseAlbumFacts,
        requested_track_id: Option<String>,
    ) -> Result<Self, DbError> {
        Ok(AlbumTrackListRows {
            groups: list.track_groups()?,
            is_compilation: facts.is_compilation(),
            requested_track_id,
        })
    }
}

fn track_list_of(
    row: Option<AlbumTrackListOfRow>,
    requested_track_id: Option<String>,
) -> Result<Option<AlbumTrackListRows>, DbError> {
    row.map(|row| AlbumTrackListRows::of(row.list, row.facts, requested_track_id)).transpose()
}

impl AlbumTrackListRows {
    /// The track list the page draws, with the requested track revealed when
    /// the shown release holds it.
    fn resolve(self) -> crate::album_detail::AlbumTrackList {
        let track_groups: Vec<crate::album_detail::TrackGroup> = self
            .groups
            .into_iter()
            .map(|group| crate::album_detail::TrackGroup::from_raw(group, self.is_compilation))
            .collect();
        let revealed_track = self
            .requested_track_id
            .as_deref()
            .and_then(|requested| crate::album_detail::revealed_track(&track_groups, requested));
        crate::album_detail::AlbumTrackList { track_groups, revealed_track }
    }
}

/// One delivery of the album page's track list as the page shows it.
pub fn resolve_album_track_list(
    rows: Option<AlbumTrackListRows>,
) -> Option<crate::album_detail::AlbumTrackList> {
    rows.map(AlbumTrackListRows::resolve)
}

impl LibraryViews {
    /// The head of the album `album_id`'s page, read once. `None` for an
    /// unknown album, or one with no releases.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_album_head(&self, album_id: &str) -> Result<Option<AlbumHead>, DbError> {
        let statement = AlbumHeadOfParams { album: album_id.to_string() };
        self.store.read(move |sql| statement_optional(&sql, &statement)).process(head_of).await
    }

    /// The release choices of the album `request` names, read once. `None`
    /// for an unknown album, or one with no releases.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_album_release_choices(
        &self,
        request: &AlbumDetailRequest,
    ) -> Result<Option<BridgeAlbumReleaseChoices>, DbError> {
        let statement = choices_read(request);
        self.store
            .read(move |sql| Ok(sql.reads(&statement)?))
            .process(|rows| Ok(AlbumReleaseChoicesOfRow::records(rows)?))
            .await
    }

    /// The track list of the album `request` names, read once. `None` for an
    /// unknown album, or one with no releases.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_album_track_list(
        &self,
        request: &AlbumDetailRequest,
    ) -> Result<Option<crate::album_detail::AlbumTrackList>, DbError> {
        let statement = track_list_read(request);
        let track_id = request.track_id.clone();
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(move |row| track_list_of(row, track_id))
            .await
            .map(resolve_album_track_list)
    }

    /// The tracks, by side, of the release `release_id`, read once. `None`
    /// for a release the library does not hold.
    pub async fn find_release_track_list(
        &self,
        release_id: &str,
    ) -> Result<Option<crate::album_detail::AlbumTrackList>, DbError> {
        let statement = ReleaseTrackListOfParams { release: release_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row| {
                row.map(|row| AlbumTrackListRows::of(row.list, row.facts, None)).transpose()
            })
            .await
            .map(resolve_album_track_list)
    }

    /// The credits of the album's artist line, as the records read them, for
    /// tests that check what an import wrote; `None` for an album the library
    /// does not hold.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_db_album_credits(
        &self,
        album_id: &str,
    ) -> Result<Option<Vec<bae_records::credits::LibraryCredit>>, DbError> {
        let statement = AlbumHeadOfParams { album: album_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row: Option<AlbumHeadOfRow>| {
                row.map(|row| row.summary.into_row()?.credits()).transpose()
            })
            .await
    }

    /// The tracks, by side, of the release `release_id` as the library holds
    /// them, unresolved; `None` for a release the library does not hold.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_db_release_track_groups(
        &self,
        release_id: &str,
    ) -> Result<Option<Vec<bae_records::DbTrackGroup>>, DbError> {
        let statement = ReleaseTrackListOfParams { release: release_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row| row.map(|row| row.list.track_groups()).transpose())
            .await
    }

    /// Follow the head of the page of the album `initial` names, or none. The
    /// page moves to another album through the request handle, not another
    /// query.
    pub fn subscribe_album_head(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<AlbumHead>, bae_store::DbError> {
        self.store
            .subscribe_reconfigurable(initial, |album_id| {
                Ok(coven::Maybe::new(album_id.clone(), |album| AlbumHeadOfParams {
                    album: album.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<AlbumHeadOfParams, _>(rows))
                    .transpose()?
                    .flatten();
                head_of(row)
            })
    }

    /// Follow the release choices of the album `initial` names, or none,
    /// showing the release the request chose. The page moves to another album
    /// or release through the request handle.
    pub fn subscribe_album_release_choices(
        &self,
        initial: Option<AlbumDetailRequest>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<AlbumDetailRequest>,
        Option<BridgeAlbumReleaseChoices>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), choices_read))
            })
            .process(|_, rows| {
                let records = rows.map(|(_, rows)| AlbumReleaseChoicesOfRow::records(rows));
                Ok(records.transpose()?.flatten())
            })
    }

    /// Follow the track list of the album `initial` names, or none, of the
    /// release the request chose or holds the track it names.
    pub fn subscribe_album_track_list(
        &self,
        initial: Option<AlbumDetailRequest>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<AlbumDetailRequest>,
        Option<AlbumTrackListRows>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), track_list_read))
            })
            .process(|_, rows| {
                rows.map(|(request, rows)| {
                    track_list_of(at_most_one::<AlbumTrackListOfParams, _>(rows)?, request.track_id)
                })
                .transpose()
                .map(Option::flatten)
            })
    }

    /// Follow the release the page of the album `initial` names shows, or
    /// none: the one that holds the track the request names, else the one it
    /// chose, else the primary release. The page moves to another album or
    /// release through the request handle.
    pub fn subscribe_album_release(
        &self,
        initial: Option<AlbumDetailRequest>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<AlbumDetailRequest>,
        Option<crate::album_detail::AlbumRelease>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), release_read))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<AlbumReleaseOfParams, _>(rows))
                    .transpose()?
                    .flatten();
                row.map(release_of).transpose()
            })
    }
}
