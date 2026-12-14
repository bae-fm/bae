//! The state a debug UI test opens the app on, written straight into the
//! library's tables the way the Rust tests seed theirs: no folder scan, no
//! identification, no import.
//!
//! A phone's library holds the albums and the album playing. The watched
//! folders are the desktop's: a phone has no import list.

use super::*;
use bae_records::{
    DbAlbum, DbAlbumPerson, DbPerson, DbRelease, DbTrack, NewCover, NewCoverPicture, SeededAlbum,
    SeededRelease, SeededWorks,
};

#[cfg(desktop)]
mod import_list;
mod pictures;
mod playing;
mod silence;
mod track_file;
mod works;
#[cfg(desktop)]
pub use import_list::{
    FixtureCandidate, FixtureCandidateState, FixtureWatchedFolder, FIXTURE_IMPORT_FAILURE,
    FIXTURE_LOOKUP_FAILURE,
};
pub use playing::{FixturePlaying, FixturePlayingAudio, FixturePlayingTrack};
pub use works::FixtureWork;

/// What a UI test asks its library to hold, read from the JSON file it names.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct LibraryFixture {
    /// The library's albums, in the order they were added, each a second
    /// after the one before it, so a newest-first grid shows the last one on
    /// top.
    pub albums: Vec<FixtureAlbum>,
    /// The albums' releases after each one's first, each added after every
    /// album.
    #[serde(default)]
    pub releases: Vec<FixtureRelease>,
    /// The folders the library watches, in order, and what the import list
    /// lists under each.
    #[cfg(desktop)]
    pub watched_folders: Vec<FixtureWatchedFolder>,
    /// The album playback is on as the library opens, if any.
    pub playing: Option<FixturePlaying>,
    /// The person's own private playlists, in the order they were made.
    pub playlists: Vec<FixturePlaylist>,
    /// The works the albums' tracks perform.
    pub works: Vec<FixtureWork>,
    /// Whether the library has storage: S3, which writing the fixture sets
    /// up on whatever serves the library's builder, so the host that opens a
    /// fixture asking for it keeps the library's storage in memory.
    #[serde(default)]
    pub storage: bool,
    /// How many seconds each silent track of the albums and releases plays:
    /// one when the file names none.
    #[serde(default = "one_second")]
    pub track_seconds: u32,
}

fn one_second() -> u32 {
    1
}

/// One playlist of a [`LibraryFixture`]: `name`, holding `tracks` in order.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixturePlaylist {
    pub name: String,
    pub tracks: Vec<FixtureTrackName>,
}

/// A track of a [`LibraryFixture`], by name: the track titled `track` on the
/// fixture's album titled `album`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureTrackName {
    pub album: String,
    pub track: String,
}

/// One album of a [`LibraryFixture`]: one release of `tracks`, credited to
/// `artists`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureAlbum {
    pub title: String,
    /// Who the album is credited to, in credit order: at least one.
    pub artists: Vec<String>,
    /// The release's tracks, under the key that names how the fixture gives
    /// them.
    #[serde(flatten)]
    pub tracks: FixtureTracks,
    /// An image file the release shows as its cover, stored as a catalog's
    /// image: the Cover Art Archive's front image of the release, which no
    /// fetch in a UI test returns, so the picker shows it as the saved cover.
    pub cover: Option<PathBuf>,
}

/// Another release of one of a [`LibraryFixture`]'s albums: the album titled
/// `album` also has this release of `tracks`, whose gallery shows `pictures`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureRelease {
    pub album: String,
    #[serde(flatten)]
    pub tracks: FixtureTracks,
    /// The release's JPEG image files, which its gallery orders by name.
    /// Only a release with tracks can have them.
    #[serde(default)]
    pub pictures: Vec<PathBuf>,
}

/// The tracks of a fixture's release, each disc's titled in order.
/// Each disc is a medium of unstated carrier, its tracks numbered from 1.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixtureTracks {
    /// The tracks of the release's one disc. A disc of no tracks gives the
    /// release one medium and no tracks.
    #[serde(rename = "tracks")]
    OneDisc(Vec<String>),
    /// The release's discs in order, each its tracks: at least one disc, and
    /// each disc at least one track.
    Discs(Vec<Vec<String>>),
}

impl FixtureTracks {
    /// Each disc's track titles, in disc order.
    fn discs(&self) -> Vec<&[String]> {
        match self {
            Self::OneDisc(tracks) => vec![tracks.as_slice()],
            Self::Discs(discs) => discs.iter().map(Vec::as_slice).collect(),
        }
    }

