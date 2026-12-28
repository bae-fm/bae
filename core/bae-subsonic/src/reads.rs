//! What the Subsonic server reads of the library: its own fragments over the
//! domains' fragments, selecting the columns its answers carry, and one read
//! for each endpoint. A Subsonic album is a release, a song a track and an
//! artist one the library's artist list shows.

use bae_store::list_windows::sql_bound;
use bae_store::{DbError, ListPage, Store};
use bae_util::search_text::search_pattern;
use bae_views::LibrarySearchQuery;

// Each release of `keys` as a Subsonic album: its album, its place among its
// album's releases, its album's title and credits, the year it shows, when it
// was added, how many tracks it has and how long they play, its cover's version
// and its catalog records. Each release is read once, however many rows a
// statement joins to it.
coven::fragment!(
    SubsonicAlbum with keys(release_id TEXT) {
        album_release_id: String,
        album_album_id: sql,
        album_order: sql,
        album_title: String,
        album_credits: Option<String>,
        shown_year: Option<i64>,
        album_created_at: String,
        track_count: i64,
        total_duration: i64,
        cover_version: Option<String>,
        records: String,
    },
    r#"
    WITH shown AS MATERIALIZED (
        SELECT release.release_id AS album_release_id, release.album_id AS album_album_id,
               release.album_order, release.album_title, release.album_credits,
               release.shown_year, release.created_at AS album_created_at, release.track_count,
               release.total_duration, release.cover_version, described.records
        FROM (SELECT DISTINCT keys.release_id FROM keys) AS asked
        CROSS JOIN @bae_records::records::release_fragments::Release AS release
                ON release.release_id = asked.release_id
        CROSS JOIN @bae_records::records::fragments::ReleaseRecords AS described
                ON described.records_release_id = release.release_id
    )
    SELECT shown.album_release_id, shown.album_album_id, shown.album_order, shown.album_title,
           shown.album_credits, shown.shown_year, shown.album_created_at, shown.track_count,
           shown.total_duration, shown.cover_version, shown.records
    FROM shown
"#
);

// Each track's stored audio as a Subsonic song states it: its rate, depth
// and channels, the silence bae generates before it, and its segments, each
// with its role, first and end sample, and the name, size and container of
// its release file, none for a file the library doesn't hold.
coven::fragment!(
    SubsonicSongAudio {
        struct SubsonicSegmentFile {
            size: u64,
            container: Option<String>,
            name: String,
        }
        struct SubsonicSegment {
            role: String,
            release_file: Option<SubsonicSegmentFile>,
            start_sample: u64,
            end_sample: Option<u64>,
        }
        song_audio_track_id: sql,
        sample_rate: std::num::NonZeroU32,
        bits_per_sample: Option<std::num::NonZeroU32>,
        channels: std::num::NonZeroU32,
        generated_pregap_samples: Option<u64>,
        segments: json<Vec<SubsonicSegment>>,
    },
    r#"
    SELECT audio.format_track_id AS song_audio_track_id, audio.sample_rate,
           audio.bits_per_sample, audio.channels, audio.generated_pregap_samples,
           audio.segments
    FROM @bae_records::records::track_audio::StoredAudioFormat AS audio
"#
);

// Each track of `keys` as a Subsonic song: its release, title, length, when
// it was added, its number among its medium's tracks and its disc, the credits
// it shows, and its stored audio, none for a track that stores no audio. The
// tracks' releases are numbered once, before the songs.
coven::fragment!(
    SubsonicSong with keys(track_id TEXT) {
        song_track_id: String,
        song_release_id: sql,
        song_position: sql,
        duration_ms: u64,
        number: u32,
        disc: Option<u32>,
        shown_credits: Option<String>,
    },
    r#"
    WITH numbers AS MATERIALIZED (
        SELECT numbered.*
        FROM @bae_records::records::track_fragments::TrackNumbers(
            releases: (SELECT DISTINCT placed.release_id
                       FROM keys
                       CROSS JOIN @bae_records::records::track_fragments::Track AS placed
                               ON placed.track_id = keys.track_id)) AS numbered
    )
    SELECT track.track_id AS song_track_id, track.release_id AS song_release_id,
           track.position AS song_position, track.title, track.duration_ms,
           track.created_at AS song_created_at, numbers.number,
           numbers.disc, track.shown_credits, audio.*
    FROM keys
    CROSS JOIN @bae_records::records::track_fragments::Track AS track
            ON track.track_id = keys.track_id
    JOIN numbers ON numbers.numbered_track_id = track.track_id
    LEFT JOIN @crate::reads::SubsonicSongAudio AS audio
           ON audio.song_audio_track_id = track.track_id
"#
);

