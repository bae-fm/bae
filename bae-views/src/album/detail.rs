//! The album page's reads: the album's head, the choices among its releases
//! and the shown release's track list. Each is a live query of its own, so a
//! rating reruns only the head and another release reruns only what changes
//! with it. The shown release's own detail is the release detail read
//! (`crate::release`), which the page points at the release the choices
//! show.

use super::*;
use crate::album_detail::{
    AlbumDetailRequest, AlbumHead, AlbumRating, AlbumReleaseChoices, AlbumSummary, ReleaseChoice,
    ReleaseName,
};
use bae_store::{at_most_one, statement_optional};

// The album `album` as its page's head shows it: the album a list shows, and
// the library's rating system for albums with the ratings it shows; no row for
// an album the library does not hold or that has no releases.
coven::read!(
    writer AlbumHeadOf(album: String),
    r#"
    SELECT summary.*, ratings.*
    FROM @bae_records::records::fragments::AlbumSummary AS summary
    JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS held
      ON held.primary_of_album_id = summary.summary_album_id
    JOIN @bae_members::profiles::fragments::AlbumRatingsShown(album: :album) AS ratings ON 1
    WHERE summary.summary_album_id = :album
"#
);

// The releases of the album `album` as its release picker lists them, in the
// album's order, each with the place of the release its page shows (the one
// that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty); no row for an album the
// library does not hold or that has no releases.
coven::read!(
    writer AlbumReleaseChoicesOf(album: String, chosen: String, track: String),
    r#"
    SELECT ordered.*, choice.*, shown.*, counted.*
    FROM @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
    JOIN @bae_records::records::release_detail::ReleaseChoice AS choice
      ON choice.choice_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown ON 1
    JOIN @bae_records::records::release_detail::AlbumReleaseCount(album: :album) AS counted ON 1
    ORDER BY ordered.ordered_index
"#
);

// The tracks, by side, of the release the page of the album `album` shows (the
// one that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty), with the stars this device's
// person gave them, beside the album's compilation flag and how the library
// shows ratings of tracks; no row for an album the library does not hold or
// that has no releases.
coven::read!(
    writer AlbumTrackListOf(album: String, chosen: String, track: String),
    r#"
    SELECT list.*, facts.*, systems.*
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @bae_records::records::release_detail::ReleaseTrackList(
        stars: @bae_members::profiles::fragments::OwnTrackStars) AS list
      ON list.track_list_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = :album
    JOIN @bae_members::profiles::rating_systems::LibraryRatingSystems AS systems ON 1
"#
);

// The release the page of the album `album` shows (the one that holds the track
// `track`, else `chosen`, else the primary release; `track` and `chosen` name
// nothing when empty) as the release detail view reads it; no row for an album
// the library does not hold or that has no releases.
coven::read!(
    writer AlbumReleaseOf(album: String, chosen: String, track: String),
    r#"
    SELECT viewed.*
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @crate::release::ViewedRelease AS viewed
      ON viewed.detail_release_id = ordered.ordered_id
"#
);

// The tracks, by side, of the release `release`, with the stars this device's
// person gave them, beside its album's compilation flag and how the library
// shows ratings of tracks; no row for a release the library does not hold.
coven::read!(
    writer ReleaseTrackListOf(release: String),
    r#"
    SELECT list.*, facts.*, systems.*
    FROM @bae_records::records::release_detail::ReleaseTrackList(
        stars: @bae_members::profiles::fragments::OwnTrackStars) AS list
    JOIN @bae_records::records::fragments::ReleaseAlbum AS filed
      ON filed.release_id = list.track_list_release_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = filed.album_id
    JOIN @bae_members::profiles::rating_systems::LibraryRatingSystems AS systems ON 1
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

/// The album's release choices as their rows read; `None` for no rows.
fn choices_of(rows: Vec<AlbumReleaseChoicesOfRow>) -> Result<Option<AlbumReleaseChoices>, DbError> {
    let Some(first) = rows.first() else {
        return Ok(None);
    };
    let place = first.shown.index();
    let shows_release_choices = first.counted.shows_release_choices();
    let shown_release_index =
        u32::try_from(place).map_err(|_error| DbError::unreadable("a release's place", place))?;
    let releases: Vec<ReleaseChoice> = rows
        .into_iter()
        .map(|row| {
            let release = row.choice.decoded()?;
            Ok(ReleaseChoice {
                name: ReleaseName::of(
                    release.release_name.as_deref(),
                    release.year,
                    &release.media,
                    release.release_number,
                ),
                id: release.id,
            })
        })
        .collect::<Result<_, DbError>>()?;
    // The shown release's place is one of the rows' places.
    if shown_release_index as usize >= releases.len() {
        return Err(DbError::unreadable("a release's place", place));
    }
    Ok(Some(AlbumReleaseChoices {
        shows_release_choices,
        releases,
        shown_release_index,
        // The first release is the primary one.
        shown_release_can_become_primary: shown_release_index > 0,
    }))
}

/// The shown release's tracks as their row reads, beside the track the request
/// named.
#[derive(Clone, PartialEq)]
pub struct AlbumTrackListRows {
    groups: Vec<bae_records::DbTrackGroup>,
    is_compilation: bool,
    rating_system: bae_members::profiles::RatingSystem,
    requested_track_id: Option<String>,
}

impl AlbumTrackListRows {
    /// The rows of a release's tracks, the track `requested_track_id` named
    /// among them.
    fn of(
        list: bae_records::records::release_detail::ReleaseTrackList,
        facts: bae_records::records::release_detail::ReleaseAlbumFacts,
        systems: bae_members::profiles::rating_systems::LibraryRatingSystems,
        requested_track_id: Option<String>,
    ) -> Result<Self, DbError> {
        Ok(AlbumTrackListRows {
            groups: list.track_groups()?,
            is_compilation: facts.is_compilation(),
            rating_system: systems.track_system()?,
            requested_track_id,
        })
    }
}

fn track_list_of(
    row: Option<AlbumTrackListOfRow>,
    requested_track_id: Option<String>,
) -> Result<Option<AlbumTrackListRows>, DbError> {
    row.map(|row| AlbumTrackListRows::of(row.list, row.facts, row.systems, requested_track_id))
        .transpose()
}

impl AlbumTrackListRows {
    /// The track list the page draws, with the requested track revealed when
    /// the shown release holds it.
    fn resolve(self) -> crate::album_detail::AlbumTrackList {
        let track_groups: Vec<crate::album_detail::TrackGroup> = self
            .groups
            .into_iter()
            .map(|group| {
                crate::album_detail::TrackGroup::from_raw(
                    group,
                    self.is_compilation,
                    self.rating_system,
                )
            })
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
    ) -> Result<Option<AlbumReleaseChoices>, DbError> {
        let statement = choices_read(request);
        self.store.read(move |sql| Ok(sql.reads(&statement)?)).process(choices_of).await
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
                row.map(|row| AlbumTrackListRows::of(row.list, row.facts, row.systems, None))
                    .transpose()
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
        Option<AlbumReleaseChoices>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), choices_read))
            })
            .process(|_, rows| {
                rows.map(|(_, rows)| choices_of(rows)).transpose().map(Option::flatten)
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
        crate::ReleaseDetailProjection,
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
                let context =
                    row.map(|row| crate::release::ReleaseDetailRows(row.viewed).process_context());
                Ok(crate::ReleaseDetailProjection { context: context.transpose()? })
            })
    }
}
