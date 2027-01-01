//! Whole albums written in one transaction, for the library fixture a debug
//! UI test opens the app on: each album's tracks play nothing, or play the
//! audio files the album carries.

use super::*;

/// One album as a fixture writes it: the album, the artists it credits after
/// its own, and its releases.
pub struct SeededAlbum {
    pub album: DbAlbum,
    pub credits: Vec<DbAlbumPerson>,
    pub releases: Vec<SeededRelease>,
}

/// One release of a [`SeededAlbum`]: the release with its mediums and tracks,
/// the cover it shows with its copies, the audio its tracks play and its
/// image files.
pub struct SeededRelease {
    pub release: DbRelease,
    /// The release's mediums in order, which its tracks sit on.
    pub mediums: Vec<DbReleaseMedium>,
    /// The release's tracks in playing order: medium by medium.
    pub tracks: Vec<DbTrack>,
    pub cover: Option<NewCover>,
    /// `None` for a release whose tracks play nothing.
    pub audio: Option<SeededAudio>,
    /// The release's image files, in order.
    pub pictures: Vec<SeededPicture>,
}

/// One image file of a [`SeededRelease`]: its row, the user's own file as the
/// audio's are, and the preview an import makes of it.
pub struct SeededPicture {
    pub file: NewReleaseFile,
    pub original: coven::PreparedUserFile,
    pub preview: NewReleasePreview,
}

/// The audio of a [`SeededRelease`]'s tracks: the release's files, each the
/// user's own file read for the cloud as a cloud import stages it, and how
/// each track's audio is laid out in them.
pub struct SeededAudio {
    pub files: Vec<(NewReleaseFile, coven::PreparedUserFile)>,
    pub audio_formats: Vec<DbAudioFormat>,
    pub audio_segments: Vec<DbAudioSegment>,
}

/// The works a fixture's tracks perform: the works, their composers' credits,
/// the works that are parts of others, and the tracks that perform each.
#[derive(Default)]
pub struct SeededWorks {
    pub works: Vec<DbWork>,
    pub credits: Vec<DbWorkPerson>,
    pub parts: Vec<DbWorkPart>,
    pub tracks: Vec<DbTrackWork>,
}

/// The rows of the seeded releases' files and layouts, in release order, and the
/// user's own files they reference, in the same order.
struct SeededFiles {
    layouts: Vec<(Vec<NewReleaseFile>, Vec<DbAudioFormat>, Vec<DbAudioSegment>)>,
    /// The previews of the image files, which the write stages first.
    previews: Vec<NewReleasePreview>,
}

impl SeededFiles {
    /// Take each release's audio and pictures out of `albums`, in order: the
    /// original of each file, and the rest.
    fn take(albums: &mut [SeededAlbum]) -> (Vec<coven::PreparedUserFile>, Self) {
        let mut originals = Vec::new();
        let mut layouts = Vec::new();
        let mut previews = Vec::new();
        for seeded in albums.iter_mut().flat_map(|album| &mut album.releases) {
            let (mut files, audio_formats, audio_segments) = match seeded.audio.take() {
                Some(audio) => (audio.files, audio.audio_formats, audio.audio_segments),
                None => (Vec::new(), Vec::new(), Vec::new()),
            };
            for picture in seeded.pictures.drain(..) {
                files.push((picture.file, picture.original));
                previews.push(picture.preview);
            }
            let mut rows = Vec::with_capacity(files.len());
            for (file, prepared) in files {
                originals.push(prepared);
                rows.push(file);
            }
            layouts.push((rows, audio_formats, audio_segments));
        }
        (originals, Self { layouts, previews })
    }

    /// Insert the files' rows, each referencing its staged original in
    /// `originals`, then the layouts reading them, then each preview's row,
    /// pointing at its staged file in `preview_files`.
    fn insert(
        &self,
        sql: &WriteContext<'_>,
        preview_files: &[coven::FileId],
        originals: Vec<coven::FileId>,
    ) -> Result<(), IdentityWriteError> {
        let mut files = originals.into_iter();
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
        for (preview, file) in self.previews.iter().zip(preview_files) {
            insert_preview_row(sql, preview, file)?;
        }
        Ok(())
    }
}

impl Records {
    /// Insert `people`, then every album with its credits and each release's
    /// mediums, tracks and cover, then `works` over those tracks, in one transaction: the
    /// library holds all of them or none. A second read of the albums' files
    /// opens them within `budget`.
    pub async fn insert_seeded_albums(
        &self,
        budget: &coven::FileBudget,
        artists: Vec<DbPerson>,
        albums: Vec<SeededAlbum>,
        works: SeededWorks,
    ) -> Result<(), IdentityWriteError> {
        // Each cover's copies, each preview, then each release file's original,
        // are staged as coven files in release order, which the rows then
        // reference.
        let covers_to_stage: Vec<NewCover> = albums
            .iter()
            .flat_map(|album| &album.releases)
            .filter_map(|seeded| seeded.cover.clone())
            .collect();
        let mut albums = albums;
        let (originals, seeded_files) = SeededFiles::take(&mut albums);
        let pressing: Vec<super::label_resolution::PressingParts> = albums
            .iter()
            .flat_map(|album| &album.releases)
            .map(|seeded| {
                PressingParts::new(&*self.ids, self.store.now_utc(), &seeded.release.pressing)
            })
            .collect();
        let previews_to_stage = seeded_files.previews.clone();
        self.store
            .write_originals(
                bae_store::Originals {
                    namespace: crate::synced::RELEASE_FILES_NAMESPACE,
                    files: originals
                        .into_iter()
                        .map(|original| (original, coven::Place::Cloud))
                        .collect(),
                    budget: budget.clone(),
                },
                move |batch| {
                    let covers = covers_to_stage
                        .iter()
                        .map(|cover| stage_cover(batch, cover))
                        .collect::<Vec<StagedCover>>();
                    let previews = previews_to_stage
                        .iter()
                        .map(|preview| stage_preview(batch, preview))
                        .collect::<Vec<coven::FileId>>();
                    Ok((covers, previews))
                },
                move |sql, (covers, preview_files), originals| {
                    let tx = &sql;
                    let mut covers = covers.into_iter();
                    for artist in &artists {
                        insert_person_row(tx, artist)?;
                    }
                    let mut pressing = pressing.iter();
                    for album in &albums {
                        insert_album_row(tx, &album.album)?;
                        for credit in &album.credits {
                            insert_album_person_row(tx, credit)?;
                        }
                        for seeded in &album.releases {
                            let pressing =
                                pressing.next().expect("every seeded release has its pressing");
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
                    }
                    for work in &works.works {
                        insert_work_row(tx, work)?;
                    }
                    for credit in &works.credits {
                        insert_work_person_row(tx, credit)?;
                    }
                    for part in &works.parts {
                        insert_work_part_row(tx, part)?;
                    }
                    for link in &works.tracks {
                        insert_track_work_row(tx, link)?;
                    }
                    // The files go in after every release.
                    seeded_files.insert(tx, &preview_files, originals)?;
                    Ok(())
                },
            )
            .await
            .map(|_| ())
    }
}