// Each artist of `keys` that the artist list shows as a Subsonic artist: its
// name, its MusicBrainz id, its image's version, and how many releases the
// albums that credit it hold, counted once for each artist.
coven::fragment!(
    SubsonicArtist with keys(person_id TEXT) {
        artist_person_id: String,
        image_version: Option<String>,
        release_count: i64,
    },
    r#"
    WITH credited AS MATERIALIZED (
        SELECT keys.person_id, COUNT(*) AS release_count
        FROM keys
        CROSS JOIN @bae_views::fragments::AlbumPersonLink AS link
                ON link.person_id = keys.person_id
        CROSS JOIN @bae_records::records::fragments::ReleaseAlbum AS held
                ON held.album_id = link.album_id
        GROUP BY keys.person_id
    )
    SELECT listing.person_id AS artist_person_id, person.name, person.musicbrainz_artist_id,
           image.version AS image_version, COALESCE(credited.release_count, 0) AS release_count
    FROM keys
    CROSS JOIN @bae_views::fragments::ArtistListing AS listing
            ON listing.person_id = keys.person_id
    JOIN @bae_records::records::browse_fragments::PersonRecord AS person
      ON person.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
    LEFT JOIN credited ON credited.person_id = listing.person_id
"#
);

// Every artist the artist list shows, in name order, ties going by id.
coven::read!(
    EveryArtist,
    r#"
    SELECT artist.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @crate::reads::SubsonicArtist(
        keys: (SELECT everyone.person_id
               FROM @bae_views::fragments::ArtistListing AS everyone)) AS artist
      ON artist.artist_person_id = listing.person_id
    ORDER BY listing.name_sort_key, listing.person_id
"#
);

// The artist `artist` with each release of the albums that credit it, in its
// page's order (by year, an unknown year after every year, then by title and
// album), each album's releases in their album's order. The artist list shows
// only artists whose credits show an album, and every album holds a release
// (§2.1), so no row means the list doesn't show the artist.
coven::read!(
    ArtistAlbums(artist: String),
    r#"
    SELECT artist.*, album.*
    FROM @crate::reads::SubsonicArtist(keys: (SELECT :artist AS person_id)) AS artist
    JOIN @bae_views::fragments::AlbumPersonLink AS link
      ON link.person_id = artist.artist_person_id
    JOIN @crate::reads::SubsonicAlbum(
        keys: (SELECT held.release_id
               FROM @bae_views::fragments::AlbumPersonLink AS credited
               CROSS JOIN @bae_records::records::release_fragments::Release AS held
                       ON held.album_id = credited.album_id
               WHERE credited.person_id = :artist)) AS album
      ON album.album_album_id = link.album_id
    ORDER BY link.sort_year, link.title_sort_key, link.album_id,
             album.album_order, album.album_release_id
"#
);

// The releases of the library as albums, the `limit` from the place `offset`,
// one read for each order that a client names. Each picks the page's releases
// first, all but the random one through an index in its order, and reads what
// an album shows for those alone.

