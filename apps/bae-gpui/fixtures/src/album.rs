//! The page of the album that the album boards open over the main window's library.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_edition_terms, bridge_media_terms, BridgeAlbumHead, BridgeAlbumHeadDetail,
    BridgeAlbumRating, BridgeCoverKey, BridgeCurrentTrackState, BridgeDurationClock,
    BridgeDurationUnits, BridgeEditionLabel, BridgeHearter, BridgeMediaCount, BridgeMedium,
    BridgePersonLink, BridgeRater, BridgeReleaseArea, BridgeReleaseGallery,
    BridgeReleaseGalleryRequest, BridgeReleaseName, BridgeSideHeading, BridgeStars, BridgeTrack,
    BridgeTrackGroup, BridgeTrackRating,
};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::{fake_album_page, FakeBridgeHost, FakeLibrary};

use crate::{
    main_window::{self, GridAlbum, LOW_TIDE_HOURS, PLAYING_TRACK_ID},
    playlists,
    settings::save_as,
};

pub mod details;
pub mod editor;
pub mod lightbox;
pub mod storage;

/// The titles and lengths in seconds of the tracks of [`LOW_TIDE_HOURS`].
const TRACKS: [(&str, u64); 10] = [
    ("Harbor Lights", 272),
    ("The Long Way Home", 312),
    ("Second Floor", 225),
    ("Low Tide Hours", 303),
    ("Tin Roof", 341),
    ("Margins", 295),
    ("Weather Report Card", 276),
    ("Old Dog", 177),
    ("Night Ferry", 276),
    ("Slow Morning", 622),
];

/// The main window's library with the page of its open album.
pub fn library() -> FakeBridgeHost {
    showing(page())
}

/// [`library`] with Detail at More, so the page's head shows the release's edition and copy
/// lines.
pub fn library_with_more_detail() -> FakeBridgeHost {
    let mut page = page();
    let label = BridgeEditionLabel {
        name: Some("Harbor Records".into()),
        catalog_numbers: vec!["HR-1042".into()],
    };
    let area = BridgeReleaseArea::Country { code: "US".into() };
    page.release.edition_terms = bridge_edition_terms(None, vec![label], Some(area));
    let cd = BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 };
    page.release.media_terms = bridge_media_terms(vec![cd]);
    page.release.total_duration = Some(BridgeDurationUnits::MinutesOnly { minutes: 52 });
    let mut library = library_showing(page);
    let config = library.config.as_mut().expect("the fixture has settings");
    config.album_head_detail = BridgeAlbumHeadDetail::More;
    FakeBridgeHost::with_library(library)
}

/// [`library`] with the album as a record that the person rated four stars: its first five
/// tracks on side A and the rest on side B.
pub fn record() -> FakeBridgeHost {
    let mut page = page();
    page.head.rating = BridgeAlbumRating::Stars { mine: Some(BridgeStars::Four), raters: None };
    let mut side_a = page.track_list.track_groups.remove(0).tracks;
    let side_b = side_a.split_off(5);
    let side = |letter: &str, mut tracks: Vec<BridgeTrack>| {
        for (track, number) in tracks.iter_mut().zip(1..) {
            track.position_text = number.to_string();
        }
        BridgeTrackGroup {
            heading: Some(BridgeSideHeading::Sided { side_letter: letter.into() }),
            tracks,
            total_duration: None,
            second_column_start: None,
        }
    };
    page.track_list.track_groups = vec![side("A", side_a), side("B", side_b)];
    showing(page)
}

/// [`library`] with the person's playlists.
pub fn library_with_playlists() -> FakeBridgeHost {
    let mut library = library_showing(page());
    playlists::give(&mut library);
    FakeBridgeHost::with_library(library)
}

/// The main window's library with the person's playlists and the page of its open album, where
/// the person rated the first track five stars, the fourth four and the seventh three.
pub fn rated_library() -> FakeBridgeHost {
    rated_as(BridgeAlbumRating::Stars { mine: None, raters: None })
}

/// [`rated_library`] with the album rated as `rating`, under whose rating system each track is
/// rated too: under Heart the person hearted the tracks that they gave stars under Stars.
pub fn rated_as(rating: BridgeAlbumRating) -> FakeBridgeHost {
    let mut page = page();
    for (track, number) in page.track_list.track_groups[0].tracks.iter_mut().zip(1..) {
        let mine = match number {
            1 => Some(BridgeStars::Five),
            4 => Some(BridgeStars::Four),
            7 => Some(BridgeStars::Three),
            _ => None,
        };
        track.rating = match rating {
            BridgeAlbumRating::Stars { .. } => BridgeTrackRating::Stars { mine },
            BridgeAlbumRating::Heart { .. } => BridgeTrackRating::Heart { hearted: mine.is_some() },
            BridgeAlbumRating::Hidden => BridgeTrackRating::Hidden,
        };
    }
    page.head.rating = rating;
    let mut library = library_showing(page);
    playlists::give(&mut library);
    FakeBridgeHost::with_library(library)
}

