//! The state a debug UI test opens the app on, written straight into the
//! library's tables the way the Rust tests seed theirs: no folder scan, no
//! identification, no import.
//!
//! A phone's library holds the albums and the album playing. The watched
//! folders are the desktop's: a phone has no import list.

use super::*;
use bae_records::{
    DbAlbum, DbAlbumArtist, DbArtist, DbRelease, DbTrack, NewCover, NewCoverPicture, SeededAlbum,
};

#[cfg(desktop)]
mod import_list;
mod other_device;
mod playing;
mod track_files;
#[cfg(desktop)]
pub use import_list::{
    FixtureCandidate, FixtureCandidateState, FixtureWatchedFolder, FIXTURE_IMPORT_FAILURE,
    FIXTURE_LOOKUP_FAILURE,
};
#[cfg(feature = "other-device-staging")]
pub use other_device::OtherDeviceStaging;
pub use other_device::{FixtureOtherDevice, FixtureOtherDeviceAlbum};
pub use playing::{FixturePlaying, FixturePlayingAudio};
pub use track_files::FixtureTrackFile;

/// What a UI test asks its library to hold, read from the JSON file it names.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct LibraryFixture {
    /// The library's albums, in the order they were added, each a second
    /// after the one before it, so a newest-first grid shows the last one on
    /// top.
    pub albums: Vec<FixtureAlbum>,
    /// The folders the library watches, in order, and what the import list
    /// lists under each.
    #[cfg(desktop)]
    pub watched_folders: Vec<FixtureWatchedFolder>,
    /// The album playback is on as the library opens, if any.
    pub playing: Option<FixturePlaying>,
    /// Another of the person's devices, which holds the files of albums of
    /// its own, if any.
    pub other_device: Option<FixtureOtherDevice>,
}

/// One album of a [`LibraryFixture`]: one release of `tracks`, titled in
/// order, credited to `artists`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureAlbum {
    pub title: String,
    /// Who the album is credited to, in credit order: at least one.
    pub artists: Vec<String>,
    pub tracks: Vec<String>,
    /// An image file the release shows as its cover, stored as an import
    /// stores the cover it reads from a folder.
    pub cover: Option<PathBuf>,
}

/// Why a fixture was not written.
#[derive(Error, Debug)]
pub enum LibraryFixtureError {
    #[error("read library fixture {path}: {source}")]
    Read { path: PathBuf, source: std::io::Error },
    #[error("parse library fixture {path}: {source}")]
    Parse { path: PathBuf, source: serde_json::Error },
    #[error("the album {album} of the library fixture credits no artist")]
    NoArtist { album: String },
    #[error("read the cover {path} of the library fixture: {detail}")]
    Cover { path: PathBuf, detail: String },
    #[error("the library fixture does not hold: {0}")]
    Invalid(String),
    #[error(
        "the library fixture names the other device {device}, and this open stages no other device"
    )]
    NoStaging { device: String },
    #[cfg(feature = "other-device-staging")]
    #[error("stage the library fixture's other device: {0}")]
    OtherDevice(String),
    #[error("write library fixture: {0}")]
    Write(#[from] LibraryError),
    #[cfg(desktop)]
    #[error("write library fixture: {0}")]
    WriteCandidate(#[from] bae_import::ImportError),
}

impl LibraryFixture {
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a debug UI test's fixture files, which no library holds"
    )]
    pub fn read(path: &std::path::Path) -> Result<Self, LibraryFixtureError> {
        let bytes = std::fs::read(path)
            .map_err(|source| LibraryFixtureError::Read { path: path.to_path_buf(), source })?;
        serde_json::from_slice(&bytes)
            .map_err(|source| LibraryFixtureError::Parse { path: path.to_path_buf(), source })
    }
}

/// What a fixture's open can stage beyond this device's own library: with
/// the feature that builds it, another of the person's devices, and without
/// it nothing, so a fixture that names another device is refused.
#[cfg(feature = "other-device-staging")]
type Staging = OtherDeviceStaging;
#[cfg(not(feature = "other-device-staging"))]
enum Staging {}