// By album title in the device's name order, then by when each was added. The
// index names the title twice, as `storage.sql` says.
coven::read!(
    AlbumsByTitle(offset: i64, limit: i64),
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listed.release_id, listed.album_title_sort_key, listed.created_at
        FROM @bae_views::fragments::ReleaseListing AS listed
        ORDER BY listed.album_title_sort_key, listed.album_title_sort_key,
                 listed.created_at, listed.release_id
        LIMIT :limit OFFSET :offset)
    SELECT album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
    ORDER BY picked.album_title_sort_key, picked.created_at, picked.release_id
"#
);

// The latest added first.
coven::read!(
    NewestAlbums(offset: i64, limit: i64),
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listed.release_id, listed.created_at
        FROM @bae_views::fragments::ReleaseListing AS listed
        ORDER BY listed.sort_added_back, listed.created_at, listed.release_id
        LIMIT :limit OFFSET :offset)
    SELECT album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
    ORDER BY picked.created_at DESC, picked.release_id
"#
);

// Those whose shown year is from `low` to `high`, by that year up, then by when
// each was added.
coven::read!(
    AlbumsByYear(low: i64, high: i64, offset: i64, limit: i64),
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listed.release_id, listed.shown_year, listed.created_at
        FROM @bae_views::fragments::ReleaseListing AS listed
        WHERE listed.shown_year BETWEEN :low AND :high
        ORDER BY listed.shown_year, listed.created_at, listed.release_id
        LIMIT :limit OFFSET :offset)
    SELECT album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
    ORDER BY picked.shown_year, picked.created_at, picked.release_id
"#
);

// The same by that year down.
coven::read!(
    AlbumsByYearBack(low: i64, high: i64, offset: i64, limit: i64),
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listed.release_id, listed.shown_year_back, listed.created_at
        FROM @bae_views::fragments::ReleaseListing AS listed
        WHERE listed.shown_year_back BETWEEN -:high AND -:low
        ORDER BY listed.shown_year_back, listed.created_at, listed.release_id
        LIMIT :limit OFFSET :offset)
    SELECT album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
    ORDER BY picked.shown_year_back, picked.created_at, picked.release_id
"#
);

// In an order no two reads share.
coven::read!(
    AlbumsAtRandom(offset: i64, limit: i64),
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listed.release_id, random() AS by_chance
        FROM @bae_views::fragments::ReleaseListing AS listed
        ORDER BY by_chance
        LIMIT :limit OFFSET :offset)
    SELECT album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
    ORDER BY picked.by_chance
"#
);

// The release `release` as an album, with each of its tracks as a song in
// playing order: one row with no song for a release with no track, and no
// row for a release the library does not hold.
coven::read!(
    AlbumSongs(release: String),
    r#"
    SELECT album.*, song.*
    FROM @crate::reads::SubsonicAlbum(keys: (SELECT :release AS release_id)) AS album
    LEFT JOIN @crate::reads::SubsonicSong(
                  keys: (SELECT track.track_id
                         FROM @bae_records::records::track_fragments::Track AS track
                         WHERE track.release_id = :release)) AS song
           ON song.song_release_id = album.album_release_id
    ORDER BY song.song_position, song.song_track_id
"#
);

// The track `track` as a song, with its release as an album; no row for a
// track the library does not hold.
coven::read!(
    OneSong(track: String),
    r#"
    SELECT song.*, album.*
    FROM @crate::reads::SubsonicSong(keys: (SELECT :track AS track_id)) AS song
    JOIN @crate::reads::SubsonicAlbum(
        keys: (SELECT placed.release_id
               FROM @bae_records::records::track_fragments::Track AS placed
               WHERE placed.track_id = :track)) AS album
      ON album.album_release_id = song.song_release_id
"#
);

// The release of the track `track`; no row for a track the library does not
// hold.
coven::read!(
    TrackRelease(track: String),
    r#"
    SELECT track.release_id
    FROM @bae_records::records::track_fragments::Track AS track
    WHERE track.track_id = :track
"#
);

