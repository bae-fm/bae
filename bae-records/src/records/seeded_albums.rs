//! Whole albums written in one transaction, for the library fixture a debug
//! UI test opens the app on: each album's tracks play nothing, or play the
//! audio files the album carries.

use super::*;

/// One album as a fixture writes it: the album, the artists it credits after
/// its own, its one release with that release's mediums and tracks, the cover
/// the release shows with its copies, and the audio its tracks play.
pub struct SeededAlbum {
    pub album: DbAlbum,
    pub credits: Vec<DbAlbumPerson>,
    pub release: DbRelease,
    /// The release's mediums in order, which its tracks sit on.
    pub mediums: Vec<DbReleaseMedium>,
    /// The release's tracks in playing order: medium by medium.
    pub tracks: Vec<DbTrack>,
    pub cover: Option<NewCover>,
    /// `None` for an album whose tracks play nothing.
    pub audio: Option<SeededAudio>,
}

/// The audio of a [`SeededAlbum`]'s tracks: the release's files, each the
/// user's own file read for the cloud as a cloud import stages it, and how
/// each track's audio is laid out in them.
pub struct SeededAudio {
    pub files: Vec<(NewReleaseFile, coven::PreparedUserFile)>,
    pub audio_formats: Vec<DbAudioFormat>,
    pub audio_segments: Vec<DbAudioSegment>,
}

/// The works a fixture's tracks perform: the works, their composers' credits,
/// and the tracks that perform each.
#[derive(Default)]
pub struct SeededWorks {
    pub works: Vec<DbWork>,
    pub credits: Vec<DbWorkPerson>,
    pub tracks: Vec<DbTrackWork>,
}

/// The rows of the seeded albums' files and layouts, in album order, and the
/// user's own files they reference, in the same order.
struct SeededFiles {
    originals: Vec<coven::PreparedUserFile>,
    layouts: Vec<(Vec<NewReleaseFile>, Vec<DbAudioFormat>, Vec<DbAudioSegment>)>,
}

impl SeededFiles {
    /// Take each album's audio out of `albums`, in order.
    fn take(albums: &mut [SeededAlbum]) -> Self {
        let mut originals = Vec::new();
        let mut layouts = Vec::new();
        for seeded in albums {
            if let Some(audio) = seeded.audio.take() {
                let mut rows = Vec::with_capacity(audio.files.len());
                for (file, prepared) in audio.files {
                    originals.push(prepared);
                    rows.push(file);
                }
                layouts.push((rows, audio.audio_formats, audio.audio_segments));
            }
        }
        Self { originals, layouts }
    }

    /// Stage each original as a coven file and insert the files' rows, each
    /// referencing its original as an import stages it, then the layouts
    /// reading them.
    fn insert(self, sql: &WriteContext<'_>) -> Result<(), IdentityWriteError> {
        let files = self
            .originals
            .into_iter()
            .map(|prepared| {
                sql.put_user_file(
                    crate::synced::RELEASE_FILES_NAMESPACE,
                    prepared,
                    coven::Place::Cloud,
                )
            })
            .collect::<Result<Vec<coven::FileId>, _>>()?;
        let mut files = files.into_iter();
        for (rows, audio_formats, audio_segments) in &self.layouts {
            for file in rows {
                // The batch staged one coven file per seeded file, in
                // order, so running out is a bug of this write's.
                let staged =
                    files.next().expect("every seeded file has the coven file staged for it");
                insert_release_file_row(sql, file, staged)?;
            }
            for format in audio_formats {
                insert_audio_format_row(sql, format)?;
            }
            for segment in audio_segments {
                insert_audio_segment_row(sql, segment)?;
            }
        }
        Ok(())
    }
}

impl Records {
    /// Insert `people`, then every album with its credits, release, mediums,
    /// tracks and cover, then `works` over those tracks, in one transaction: the
    /// library holds all of them or none.
    pub async fn insert_seeded_albums(
        &self,
        artists: Vec<DbPerson>,
        albums: Vec<SeededAlbum>,
        works: SeededWorks,
    ) -> Result<(), IdentityWriteError> {
        // Each cover's copies, then each release file's original, are staged
        // as coven files in album order, which the rows then reference.
        let covers_to_stage: Vec<NewCover> =
            albums.iter().filter_map(|seeded| seeded.cover.clone()).collect();
        let (albums, seeded_files) = {
            let mut albums = albums;
            let files = SeededFiles::take(&mut albums);
            (albums, files)
        };
        let pressing: Vec<super::label_resolution::PressingParts> = albums
            .iter()
            .map(|seeded| {
                PressingParts::new(&*self.ids, self.store.now_utc(), &seeded.release.pressing)
            })
            .collect();
        self.store
            .write_staged(
                move |batch| {
                    Ok(covers_to_stage
                        .iter()
                        .map(|cover| stage_cover(batch, cover))
                        .collect::<Vec<StagedCover>>())
                },
                move |sql, covers| {
                    let tx = &sql;
                    let mut covers = covers.into_iter();
                    for artist in &artists {
                        insert_person_row(tx, artist)?;
                    }
                    for (seeded, pressing) in albums.iter().zip(&pressing) {
                        insert_album_row(tx, &seeded.album)?;
                        for credit in &seeded.credits {
                            insert_album_person_row(tx, credit)?;
                        }
                        insert_release_row(tx, &seeded.release, &pressing_write(pressing))?;
                        for medium in &seeded.mediums {
                            insert_release_medium_row(tx, medium)?;
                        }
                        for track in &seeded.tracks {
                            insert_track_row(tx, track)?;
                        }
                        if let Some(cover) = &seeded.cover {
                            let staged_cover = covers
                                .next()
                                .expect("every seeded cover has its files staged for it");
                            upsert_cover_row(tx, cover, &staged_cover)?;
                        }
                    }
                    for work in &works.works {
                        insert_work_row(tx, work)?;
                    }
                    for credit in &works.credits {
                        insert_work_person_row(tx, credit)?;
                    }
                    for link in &works.tracks {
                        insert_track_work_row(tx, link)?;
                    }
                    // The files go in after every release.
                    seeded_files.insert(tx)?;
                    Ok(())
                },
            )
            .await
            .map(|_| ())
    }
}