impl LibraryManager {
    /// Write `fixture`, which names no other device, into the library, as
    /// [`Self::write_fixture_staging`] does.
    pub async fn write_fixture(&self, fixture: &LibraryFixture) -> Result<(), LibraryFixtureError> {
        self.write_fixture_on(fixture, None).await
    }

    /// Write `fixture` into the library, staging the other device it names
    /// on `staging`, which the library opened over.
    #[cfg(feature = "other-device-staging")]
    pub async fn write_fixture_staging(
        &self,
        fixture: &LibraryFixture,
        staging: &OtherDeviceStaging,
    ) -> Result<(), LibraryFixtureError> {
        self.write_fixture_on(fixture, Some(staging)).await
    }

    /// Write `fixture` into the library: its albums and the album playing in
    /// one transaction, the playing album added now, the other device's
    /// albums before it, the last album before those and each a second
    /// before the next, one artist row per distinct name; then its other
    /// device, which writes its albums and syncs them here, on `staging`;
    /// then its watched folders, each write the one the scan or
    /// identification makes; then where playback resumes.
    async fn write_fixture_on(
        &self,
        fixture: &LibraryFixture,
        staging: Option<&Staging>,
    ) -> Result<(), LibraryFixtureError> {
        let now = bae_store::utc_now(self.clock.as_ref());
        let other_albums = fixture.other_device.as_ref().map_or(0, |device| device.albums.len());
        let playing = usize::from(fixture.playing.is_some());
        let count = (fixture.albums.len() + other_albums + playing) as i64;
        let added = |index: usize| now - time::Duration::seconds(count - 1 - index as i64);
        let mut artists: Vec<DbArtist> = Vec::new();
        let mut albums = Vec::with_capacity(fixture.albums.len() + playing);
        for (index, album) in fixture.albums.iter().enumerate() {
            albums.push(self.seeded_album(album, added(index), &mut artists).await?);
        }
        let resume = match &fixture.playing {
            Some(playing) => {
                let (album, track_id) = self
                    .seeded_playing_album(
                        playing,
                        added(fixture.albums.len() + other_albums),
                        &mut artists,
                    )
                    .await?;
                let release_id = album.release.id.clone();
                albums.push(album);
                Some((release_id, track_id, playing.position_ms))
            }
            None => None,
        };
        // A write that changes nothing is refused, so a fixture of no albums
        // writes none.
        if !albums.is_empty() {
            self.records.insert_seeded_albums(artists, albums).await.map_err(LibraryError::from)?;
        }
        match (&fixture.other_device, staging) {
            (None, _) => {}
            #[cfg(feature = "other-device-staging")]
            (Some(other_device), Some(staging)) => {
                let first = fixture.albums.len();
                self.stage_other_device(other_device, staging, |index| added(first + index))
                    .await?;
            }
            #[cfg(not(feature = "other-device-staging"))]
            (Some(_), Some(staging)) => match *staging {},
            (Some(other_device), None) => {
                return Err(LibraryFixtureError::NoStaging { device: other_device.name.clone() });
            }
        }
        #[cfg(desktop)]
        self.write_fixture_watched_folders(&fixture.watched_folders).await?;
        if let Some((release_id, track_id, position_ms)) = resume {
            self.write_resume_point(&release_id, track_id, Some(position_ms)).await?;
        }
        Ok(())
    }