// The artists the artist list shows that library search finds for the search
// pattern `pattern`, in name order, ties going by id: the `limit` from the
// place `offset`, each with its place among them, from 1.
coven::fragment!(
    FoundArtists(pattern: String, offset: i64, limit: i64) { place: sql },
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listing.person_id, listing.name_sort_key
        FROM @bae_views::fragments::ArtistListing AS listing
        WHERE listing.person_id IN (
            SELECT matched.person_id
            FROM @bae_views::album_search::ArtistsFound(pattern: :pattern) AS matched)
        ORDER BY listing.name_sort_key, listing.person_id
        LIMIT :limit OFFSET :offset
    )
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           artist.*
    FROM picked
    JOIN @crate::reads::SubsonicArtist(keys: (SELECT picked.person_id FROM picked)) AS artist
      ON artist.artist_person_id = picked.person_id
"#
);

// Every artist the artist list shows, in name order, ties going by id: the
// `limit` from the place `offset`, each with its place among them, from 1.
coven::fragment!(
    ListedArtists(offset: i64, limit: i64) { place: sql },
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listing.person_id, listing.name_sort_key
        FROM @bae_views::fragments::ArtistListing AS listing
        ORDER BY listing.name_sort_key, listing.person_id
        LIMIT :limit OFFSET :offset
    )
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           artist.*
    FROM picked
    JOIN @crate::reads::SubsonicArtist(keys: (SELECT picked.person_id FROM picked)) AS artist
      ON artist.artist_person_id = picked.person_id
"#
);

// The releases of the albums that library search finds for the search pattern
// `pattern`, in album title order, ties going by album, each album's releases
// in its order: the `limit` from the place `offset`, each with its place among
// them, from 1. The albums come from walking the album list's title index
// ([`AlbumsFoundByTitle`](bae_views::album::search_albums)), so the page stops
// at its limit instead of sorting every album the search finds.
coven::fragment!(
    FoundAlbums(pattern: String, offset: i64, limit: i64) { place: sql },
    r#"
    WITH picked AS MATERIALIZED (
        SELECT titled.searched_title_key AS title_sort_key,
               titled.searched_album_id AS album_id, held.album_order, held.release_id
        FROM @bae_views::album::search_albums::AlbumsFoundByTitle(pattern: :pattern) AS titled
        CROSS JOIN @bae_records::records::release_fragments::Release AS held
                ON held.album_id = titled.searched_album_id
        ORDER BY titled.searched_title_key, titled.searched_album_id, held.album_order,
                 held.release_id
        LIMIT :limit OFFSET :offset
    )
    SELECT ROW_NUMBER() OVER (
               ORDER BY picked.title_sort_key, picked.album_id, picked.album_order,
                        picked.release_id) AS place,
           album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
"#
);

// The releases of every album the album grid lists, in album title order,
// ties going by album, each album's releases in its order: the `limit` from
// the place `offset`, each with its place among them, from 1.
coven::fragment!(
    ListedAlbums(offset: i64, limit: i64) { place: sql },
    r#"
    WITH picked AS MATERIALIZED (
        SELECT listing.title_sort_key, listing.album_id, held.album_order, held.release_id
        FROM @bae_views::fragments::AlbumListing AS listing
        CROSS JOIN @bae_records::records::release_fragments::Release AS held
                ON held.album_id = listing.album_id
        ORDER BY listing.title_sort_key, listing.album_id, held.album_order, held.release_id
        LIMIT :limit OFFSET :offset
    )
    SELECT ROW_NUMBER() OVER (
               ORDER BY picked.title_sort_key, picked.album_id, picked.album_order,
                        picked.release_id) AS place,
           album.*
    FROM picked
    JOIN @crate::reads::SubsonicAlbum(keys: (SELECT picked.release_id FROM picked)) AS album
      ON album.album_release_id = picked.release_id
"#
);

