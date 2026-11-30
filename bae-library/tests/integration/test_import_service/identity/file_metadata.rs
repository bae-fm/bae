use super::*;

// ── File metadata as a metadata source ──────────────────────────────────────

fn file_tag_artist_assignment(name: &str) -> ArtistAssignment {
    ArtistAssignment::Credit {
        credit: bae_catalogs::credits::ArtistCredit {
            credited_as: None,
            name: name.to_string(),
            sort_name: None,
            musicbrainz_artist_id: None,
            discogs_artist_id: None,
        },
    }
}

/// A file-metadata commit reads embedded tags, writes zero `release_records`
/// rows, stores file-metadata provenance, and seeds the album / tracks
/// from what's on disk. No external source consulted.
#[tokio::test]
async fn file_metadata_import_seeds_from_the_folder_and_writes_no_identity() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_tagged_album_files(
        &f.temp,
        &album_dir,
        "Album From Tags",
        "Artist From Tags",
        Some(2003),
        &[
            TaggedTrack { filename: "01.flac", title: "Track One", track_number: 1 },
            TaggedTrack { filename: "02.flac", title: "Track Two", track_number: 2 },
        ],
    );

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(bae_import::test_imports::folder_import(
            &import_id,
            album_dir,
            bae_import::test_imports::DraftSource::FileTags,
        ))
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, album_id) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    let release = f.library.records().find_release_by_id(&release_id).await.unwrap().unwrap();
    // One year the tags state is the album's; it names no pressing.
    assert_eq!(release.pressing.typed.year, None);
    assert!(release.pressing.facts.media.is_empty());

    let records = f.library.records().get_release_records(&release_id).await.unwrap();
    assert!(records.is_empty(), "a draft read off the files names no catalog, got {records:?}",);

    let album = f.library.records().find_album_by_id(&album_id).await.unwrap().unwrap();
    assert_eq!(album.title, "Album From Tags");
    assert_eq!(album.year, Some(2003));

    let tracks = f.library.records().get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].title, "Track One");
    assert_eq!(tracks[1].title, "Track Two");
}

#[tokio::test]
async fn the_seeded_draft_for_a_cue_folder_matches_its_commit_layout() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let album_dir = f.temp.path().join("cue-album");
    f.temp.create_folder(&album_dir);
    copy_cue_flac_fixture(&f.temp, &album_dir);

    let candidate_key = bae_import::CandidateKey::folder(&album_dir);
    f.handle.add_watched_folder(album_dir.to_path_buf()).await.unwrap();
    f.handle.refresh_watched_folder(album_dir.to_path_buf()).await.unwrap();
    // The draft the folder's own tags seeded at discovery — what the pane
    // shows, and what the commit below has to agree with.
    let draft = f
        .handle
        .load_candidate(&candidate_key)
        .await
        .unwrap()
        .expect("the scanned candidate reads back")
        .draft()
        .unwrap()
        .metadata_draft
        .clone();

    assert_eq!(draft.album_title, "Test Album");
    assert_eq!(
        draft.album_artist_assignments,
        bae_import::Credited::plain_list(vec![file_tag_artist_assignment("Test Artist")])
    );
    assert_eq!(draft.pressing.year, "");
    assert!(draft.pressing.facts.is_empty());

    let draft_tracks: Vec<(String, TrackArtistAssignments)> =
        draft.tracks.iter().map(|t| (t.title.clone(), t.artist_assignments.clone())).collect();
    assert_eq!(
        draft_tracks,
        vec![
            ("Track One (Silence)".to_string(), TrackArtistAssignments::AlbumArtists,),
            ("Track Two (White Noise)".to_string(), TrackArtistAssignments::AlbumArtists,),
            ("Track Three (Brown Noise)".to_string(), TrackArtistAssignments::AlbumArtists,),
        ],
    );

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            candidate_key: bae_import::CandidateKey::from(b"cue".to_vec()),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::DraftSource::FileTags,
            )
        })
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, album_id) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;
    let album = f.library.records().find_album_by_id(&album_id).await.unwrap().unwrap();
    assert_eq!(draft.album_title, album.title);

    let release = f.library.records().find_release_by_id(&release_id).await.unwrap().unwrap();
    assert_eq!(release.pressing.typed.year, None, "the tags state no year");
    assert!(release.pressing.facts.media.is_empty(), "and no medium");

    let album_detail = bae_views::LibraryViews::new(f.library.store().clone())
        .find_album_detail(&album_id)
        .await
        .unwrap()
        .expect("album detail");
    let committed_album_artist_assignments: Vec<ArtistAssignment> = album_detail
        .artists
        .iter()
        .map(|artist| file_tag_artist_assignment(&artist.artist.name))
        .collect();
    assert!(album_detail.artists.iter().all(|artist| artist.artist.sort_name.is_none()));
    assert_eq!(
        draft.album_artist_assignments,
        bae_import::Credited::plain_list(committed_album_artist_assignments)
    );

    let release_detail = bae_views::LibraryViews::new(f.library.store().clone())
        .find_db_release_detail(&release_id)
        .await
        .unwrap()
        .expect("release detail");
    let committed_tracks: Vec<(String, TrackArtistAssignments)> = release_detail
        .track_groups
        .iter()
        .flat_map(|group| &group.tracks)
        .map(|track| {
            (
                track.title.clone(),
                if track.artists.is_empty() {
                    TrackArtistAssignments::AlbumArtists
                } else {
                    TrackArtistAssignments::Explicit(
                        track
                            .artists
                            .iter()
                            .map(|artist| {
                                bae_import::Credited::plain(file_tag_artist_assignment(
                                    &artist.artist.name,
                                ))
                            })
                            .collect(),
                    )
                },
            )
        })
        .collect();
    assert_eq!(draft_tracks, committed_tracks);
}