/// Four stars of the person's on the album, which Ana gave five.
pub fn stars_of_two() -> BridgeAlbumRating {
    BridgeAlbumRating::Stars {
        mine: Some(BridgeStars::Four),
        raters: Some(vec![
            BridgeRater::You,
            BridgeRater::Member { name: "Ana".into(), stars: BridgeStars::Five },
        ]),
    }
}

/// The person's heart on the album, which Ana hearted too.
pub fn hearts_of_two() -> BridgeAlbumRating {
    BridgeAlbumRating::Heart {
        hearted: true,
        hearters: Some(vec![BridgeHearter::You, BridgeHearter::Member { name: "Ana".into() }]),
    }
}

/// [`library`] where the person can save the playing track in one of three formats and can
/// add a fourth.
pub fn saving_a_track() -> FakeBridgeHost {
    let mut library = library_showing(page());
    save_as::save_in_formats_and_add(&mut library);
    library.album_writes.suggested_name = Some(Ok("04 Low Tide Hours".into()));
    FakeBridgeHost::with_library(library)
}

/// Has `library` read `gallery` for the picture of release `release_id` that `focus` names.
fn answer_gallery(
    library: &mut FakeLibrary,
    release_id: &str,
    focus: Option<BridgeCoverKey>,
    gallery: BridgeReleaseGallery,
) {
    let galleries = Arc::get_mut(&mut library.galleries).expect("no session reads the galleries");
    let request = BridgeReleaseGalleryRequest { release_id: release_id.into(), focus };
    galleries.set(request, vec![Ok(Some(gallery))]);
}

fn showing(page: AlbumDetail) -> FakeBridgeHost {
    FakeBridgeHost::with_library(library_showing(page))
}

fn library_showing(page: AlbumDetail) -> FakeLibrary {
    showing_in(main_window::library(), page)
}

/// `library` with `page` as its open album's.
fn showing_in(mut library: FakeLibrary, page: AlbumDetail) -> FakeLibrary {
    library.albums.page = Some(Arc::new(page));
    library
}

/// The page of [`LOW_TIDE_HOURS`], whose release shows data from Discogs and whose fourth
/// track plays.
pub(crate) fn page() -> AlbumDetail {
    let mut page = page_of(LOW_TIDE_HOURS, &TRACKS, Some(5));
    let address = "https://www.discogs.com/release/1";
    page.release.discogs_page = Some(address.parse().expect("a fixed address parses"));
    page.choices.releases[0].holds_current_track = true;
    for track in &mut page.track_list.track_groups[0].tracks {
        if track.id == PLAYING_TRACK_ID {
            track.current = Some(BridgeCurrentTrackState::Playing);
        }
    }
    page
}

/// The page of `album`, one CD with the `tracks` of those titles and lengths in seconds, listed
/// in two columns from `second_column_start` on.
fn page_of(
    album: GridAlbum,
    tracks: &[(&str, u64)],
    second_column_start: Option<u32>,
) -> AlbumDetail {
    let GridAlbum { id, release_id, .. } = album;
    let mut album = main_window::grid_album(album);
    let artist = &mut album.artist_line.names[0];
    artist.link = Some(BridgePersonLink::Artist { id: "artist-mara-quill".into() });
    let cover = album.cover.clone();
    let name = BridgeReleaseName::Named { name: "CD".into() };
    let tracks = tracks.iter().zip(1..).map(|(&(title, seconds), number)| BridgeTrack {
        id: format!("track-{number}"),
        title: title.into(),
        duration_clock: BridgeDurationClock::of_length(seconds * 1000),
        display_artist: None,
        position_text: number.to_string(),
        rating: BridgeTrackRating::Stars { mine: None },
        current: None,
    });
    let mut page = fake_album_page(id, release_id);
    page.release.name = name.clone();
    page.release.cover = cover;
    page.choices.releases[0].name = name;
    let rating = BridgeAlbumRating::Stars { mine: None, raters: None };
    page.head = BridgeAlbumHead { album, rating };
    page.track_list.track_groups = vec![BridgeTrackGroup {
        heading: None,
        tracks: tracks.collect(),
        total_duration: None,
        second_column_start,
    }];
    page
}
