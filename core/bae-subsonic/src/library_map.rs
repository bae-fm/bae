//! Mapping Subsonic's read rows onto the Subsonic response DTOs.
//!
//! A Subsonic album is a bae *release* (a specific pressing), so an album's
//! songs, cover and audio all come from one release. Each endpoint reads what
//! it answers in one read of [`crate::reads`], and these helpers turn the
//! rows it read into an `AlbumID3`, a `Child` or an `ArtistID3`.

use bae_catalogs::catalog::Catalog;
use bae_records::credits::LibraryCredit;
use bae_records::records::read::{credits_from_json, records_of_json};
use bae_types::track_audio::DbAudioSegmentRole;
use bae_util::audio_container::AudioContainer;
use bae_util::timestamp::StoredTimestamp as _;

use crate::error::SubError;
use crate::id::SubId;
use crate::model::{
    album_wire_id, artist_wire_id, track_wire_id, AlbumId3, ArtistId3, Child, CreditedArtist,
};
use crate::reads::{SubsonicAlbum, SubsonicArtist, SubsonicSong, SubsonicSongAudio};

/// A library error is opaque to a Subsonic client — surface it as a generic
/// error (code 0) carrying the message.
pub(crate) fn lib_err(error: impl std::fmt::Display) -> SubError {
    SubError::generic(error.to_string())
}

/// The error for a value of the row of `what` that the library holds in a
/// form no answer can state.
fn unreadable(what: &str, id: &str) -> SubError {
    SubError::generic(format!("the {what} of {id} is unreadable"))
}

/// A length in milliseconds as the whole seconds Subsonic states. Any `u64`
/// count of milliseconds, divided by 1000, fits in an `i64`.
fn whole_seconds(duration_ms: u64) -> i64 {
    i64::try_from(duration_ms / 1000).expect("u64::MAX / 1000 is below i64::MAX")
}

/// A stored timestamp as the RFC 3339 text Subsonic states.
fn wire_time(stored: &str, what: &str, id: &str) -> Result<String, SubError> {
    bae_util::timestamp::parse_rfc3339(stored)
        .map(|time| time.to_rfc3339())
        .map_err(|_unparsed| unreadable(what, id))
}

/// The credits a credit list column holds; every album and every track shows
/// credits, so a missing list fails.
fn credits(json: Option<&str>, id: &str) -> Result<Vec<LibraryCredit>, SubError> {
    let json = json.ok_or_else(|| unreadable("credits", id))?;
    credits_from_json(json).map_err(lib_err)
}

/// The `AlbumID3` for a release: its album's title and credits, this
/// release's year and cover, and the release's song count and total
/// duration. A `coverArt` id, carrying the cover's version, is advertised
/// only for a release with a stored cover, so a client never fetches art that
/// resolves to "not found". Its MusicBrainz id is the release a MusicBrainz
/// record names, when one does.
pub(crate) fn album_id3(album: &SubsonicAlbum) -> Result<AlbumId3, SubError> {
    let id = &album.album_release_id;
    let credits = credits(album.album_credits.as_deref(), id)?;
    let year = album
        .shown_year
        .map(|year| i32::try_from(year).map_err(|_error| unreadable("year", id)))
        .transpose()?;
    let count =
        |what: &str, value: i64| u64::try_from(value).map_err(|_error| unreadable(what, id));
    let music_brainz_id = records_of_json(&album.records)
        .map_err(lib_err)?
        .iter()
        .filter_map(bae_catalogs::records::ReleaseRecord::release_ref)
        .find(|release| release.catalog() == Catalog::MusicBrainz)
        .map(|release| release.key().to_string());
    Ok(AlbumId3 {
        id: album_wire_id(id),
        name: album.album_title.clone(),
        artist: Some(bae_records::credits::library_line(&credits).plain_text()),
        artist_id: credits.first().map(|credit| artist_wire_id(&credit.artist.id)),
        artists: CreditedArtist::of(&credits),
        cover_art: album
            .cover_version
            .as_ref()
            .map(|version| SubId::Album(id.clone()).cover_art_id(version)),
        song_count: i64::try_from(count("track count", album.track_count)?)
            .expect("a count read from an i64 fits in one"),
        duration: whole_seconds(count("length", album.total_duration)?),
        created: Some(wire_time(&album.album_created_at, "added time", id)?),
        year,
        music_brainz_id,
    })
}