/// A tagged rip whose only artwork is embedded in the audio (no folder
/// image, no remote selection) keeps every picture its tags embed and gets
/// the front one as its cover.
#[tokio::test]
async fn file_metadata_import_seeds_embedded_cover_when_no_folder_image() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_tagged_album_files_with_embedded_cover(
        &f.temp,
        &album_dir,
        "Embedded Cover Album",
        "Artist",
        &[TaggedTrack { filename: "01.flac", title: "Track One", track_number: 1 }],
    );

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(bae_import::test_imports::folder_import(
            &import_id,
            album_dir,
            bae_import::test_imports::DraftSource::FileTags,
        ))
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    // Both pictures the tags embed are rows of the release, and the cover
    // names the front one and keeps no second copy of it.
    let records = f.library.records();
    let front_id = records
        .embedded_picture_id(&release_id, &bae_util::fs::hash_bytes(&embedded_cover_jpeg()))
        .await
        .unwrap()
        .expect("the front picture is a row of the release");
    let back_id = records
        .embedded_picture_id(&release_id, &bae_util::fs::hash_bytes(&embedded_back_jpeg()))
        .await
        .unwrap()
        .expect("the back picture is a row of the release");
    assert_ne!(front_id, back_id);
    let source = records
        .cover_source_for_test(&release_id)
        .await
        .unwrap()
        .expect("embedded cover should be written when no folder/remote image exists");
    assert_eq!(source, bae_records::CoverSource::Embedded { picture_id: front_id });
    assert!(records.cover_original_file_for_test(&release_id).await.unwrap().is_none());

    // The viewer opens the pictures as the tags held them.
    let cover = f.library.manager().cover_ref(&release_id).await.unwrap().expect("a cover");
    let art = f
        .library
        .manager()
        .read_gallery_bytes(&release_id, &bae_records::GallerySource::Cover(cover), 1800)
        .await
        .expect("the viewer reads the embedded art");
    assert_eq!(art, embedded_cover_jpeg());
    let back = f
        .library
        .manager()
        .read_gallery_bytes(
            &release_id,
            &bae_records::GallerySource::EmbeddedPicture { picture_id: back_id },
            1800,
        )
        .await
        .expect("the viewer reads the back picture");
    assert_eq!(back, embedded_back_jpeg());

    // The embedded picture (≤600) keeps its dimensions but the store path
    // re-encodes it to JPEG, so assert on the decoded image, not raw bytes.
    let bytes =
        bae_library::test_libraries::read_cover_image_bytes(f.library.manager(), &release_id)
            .await
            .expect("cover file readable");
    assert_eq!(image::guess_format(&bytes).unwrap(), image::ImageFormat::Jpeg);
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), EMBEDDED_COVER_DIMS);

    assert_cover_row_describes_stored_bytes(&f, &release_id).await;
}

/// The folder image's width/height, other than the embedded artwork's so the
/// stored cover tells which of the two it was made from.
const FOLDER_IMAGE_DIMS: (u32, u32) = (40, 30);