// The tracks library search finds for the search pattern `pattern`, in title
// order, ties going by id: the `limit` from the place `offset`, each with its
// place among them, from 1, and its release as an album. The tracks come from
// walking the search entries' title index
// ([`TracksFoundByTitle`](bae_views::library_search)), so the page stops at
// its limit instead of sorting every track the search finds.
coven::fragment!(
    FoundSongs(pattern: String, offset: i64, limit: i64) { place: sql },
    r#"
    WITH picked AS MATERIALIZED (
        SELECT found.track_id, found.title_sort_key
        FROM @bae_views::library_search::TracksFoundByTitle(pattern: :pattern) AS found
        ORDER BY found.title_sort_key, found.track_id
        LIMIT :limit OFFSET :offset
    )
    SELECT ROW_NUMBER() OVER (ORDER BY picked.title_sort_key, picked.track_id) AS place,
           song.*, album.*
    FROM picked
    JOIN @crate::reads::SubsonicSong(keys: (SELECT picked.track_id FROM picked)) AS song
      ON song.song_track_id = picked.track_id
    JOIN @crate::reads::SubsonicAlbum(
        keys: (SELECT placed.release_id
               FROM picked
               CROSS JOIN @bae_records::records::track_fragments::Track AS placed
                       ON placed.track_id = picked.track_id)) AS album
      ON album.album_release_id = song.song_release_id
"#
);

// Every track, in title order, ties going by id: the `limit` from the place
// `offset`, each with its place among them, from 1, and its release as an
// album.
coven::fragment!(
    ListedSongs(offset: i64, limit: i64) { place: sql },
    r#"
    WITH picked AS MATERIALIZED (
        SELECT entry.track_id, entry.title_sort_key
        FROM @bae_views::fragments::TrackTitleEntry AS entry
        ORDER BY entry.title_sort_key, entry.track_id
        LIMIT :limit OFFSET :offset
    )
    SELECT ROW_NUMBER() OVER (ORDER BY picked.title_sort_key, picked.track_id) AS place,
           song.*, album.*
    FROM picked
    JOIN @crate::reads::SubsonicSong(keys: (SELECT picked.track_id FROM picked)) AS song
      ON song.song_track_id = picked.track_id
    JOIN @crate::reads::SubsonicAlbum(
        keys: (SELECT placed.release_id
               FROM picked
               CROSS JOIN @bae_records::records::track_fragments::Track AS placed
                       ON placed.track_id = picked.track_id)) AS album
      ON album.album_release_id = song.song_release_id
"#
);

// What a search for the search pattern `pattern` lists, each kind its own page
// ([`FoundArtists`], [`FoundAlbums`], [`FoundSongs`]). The places are those
// any kind lists, and the row of each place holds each kind's row at that
// place, none for a kind that lists fewer.
coven::read!(
    Search(
        pattern: String,
        artist_offset: i64,
        artist_limit: i64,
        album_offset: i64,
        album_limit: i64,
        song_offset: i64,
        song_limit: i64,
    ),
    r#"
    SELECT artist.*, album.*, song.*
    FROM (SELECT listed.place
          FROM @crate::reads::FoundArtists(
                   pattern: :pattern, offset: :artist_offset, limit: :artist_limit) AS listed
          UNION
          SELECT listed.place
          FROM @crate::reads::FoundAlbums(
                   pattern: :pattern, offset: :album_offset, limit: :album_limit) AS listed
          UNION
          SELECT listed.place
          FROM @crate::reads::FoundSongs(
                   pattern: :pattern, offset: :song_offset, limit: :song_limit) AS listed)
         AS slot
    LEFT JOIN @crate::reads::FoundArtists(
                  pattern: :pattern, offset: :artist_offset, limit: :artist_limit) AS artist
           ON artist.place = slot.place
    LEFT JOIN @crate::reads::FoundAlbums(
                  pattern: :pattern, offset: :album_offset, limit: :album_limit) AS album
           ON album.place = slot.place
    LEFT JOIN @crate::reads::FoundSongs(
                  pattern: :pattern, offset: :song_offset, limit: :song_limit) AS song
           ON song.place = slot.place
    ORDER BY slot.place
"#
);