/// What `stream` serves the track `id`, whose audio is `audio`, as,
/// unconverted: the file that plays it whole, as stored; any other track's
/// stream as WAV, whose length is not known until it ends. Its content type,
/// suffix and size. A whole file that the library doesn't hold, or that
/// states no container, fails.
fn served_file(
    id: &str,
    audio: &SubsonicSongAudio,
) -> Result<(String, Option<String>, Option<u64>), SubError> {
    let roles = audio
        .segments
        .iter()
        .map(|segment| {
            DbAudioSegmentRole::from_db_value(&segment.role)
                .ok_or_else(|| unreadable("audio segment role", id))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let parts: Vec<_> = audio.segments.iter().zip(roles).collect();
    let whole = bae_types::resolved_track_audio::whole_file_segment(
        &parts,
        audio.generated_pregap_samples,
        |(segment, role)| (role, segment.start_sample, segment.end_sample),
    );
    match whole {
        Some((segment, _role)) => {
            let file = segment.release_file.as_ref().ok_or_else(|| unreadable("whole file", id))?;
            let container = file
                .container
                .as_deref()
                .ok_or_else(|| unreadable("whole file's container", id))?;
            Ok((
                AudioContainer::from_name(container).http_mime().to_string(),
                bae_records::stored_name::file_extension(&file.name),
                Some(file.size),
            ))
        }
        None => {
            let format = bae_audio_http::wav_stream_format(audio.bits_per_sample);
            Ok((
                format.container().http_mime().to_string(),
                Some(format.extension().to_string()),
                None,
            ))
        }
    }
}

/// The `Child` (song) for `song` on the release `album` is read from, whose
/// `AlbumID3` is `shown`. The album, song and search answers share it so
/// they can't disagree on how a track's format maps to `bitDepth`,
/// `samplingRate` and `channelCount`, or the type, suffix and size of what
/// `stream` serves. Every song stores audio, so one that stores none fails.
fn song(song: &SubsonicSong, album: &SubsonicAlbum, shown: &AlbumId3) -> Result<Child, SubError> {
    let id = &song.song_track_id;
    let credits = credits(song.shown_credits.as_deref(), id)?;
    let audio = song.audio.as_ref().ok_or_else(|| unreadable("audio format", id))?;
    let (content_type, suffix, size) = served_file(id, audio)?;
    Ok(Child {
        id: track_wire_id(id),
        parent: Some(album_wire_id(&album.album_release_id)),
        title: song.title.clone(),
        album: Some(shown.name.clone()),
        artist: Some(bae_records::credits::library_line(&credits).plain_text()),
        track: None,
        year: shown.year,
        cover_art: shown.cover_art.clone(),
        size,
        content_type: Some(content_type),
        suffix,
        duration: whole_seconds(song.duration_ms),
        bit_rate: None,
        disc_number: None,
        created: None,
        album_id: Some(album_wire_id(&album.album_release_id)),
        artist_id: credits.first().map(|credit| artist_wire_id(&credit.artist.id)),
        artists: CreditedArtist::of(&credits),
        // `bits_per_sample` is `None` for a lossy codec, which has no fixed
        // sample depth; OpenSubsonic's required `bitDepth` reports 0 there.
        bit_depth: audio.bits_per_sample.map(|bits| i64::from(bits.get())).unwrap_or(0),
        sampling_rate: i64::from(audio.sample_rate.get()),
        channel_count: i64::from(audio.channels.get()),
        music_brainz_id: shown.music_brainz_id.clone(),
    })
}

/// The `Child` (song) for `song` as its album lists it, on the release
/// `album`, whose `AlbumID3` is `shown`. Its number counts its medium's
/// tracks across the medium's sides, and its disc is its medium's position,
/// stated only for a release of several mediums. A track that credits no one
/// states no `artist`.
pub(crate) fn track_child(
    listed: &SubsonicSong,
    album: &SubsonicAlbum,
    shown: &AlbumId3,
) -> Result<Child, SubError> {
    let id = &listed.song_track_id;
    let mut child = song(listed, album, shown)?;
    child.artist = child.artist.filter(|line| !line.is_empty());
    child.track =
        Some(u32::try_from(listed.medium_track_number).map_err(|_error| unreadable("number", id))?);
    child.disc_number = listed
        .disc
        .map(|disc| u32::try_from(disc).map_err(|_error| unreadable("disc", id)))
        .transpose()?;
    child.created = Some(wire_time(&listed.song_created_at, "added time", id)?);
    Ok(child)
}

/// The `Child` for a `search3` song hit on the release `album`. The fields a
/// search result omits (track number, disc, created) are left out, which the
/// spec allows.
pub(crate) fn search_track_child(
    found: &SubsonicSong,
    album: &SubsonicAlbum,
) -> Result<Child, SubError> {
    song(found, album, &album_id3(album)?)
}

/// The `ArtistID3` for an artist, whose album total counts its releases (a
/// Subsonic album is a release). Its `coverArt` names the artist's own image,
/// at that image's version.
pub(crate) fn artist_id3(artist: &SubsonicArtist) -> Result<ArtistId3, SubError> {
    let id = &artist.artist_person_id;
    Ok(ArtistId3 {
        id: artist_wire_id(id),
        name: artist.name.clone(),
        album_count: artist.release_count,
        cover_art: artist
            .image_version
            .as_ref()
            .map(|version| SubId::Artist(id.clone()).cover_art_id(version)),
        music_brainz_id: artist.musicbrainz_artist_id.clone(),
    })
}