/// Import `folder_image` (a path under the album folder) beside audio that
/// embeds artwork, from file metadata with no explicit cover choice, and
/// return the stored cover's width and height.
async fn file_metadata_cover_dims_beside(folder_image: &str) -> (u32, u32) {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_tagged_album_files_with_embedded_cover(
        &f.temp,
        &album_dir,
        "Both Covers Album",
        "Artist",
        &[TaggedTrack { filename: "01.flac", title: "Track One", track_number: 1 }],
    );
    let image = album_dir.join(folder_image);
    f.temp.write(&image, solid_jpeg(FOLDER_IMAGE_DIMS));

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(bae_import::test_imports::folder_import(
            &import_id,
            album_dir,
            bae_import::test_imports::DraftSource::FileTags,
        ))
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    f.library
        .records()
        .cover_source_for_test(&release_id)
        .await
        .unwrap()
        .expect("a cover should be written");
    let bytes =
        bae_library::test_libraries::read_cover_image_bytes(f.library.manager(), &release_id)
            .await
            .expect("cover file readable");
    let decoded = image::load_from_memory(&bytes).unwrap();
    (decoded.width(), decoded.height())
}

/// A folder image named as the front cover leads the tags' embedded artwork.
#[tokio::test]
async fn file_metadata_import_front_cover_image_wins_over_embedded_cover() {
    assert_eq!(file_metadata_cover_dims_beside("scans/cover.jpg").await, FOLDER_IMAGE_DIMS);
}

/// Embedded artwork leads a folder image not named as the front cover.
#[tokio::test]
async fn file_metadata_import_embedded_cover_wins_over_other_folder_images() {
    assert_eq!(file_metadata_cover_dims_beside("scans/back.jpg").await, EMBEDDED_COVER_DIMS);
}

/// File-metadata imports never deduplicate against existing releases — even
/// when an identified release with the same album title is already in
/// the library, a file-metadata import lands on a fresh album.
#[tokio::test]
async fn file_metadata_import_always_creates_a_fresh_album() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;

    // First import: identified, lands on its own album.
    let release = discogs_release_rich("Album Title", "master-existing", &["Track One"]);
    let release_id_key = f.fakes.seed_discogs_test_release(release);

    let identified_dir = f.temp.path().join("identified");
    f.temp.create_folder(&identified_dir);
    generate_album_files(&f.temp, &identified_dir, &["01 Track One.flac"]);

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            candidate_key: bae_import::CandidateKey::from(b"identified".to_vec()),
            ..bae_import::test_imports::folder_import(
                &import_id,
                identified_dir,
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();
    let mut rx = f.handle.subscribe_import(import_id);
    let (_, identified_album_id) =
        bae_import::test_imports::wait_for_import_complete(&mut rx).await;

    // Second import: file metadata, same album title in tags. Must NOT
    // attach to the identified album.
    let file_tags_dir = f.temp.path().join("file-tags");
    f.temp.create_folder(&file_tags_dir);
    generate_tagged_album_files(
        &f.temp,
        &file_tags_dir,
        "Album Title",
        "Artist Name",
        None,
        &[TaggedTrack { filename: "01.flac", title: "Track One", track_number: 1 }],
    );

    let import_id2 = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            candidate_key: bae_import::CandidateKey::from(b"file-tags".to_vec()),
            ..bae_import::test_imports::folder_import(
                &import_id2,
                file_tags_dir,
                bae_import::test_imports::DraftSource::FileTags,
            )
        })
        .await
        .unwrap();
    let mut rx2 = f.handle.subscribe_import(import_id2);
    let (_, file_tags_album_id) =
        bae_import::test_imports::wait_for_import_complete(&mut rx2).await;

    assert_ne!(
        identified_album_id, file_tags_album_id,
        "file-metadata import must land on a fresh album",
    );
}