    /// `album` as the rows its write inserts, added at `added`, with each
    /// artist it credits that `artists` does not hold yet added to it.
    async fn seeded_album(
        &self,
        album: &FixtureAlbum,
        added: time::UtcDateTime,
        artists: &mut Vec<DbArtist>,
    ) -> Result<SeededAlbum, LibraryFixtureError> {
        let credited: Vec<String> =
            album.artists.iter().map(|name| self.fixture_artist(name, added, artists)).collect();
        if credited.is_empty() {
            return Err(LibraryFixtureError::NoArtist { album: album.title.clone() });
        }
        let release_id = self.ids.new_id().to_string();
        let db_album = DbAlbum {
            id: self.ids.new_id().to_string(),
            title: album.title.clone(),
            year: None,
            is_compilation: false,
            created_at: added,
        };
        let credits = credited
            .iter()
            .zip(0..)
            .map(|(artist_id, position)| {
                DbAlbumArtist::new(&coven::UuidIds, &db_album.id, artist_id, position, added)
            })
            .collect();
        // One disc of unstated carrier, its tracks numbered in order.
        let medium = bae_records::DbReleaseMedium::new(
            &coven::UuidIds,
            &release_id,
            std::num::NonZeroU16::MIN,
            bae_types::mediums::ReleaseMedium::one_sided(None),
            added,
        );
        let tracks = album
            .tracks
            .iter()
            .enumerate()
            .map(|(index, title)| DbTrack {
                id: self.ids.new_id().to_string(),
                release_id: release_id.clone(),
                title: title.clone(),
                medium_id: medium.id.clone(),
                side: std::num::NonZeroU8::MIN,
                track_number: std::num::NonZeroU32::new(
                    u32::try_from(index + 1).expect("a fixture album's tracks fit u32"),
                )
                .expect("numbers count from one"),
                duration_ms: 180_000,
                stated_length_ms: None,
                created_at: added,
            })
            .collect();
        let cover = match &album.cover {
            Some(path) => Some(self.fixture_cover(path, &release_id).await?),
            None => None,
        };
        Ok(SeededAlbum {
            credits,
            release: DbRelease {
                id: release_id,
                album_id: db_album.id.clone(),
                release_name: None,
                pressing: bae_types::pressing::Pressing::blank(),

                source_folder_name: None,
                album_loudness_lufs: None,
                album_peak_linear: None,
                created_at: added,
            },
            album: db_album,
            medium,
            tracks,
            cover,
            audio: None,
        })
    }

    /// The id of the artist named `name`: the one `artists` holds, or a new
    /// one added to it.
    fn fixture_artist(
        &self,
        name: &str,
        added: time::UtcDateTime,
        artists: &mut Vec<DbArtist>,
    ) -> String {
        if let Some(artist) = artists.iter().find(|artist| artist.name == name) {
            return artist.id.clone();
        }
        let artist = DbArtist {
            id: self.ids.new_id().to_string(),
            name: name.to_string(),
            sort_name: None,
            discogs_artist_id: None,
            musicbrainz_artist_id: None,
            created_at: added,
        };
        let id = artist.id.clone();
        artists.push(artist);
        id
    }

    /// The cover of `release_id`, read from the image at `path` and resized
    /// as an artist's picture is: the fixture's browse and large copies are
    /// that one small JPEG, and the image is its original.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a debug UI test's fixture files, which no library holds"
    )]
    async fn fixture_cover(
        &self,
        path: &std::path::Path,
        release_id: &str,
    ) -> Result<NewCover, LibraryFixtureError> {
        let failed =
            |detail: String| LibraryFixtureError::Cover { path: path.to_path_buf(), detail };
        let source = path.to_path_buf();
        let bytes = self
            .diagnostics
            .blocking("read a fixture cover", move || {
                let bytes = std::fs::read(&source).map_err(|error| error.to_string())?;
                bae_util::stored_image::stored_jpeg(&bytes)
            })
            .await
            .map_err(|task| failed(task.to_string()))?
            .map_err(failed)?;
        Ok(NewCover {
            release_id: release_id.to_string(),
            picture: NewCoverPicture::Original { bytes: bytes.clone() },
            copies: bae_records::CoverCopies {
                browse: bytes.clone(),
                large: bytes,
                content_type: bae_util::content_type::ContentType::Jpeg,
            },
        })
    }
}

/// The probe of the audio file at `path`, which opens in `place` and closes
/// when the probe ends.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a debug UI test's fixture probes the audio files it wrote, which no library holds"
)]
fn probe_file(
    path: &std::path::Path,
    place: coven::LeasePlace,
) -> Result<bae_audio::ProbeResult, bae_audio::ProbeError> {
    let file = place.open(path).map_err(bae_audio::ProbeError::Io)?;
    bae_audio::probe_audio(file, path)
}

#[cfg(test)]
#[path = "fixture_tests.rs"]
mod tests;