// What a search with no pattern lists: every artist, album and song, each
// kind its own page ([`ListedArtists`], [`ListedAlbums`], [`ListedSongs`]),
// in rows as [`Search`] has them.
coven::read!(
    SearchEverything(
        artist_offset: i64,
        artist_limit: i64,
        album_offset: i64,
        album_limit: i64,
        song_offset: i64,
        song_limit: i64,
    ),
    r#"
    SELECT artist.*, album.*, song.*
    FROM (SELECT listed.place
          FROM @crate::reads::ListedArtists(offset: :artist_offset, limit: :artist_limit)
               AS listed
          UNION
          SELECT listed.place
          FROM @crate::reads::ListedAlbums(offset: :album_offset, limit: :album_limit)
               AS listed
          UNION
          SELECT listed.place
          FROM @crate::reads::ListedSongs(offset: :song_offset, limit: :song_limit)
               AS listed)
         AS slot
    LEFT JOIN @crate::reads::ListedArtists(offset: :artist_offset, limit: :artist_limit)
              AS artist
           ON artist.place = slot.place
    LEFT JOIN @crate::reads::ListedAlbums(offset: :album_offset, limit: :album_limit)
              AS album
           ON album.place = slot.place
    LEFT JOIN @crate::reads::ListedSongs(offset: :song_offset, limit: :song_limit)
              AS song
           ON song.place = slot.place
    ORDER BY slot.place
"#
);

/// The order a list of albums runs in, and the albums it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlbumOrder {
    /// By album title, then by when each release was added.
    Title,
    /// Latest added first.
    Newest,
    /// The releases whose year is from `from` to `to`, running from `from`
    /// to `to`, which counts down when `from` is the later year.
    Years { from: i64, to: i64 },
    /// In an order no two reads share.
    Random,
}

/// The page of each kind a search lists.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SearchPages {
    pub(crate) artists: ListPage,
    pub(crate) albums: ListPage,
    pub(crate) songs: ListPage,
}

/// What a search lists: a page of each kind, each song with its release as
/// an album.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) artists: Vec<SubsonicArtist>,
    pub(crate) albums: Vec<SubsonicAlbum>,
    pub(crate) songs: Vec<(SubsonicSong, SubsonicAlbum)>,
}

impl Found {
    /// What a search's rows list, each row holding the artist, album and
    /// song at one place, none for a kind that lists fewer.
    fn of(
        rows: impl Iterator<
            Item = (
                Option<SubsonicArtist>,
                Option<SubsonicAlbum>,
                Option<(SubsonicSong, SubsonicAlbum)>,
            ),
        >,
    ) -> Self {
        let mut found = Self::default();
        for (artist, album, song) in rows {
            found.artists.extend(artist);
            found.albums.extend(album);
            found.songs.extend(song);
        }
        found
    }
}

/// Every artist the artist list shows, in name order.
pub(crate) async fn every_artist(store: &Store) -> Result<Vec<SubsonicArtist>, DbError> {
    let rows = store.read_rows(EveryArtistParams {}).await?;
    Ok(rows.into_iter().map(|row| row.artist).collect())
}

/// The artist `person_id` with the releases of the albums that credit it, in
/// its page's order; `None` when the artist list doesn't show it.
pub(crate) async fn artist_albums(
    store: &Store,
    person_id: &str,
) -> Result<Option<(SubsonicArtist, Vec<SubsonicAlbum>)>, DbError> {
    let rows = store.read_rows(ArtistAlbumsParams { artist: person_id.to_owned() }).await?;
    let mut rows = rows.into_iter().peekable();
    let Some(first) = rows.peek() else {
        return Ok(None);
    };
    let artist = first.artist.clone();
    Ok(Some((artist, rows.map(|row| row.album).collect())))
}