/// User-edit overlay applies on top of the file-tag seed: the user
/// can override album title, artist, year, pressing fields, and track
/// titles via the editor before commit. Persisted metadata reflects
/// the edits.
#[tokio::test]
async fn file_metadata_import_with_user_edit_overlay() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_tagged_album_files(
        &f.temp,
        &album_dir,
        "Wrong Album Title",
        "Wrong Artist",
        Some(1999),
        &[TaggedTrack { filename: "01.flac", title: "Wrong Track Title", track_number: 1 }],
    );

    let edit = ReleaseUserEdit {
        metadata: ReleaseMetadataEdit {
            album_title: "Edited Title".to_string(),
            album_artist_assignments: vec![bae_import::Credited::plain(ArtistAssignment::named(
                "Artist Edited",
            ))],
            album_year: Some(1998),
            pressing: bae_types::pressing::TypedPressing {
                year: Some(2010),
                labels: vec![bae_types::pressing::ReleaseLabel::of(
                    Some("Edited Label"),
                    Some("EDIT-1"),
                )],
                barcodes: vec!["4943674000000".to_string()],
            },
            tracks: vec![TrackUserEdit {
                title: "Edited Track Title".to_string(),
                artist_assignments: TrackArtistAssignments::AlbumArtists,
                file: Some(bae_import::AudioFile::Standalone { file_id: "01.flac".into() }),
            }],
        },
        facts: bae_types::pressing::PressingFacts {
            area: Some(bae_types::pressing::ReleaseArea::Country(
                bae_types::pressing::Country::from_code("JP").unwrap(),
            )),
            media: vec![bae_types::pressing::MediaCount {
                medium: bae_types::pressing::Medium::Cd,
                count: 1,
            }],
            ..Default::default()
        },
    };

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            user_edit: Some(edit),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::DraftSource::FileTags,
            )
        })
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, album_id) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    let release = f.library.records().find_release_by_id(&release_id).await.unwrap().unwrap();
    assert_eq!(release.pressing.typed.year, Some(2010));
    assert_eq!(
        release.pressing.facts.media,
        vec![bae_types::pressing::MediaCount { medium: bae_types::pressing::Medium::Cd, count: 1 }]
    );
    assert_eq!(
        release.pressing.typed.labels,
        vec![bae_types::pressing::ReleaseLabel::of(Some("Edited Label"), Some("EDIT-1"))]
    );
    assert_eq!(
        release.pressing.facts.area,
        Some(bae_types::pressing::ReleaseArea::Country(
            bae_types::pressing::Country::from_code("JP").unwrap()
        ))
    );
    assert_eq!(release.pressing.typed.barcodes, ["4943674000000"]);

    let records = f.library.records().get_release_records(&release_id).await.unwrap();
    assert!(
        records.is_empty(),
        "user_edit must not introduce records for a draft read off the files",
    );

    let album = f.library.records().find_album_by_id(&album_id).await.unwrap().unwrap();
    assert_eq!(album.title, "Edited Title");

    let tracks = f.library.records().get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].title, "Edited Track Title");
}

/// File metadata preparation of a rip with no usable album-level tags seeds the
/// album title from the containing folder name. The artist stays empty until
/// the user fills it, and the completed preparation is what import commits.
#[tokio::test]
async fn file_metadata_import_with_no_tags_seeds_title_from_folder_name() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let album_dir = f.temp.path().join("Mystery Rip");
    f.temp.create_folder(&album_dir);
    // The fixture FLAC carries no Vorbis comments — no ALBUM/ARTIST tag
    // for the projection to read, so the folder name is the album title.
    generate_album_files(&f.temp, &album_dir, &["01.flac", "02.flac"]);

    let candidate_key = bae_import::CandidateKey::folder(&album_dir);
    f.handle.add_watched_folder(album_dir.to_path_buf()).await.unwrap();
    f.handle.refresh_watched_folder(album_dir.to_path_buf()).await.unwrap();
    f.handle.select_candidate_file_tags(candidate_key.clone()).await.unwrap();
    let pane = f
        .handle
        .load_candidate(&candidate_key)
        .await
        .unwrap()
        .expect("the prepared file-metadata candidate reads back");
    assert_eq!(pane.draft().unwrap().metadata_draft.album_title, "Mystery Rip");
    assert!(pane.draft().unwrap().metadata_draft.album_artist_assignments.is_empty());

    f.handle
        .set_candidate_album_artists(
            &candidate_key,
            vec![bae_import::Credited::plain(file_tag_artist_assignment("Artist Name"))],
        )
        .await
        .unwrap();
    let import_id = f.handle.start_import(&candidate_key).await.unwrap().expect_queued();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, album_id) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    let album = f.library.records().find_album_by_id(&album_id).await.unwrap().unwrap();
    assert_eq!(album.title, "Mystery Rip", "untagged rip takes the folder name as its album title",);
    let tracks = f.library.records().get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(tracks.len(), 2, "both untagged files import as tracks");
}