    /// Whether the release has no track on any disc.
    fn is_empty(&self) -> bool {
        self.discs().iter().all(|disc| disc.is_empty())
    }
}

/// Why a fixture was not written.
#[derive(Error, Debug)]
pub enum LibraryFixtureError {
    #[error("read library fixture {path}: {source}")]
    Read { path: PathBuf, source: std::io::Error },
    #[error("parse library fixture {path}: {source}")]
    Parse { path: PathBuf, source: serde_json::Error },
    #[error("the album {album} of the library fixture credits no artist")]
    NoPerson { album: String },
    #[error("read the cover {path} of the library fixture: {detail}")]
    Cover { path: PathBuf, detail: String },
    #[error("the library fixture does not hold: {0}")]
    Invalid(String),
    #[error("write library fixture: {0}")]
    Write(#[from] LibraryError),
    #[error("set up the library fixture's storage: {0}")]
    Storage(#[from] bae_sync_status::SetupCallError),
    #[error("write a playlist of the library fixture: {0}")]
    Playlist(#[from] bae_members::collections::CollectionError),
    #[cfg(desktop)]
    #[error("write library fixture: {0}")]
    WriteCandidate(#[from] bae_import::ImportError),
}

impl LibraryFixture {
    /// The fixture in the file at `path`. A relative path the fixture names
    /// names a file in that file's folder, so a fixture can travel with its
    /// files, as the iOS hosted tests' fixture does inside their bundle.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a debug UI test's fixture files, which no library holds"
    )]
    pub fn read(path: &std::path::Path) -> Result<Self, LibraryFixtureError> {
        let bytes = std::fs::read(path)
            .map_err(|source| LibraryFixtureError::Read { path: path.to_path_buf(), source })?;
        let mut fixture: Self = serde_json::from_slice(&bytes)
            .map_err(|source| LibraryFixtureError::Parse { path: path.to_path_buf(), source })?;
        // A file that read has a folder, the empty one for a bare name.
        fixture.place_files_in(path.parent().expect("a file that read is in a folder"));
        Ok(fixture)
    }

    /// Names each file a relative path of the fixture names in `folder`;
    /// an absolute path stays as it is.
    fn place_files_in(&mut self, folder: &std::path::Path) {
        for album in &mut self.albums {
            if let Some(cover) = &mut album.cover {
                *cover = folder.join(&*cover);
            }
        }
        for release in &mut self.releases {
            for picture in &mut release.pictures {
                *picture = folder.join(&*picture);
            }
        }
        if let Some(playing) = &mut self.playing {
            match &mut playing.audio {
                #[cfg(desktop)]
                FixturePlayingAudio::CueSheet(sheet) => *sheet = folder.join(&*sheet),
                FixturePlayingAudio::TrackFiles(tracks) => {
                    for track in tracks {
                        track.file = folder.join(&track.file);
                    }
                }
            }
        }
    }
}

impl LibraryManager {
    /// Write `fixture` into the library: its albums and their releases, the
    /// album playing and the works their tracks perform in one transaction, the playing album
    /// added now, the last album a second before it and each before that a
    /// second earlier, one artist row per distinct name; then its playlists,
    /// each the write that makes one; then
    /// its watched folders, each write the one the scan or identification
    /// makes; then where playback resumes; then its storage, set up as the
    /// person sets up S3.
    pub async fn write_fixture(&self, fixture: &LibraryFixture) -> Result<(), LibraryFixtureError> {
        let now = bae_store::utc_now(self.clock.as_ref());
        let playing = usize::from(fixture.playing.is_some());
        let count = (fixture.albums.len() + playing) as i64;
        let added = |index: usize| now - time::Duration::seconds(count - 1 - index as i64);
        let mut artists: Vec<DbPerson> = Vec::new();
        let mut albums = Vec::with_capacity(count as usize);
        // A fixture of albums with no tracks has no audio to write.
        let silence = if fixture.albums.iter().any(|album| !album.tracks.is_empty())
            || fixture.releases.iter().any(|release| !release.tracks.is_empty())
        {
            Some(self.write_silence(fixture.track_seconds).await?)
        } else {
            None
        };
        for (index, album) in fixture.albums.iter().enumerate() {
            let added = added(index);
            let mut seeded = self.seeded_album(album, added, &mut artists)?;
            let cover = album.cover.as_deref();
            let mut release =
                self.seeded_release(&seeded.album, &album.tracks, cover, added).await?;
            if let Some(silence) = &silence {
                self.silent_tracks(silence, &album.tracks.discs(), &mut release, added).await?;
            }
            seeded.releases.push(release);
            albums.push(seeded);
        }
        for (index, another) in fixture.releases.iter().enumerate() {
            let album = albums
                .iter_mut()
                .find(|seeded| seeded.album.title == another.album)
                .ok_or_else(|| {
                    LibraryFixtureError::Invalid(format!(
                        "a release of the album {}, which the fixture lacks",
                        another.album
                    ))
                })?;
            // After every album, so the album's own release stays its first.
            let added = now + time::Duration::seconds(index as i64 + 1);
            let mut release =
                self.seeded_release(&album.album, &another.tracks, None, added).await?;
            if let Some(silence) = &silence {
                self.silent_tracks(silence, &another.tracks.discs(), &mut release, added).await?;
            }
            self.seeded_pictures(&another.pictures, &mut release, added).await?;
            album.releases.push(release);
        }
        let resume = match &fixture.playing {
            Some(playing) => {
                let (album, track_id) = self
                    .seeded_playing_album(playing, added(fixture.albums.len()), &mut artists)
                    .await?;
                let release_id = album.releases[0].release.id.clone();
                albums.push(album);
                Some((release_id, track_id, playing.position_ms))
            }
            None => None,
        };
        let playlists = fixture
            .playlists
            .iter()
            .map(|playlist| Ok((playlist, fixture_playlist_tracks(playlist, &albums)?)))
            .collect::<Result<Vec<_>, LibraryFixtureError>>()?;
        let works = self.seeded_works(&fixture.works, &albums, now, &mut artists)?;
        // A write that changes nothing is refused, so a fixture of no albums
        // writes none.
        if !albums.is_empty() {
            self.records
                .insert_seeded_albums(artists, albums, works)
                .await
                .map_err(LibraryError::from)?;
        }
        for (playlist, tracks) in playlists {
            let tracks: bae_records::TrackList = tracks.into();
            self.profiles
                .create_playlist(
                    self.ids.new_id(),
                    &playlist.name,
                    bae_members::profiles::Sharing::Private,
                    bae_members::Profiles::minted_positions(&self.ids, &tracks),
                    tracks,
                )
                .await?;
        }
        #[cfg(desktop)]
        self.write_fixture_watched_folders(&fixture.watched_folders).await?;
        if let Some((release_id, track_id, position_ms)) = resume {
            self.write_resume_point(&release_id, track_id, Some(position_ms)).await?;
        }
        if fixture.storage {
            self.sync_status.save_s3_config(fixture_storage(), &|_| {}).await?;
        }
        Ok(())
    }

    /// `album`'s row and credits as its write inserts them, added at
    /// `added`, with no release yet (the caller adds them), and each artist it
    /// credits that `artists` does not hold yet added to it.
    fn seeded_album(
        &self,
        album: &FixtureAlbum,
        added: time::UtcDateTime,
        artists: &mut Vec<DbPerson>,
    ) -> Result<SeededAlbum, LibraryFixtureError> {
        if album.artists.is_empty() {
            return Err(LibraryFixtureError::NoPerson { album: album.title.clone() });
        }
        let db_album = DbAlbum {
            id: self.ids.new_id().to_string(),
            title: album.title.clone(),
            year: None,
            is_compilation: false,
            created_at: added,
        };
        let credits = album
            .artists
            .iter()
            .zip(0..)
            .map(|(name, position)| {
                let person_id = self.fixture_person(name, added, artists);
                DbAlbumPerson::new(self.ids.as_ref(), &db_album.id, &person_id, position, added)
            })
            .collect();
        Ok(SeededAlbum { album: db_album, credits, releases: Vec::new() })
    }

    /// A release of `album` as the rows its write inserts, with a medium for
    /// each disc of `tracks` and no tracks (the caller lays them over audio),
    /// showing the image at `cover`, added at `added`.
    async fn seeded_release(
        &self,
        album: &DbAlbum,
        tracks: &FixtureTracks,
        cover: Option<&std::path::Path>,
        added: time::UtcDateTime,
    ) -> Result<SeededRelease, LibraryFixtureError> {
        let release_id = self.ids.new_id().to_string();
        let mediums = fixture_mediums(self.ids.as_ref(), &album.title, tracks, &release_id, added)?;
        let cover = match cover {
            Some(path) => Some(self.fixture_cover(path, &release_id).await?),
            None => None,
        };
        Ok(SeededRelease {
            release: DbRelease {
                id: release_id,
                album_id: album.id.clone(),
                release_name: None,
                pressing: bae_types::pressing::Pressing::blank(),

                source_folder_name: None,
                album_loudness_lufs: None,
                album_peak_linear: None,
                created_at: added,
            },
            mediums,
            tracks: Vec::new(),
            cover,
            audio: None,
            pictures: Vec::new(),
        })
    }

    /// The id of the artist named `name`: the one `people` holds, or a new
    /// one added to it.
    fn fixture_person(
        &self,
        name: &str,
        added: time::UtcDateTime,
        artists: &mut Vec<DbPerson>,
    ) -> String {
        if let Some(artist) = artists.iter().find(|artist| artist.name == name) {
            return artist.id.clone();
        }
        let artist = DbPerson {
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
            picture: NewCoverPicture::Original {
                bytes: bytes.clone(),
                catalog: bae_catalogs::catalog::Catalog::MusicBrainz,
                url: format!("{}/release/{release_id}/front", bae_catalogs::remote_image::ARCHIVE),
            },
            copies: bae_records::CoverCopies {
                browse: bytes.clone(),
                large: bytes,
                content_type: bae_util::content_type::ContentType::Jpeg,
            },
        })
    }
}

/// The S3 location and key of a fixture's storage. In-memory storage takes
/// any key, and a second device that restores the library enters one.
fn fixture_storage() -> bae_sync_status::S3ConfigData {
    bae_sync_status::S3ConfigData {
        bucket: "bae-test-library".to_string(),
        region: "us-east-1".to_string(),
        endpoint: None,
        access_key: "test-access".to_string(),
        secret_key: "test-secret".to_string(),
        profile: None,
    }
}

/// A medium of unstated carrier on `release_id` for each disc of `tracks`, a
/// release of the album titled `title`, in order. The fixture file states the discs, so a list of no disc, or a disc
/// of no track, refuses the fixture.
fn fixture_mediums(
    ids: &dyn coven::IdSource,
    title: &str,
    tracks: &FixtureTracks,
    release_id: &str,
    added: time::UtcDateTime,
) -> Result<Vec<bae_records::DbReleaseMedium>, LibraryFixtureError> {
    let invalid =
        |detail: &str| LibraryFixtureError::Invalid(format!("the album {title}: {detail}"));
    if let FixtureTracks::Discs(discs) = tracks {
        if discs.is_empty() {
            return Err(invalid("lists no disc"));
        }
        if discs.iter().any(Vec::is_empty) {
            return Err(invalid("lists a disc of no track"));
        }
    }
    let count = tracks.discs().len();
    if count > usize::from(u16::MAX) {
        return Err(invalid("has more discs than a release holds"));
    }
    Ok((0..count)
        .map(|index| {
            bae_records::DbReleaseMedium::new(
                ids,
                release_id,
                bae_types::mediums::medium_position(index),
                bae_types::mediums::ReleaseMedium::one_sided(None),
                added,
            )
        })
        .collect())
}

/// The ids of `playlist`'s tracks, in its order, from the fixture's `albums`.
fn fixture_playlist_tracks(
    playlist: &FixturePlaylist,
    albums: &[SeededAlbum],
) -> Result<Vec<String>, LibraryFixtureError> {
    let namer = format!("the playlist {}", playlist.name);
    playlist.tracks.iter().map(|entry| fixture_track_id(&namer, entry, albums)).collect()
}

/// The id of the track `name` names among the fixture's `albums`; `namer` says
/// which entry of the fixture names it.
fn fixture_track_id(
    namer: &str,
    name: &FixtureTrackName,
    albums: &[SeededAlbum],
) -> Result<String, LibraryFixtureError> {
    albums
        .iter()
        .filter(|album| album.album.title == name.album)
        .flat_map(|album| &album.releases)
        .flat_map(|release| &release.tracks)
        .find(|track| track.title == name.track)
        .map(|track| track.id.clone())
        .ok_or_else(|| {
            LibraryFixtureError::Invalid(format!(
                "{namer} names the track {} of the album {}, which the fixture lacks",
                name.track, name.album
            ))
        })
}

#[cfg(test)]
#[path = "fixture_tests.rs"]
mod tests;