/// The page `page` of the releases of the albums the grid lists, in the
/// order `order` names.
pub(crate) async fn album_list(
    store: &Store,
    order: AlbumOrder,
    page: ListPage,
) -> Result<Vec<SubsonicAlbum>, DbError> {
    let (offset, limit) = (sql_bound(page.offset), sql_bound(page.limit));
    macro_rules! albums {
        ($statement:expr) => {
            store.read_rows($statement).await?.into_iter().map(|row| row.album).collect()
        };
    }
    Ok(match order {
        AlbumOrder::Title => albums!(AlbumsByTitleParams { offset, limit }),
        AlbumOrder::Newest => albums!(NewestAlbumsParams { offset, limit }),
        AlbumOrder::Years { from, to } if from <= to => {
            albums!(AlbumsByYearParams { low: from, high: to, offset, limit })
        }
        AlbumOrder::Years { from, to } => {
            albums!(AlbumsByYearBackParams { low: to, high: from, offset, limit })
        }
        AlbumOrder::Random => albums!(AlbumsAtRandomParams { offset, limit }),
    })
}

/// The release `release_id` as an album with its tracks as songs in playing
/// order; `None` when the library holds no such release.
pub(crate) async fn album_songs(
    store: &Store,
    release_id: &str,
) -> Result<Option<(SubsonicAlbum, Vec<SubsonicSong>)>, DbError> {
    let rows = store.read_rows(AlbumSongsParams { release: release_id.to_owned() }).await?;
    let mut rows = rows.into_iter().peekable();
    let Some(first) = rows.peek() else {
        return Ok(None);
    };
    let album = first.album.clone();
    // A release with no track reads as one row with no song.
    Ok(Some((album, rows.filter_map(|row| row.song).collect())))
}

/// The track `track_id` as a song with its release as an album; `None` when
/// the library holds no such track.
pub(crate) async fn one_song(
    store: &Store,
    track_id: &str,
) -> Result<Option<(SubsonicSong, SubsonicAlbum)>, DbError> {
    let rows = store.read_rows(OneSongParams { track: track_id.to_owned() }).await?;
    Ok(rows.into_iter().next().map(|row| (row.song, row.album)))
}

/// What a search for `query` lists, the whole library for no query: the
/// page `pages` names of each kind.
pub(crate) async fn search(
    store: &Store,
    query: Option<&LibrarySearchQuery>,
    pages: SearchPages,
) -> Result<Found, DbError> {
    let SearchPages { artists, albums, songs } = pages;
    let found = match query {
        Some(query) => {
            let statement = SearchParams {
                pattern: search_pattern(query.as_str()),
                artist_offset: sql_bound(artists.offset),
                artist_limit: sql_bound(artists.limit),
                album_offset: sql_bound(albums.offset),
                album_limit: sql_bound(albums.limit),
                song_offset: sql_bound(songs.offset),
                song_limit: sql_bound(songs.limit),
            };
            Found::of(store.read_rows(statement).await?.into_iter().map(|row| {
                (
                    row.artist.map(|listed| listed.artist),
                    row.album.map(|listed| listed.album),
                    row.song.map(|listed| (listed.song, listed.album)),
                )
            }))
        }
        None => {
            let statement = SearchEverythingParams {
                artist_offset: sql_bound(artists.offset),
                artist_limit: sql_bound(artists.limit),
                album_offset: sql_bound(albums.offset),
                album_limit: sql_bound(albums.limit),
                song_offset: sql_bound(songs.offset),
                song_limit: sql_bound(songs.limit),
            };
            Found::of(store.read_rows(statement).await?.into_iter().map(|row| {
                (
                    row.artist.map(|listed| listed.artist),
                    row.album.map(|listed| listed.album),
                    row.song.map(|listed| (listed.song, listed.album)),
                )
            }))
        }
    };
    Ok(found)
}

/// The release of the track `track_id`; `None` when the library holds no
/// such track.
pub(crate) async fn track_release(
    store: &Store,
    track_id: &str,
) -> Result<Option<String>, DbError> {
    let rows = store.read_rows(TrackReleaseParams { track: track_id.to_owned() }).await?;
    Ok(rows.into_iter().next().map(|row| row.release_id))
}
