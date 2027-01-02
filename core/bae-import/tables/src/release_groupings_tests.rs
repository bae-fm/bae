//! Releases picked together, as the store keeps them: built from the releases
//! they take in, in the same write as whatever changes one of them.

use super::support::*;
use super::*;
use crate::tests::{candidate, candidate_with, folder_below};
use bae_import_base::folder_scanner::{
    AudioDamage, CandidateFile, FileRole, FolderSidecar, InvalidReason, ProposedRole, ScanItem,
    ScannedFile, SidecarFiles, SkippedFile,
};
use bae_import_base::grouping::GroupingBlock;
use bae_import_base::watched_path::host_root;
use bae_store::test_fixtures::temp_db;

/// A release that one of a grouping's releases changes under is rebuilt in
/// the write that changes it: the grouping never lists files its release no
/// longer holds.
#[tokio::test]
async fn a_changed_release_rebuilds_the_grouping_in_the_same_write() {
    let (db, _temp, members) = scanned(&["Volume A", "Volume B"]).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("test"),
            members.clone(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    let Some(ScanItem::Valid(before)) =
        stored(&db, &bae_import_base::CandidateKey::grouping("test")).await
    else {
        panic!("the grouping built its release");
    };

    let mut changed = members[1].clone();
    changed.files.files[0].file.version.size += 1;
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let write = tables
        .save_folder_scan_item(&root, generation, &ScanItem::Valid(changed.clone()))
        .await
        .unwrap()
        .unwrap();
    let rebuilt = write.regrouped().expect("the write stored the change");
    assert_eq!(rebuilt.written.len(), 1);
    let Some(ScanItem::Valid(after)) =
        stored(&db, &bae_import_base::CandidateKey::grouping("test")).await
    else {
        panic!("the grouping still has its release");
    };
    assert_ne!(after.files.content_hash(), before.files.content_hash());
    assert!(after
        .files
        .release_files()
        .any(|file| file.version.size == changed.files.files[0].file.version.size));
}

/// A batch whose tracks come from two stored readings that both hold one of
/// them takes each track's tags and pictures from the reading it chose for it.
#[tokio::test]
async fn a_track_two_readings_hold_is_taken_from_the_one_chosen_for_it() {
    use bae_import_base::file_tag_snapshot::{
        EmbeddedPictureFact, FileObservation, FilePictureFact, FileTagFact, FileTagSnapshot,
        FileTags, TagReading,
    };

    let (db, _temp, members) = scanned(&["Volume A", "Volume B"]).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    // Each folder's track embeds a picture of its own.
    for (member, byte) in members.iter().zip([1u8, 2]) {
        let data = vec![byte; 4];
        let hash = bae_util::fs::hash_bytes(&data);
        let file = member.files.audio().next().expect("the folder holds a track");
        let reading = FileTagSnapshot {
            files: vec![FileTagFact {
                observation: FileObservation::scanned(file),
                tags: TagReading::Stated(FileTags::untagged()),
                pictures: vec![FilePictureFact {
                    hash: hash.clone(),
                    picture_type: bae_catalogs::remote_image::CoverImageType::Front,
                }],
            }],
            pictures: vec![EmbeddedPictureFact {
                hash,
                content_type: bae_util::content_type::ContentType::Jpeg,
                data,
            }],
        };
        assert!(tables
            .replace_candidate_file_tag_snapshot(&root, &member.key(), &reading)
            .await
            .unwrap());
    }
    // The combined release stores both tracks' readings; then the second
    // folder leaves the disk, so only the combined release still holds its
    // track.
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("test"),
            members.clone(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &ScanItem::Valid(members[0].clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    let mut wanted = candidate(&root, "Whole");
    wanted.files.files = members
        .iter()
        .flat_map(|member| member.files.files.clone())
        .enumerate()
        .map(|(at, mut file)| {
            file.file.relative_path = format!("{at}.flac");
            file
        })
        .collect();

    let readings = tables
        .load_scan_batch_readings(&[ScanItem::Valid(wanted)], &Default::default(), |_| false)
        .await
        .unwrap();

    let [crate::ScanItemReadings::Stored(Some(reading))] = readings.as_slice() else {
        panic!("the store holds both tracks' readings");
    };
    assert_eq!(reading.files.len(), 2);
    for file in &reading.files {
        let [picture] = file.pictures.as_slice() else { panic!("each track embeds a picture") };
        assert!(reading.picture(&picture.hash).is_some(), "{}", file.observation.relative_path);
    }
}

/// A release read apart again already is no grouping to read apart: the
/// second separation is refused and writes nothing.
#[tokio::test]
async fn a_release_read_apart_already_is_refused_a_second_separation() {
    let (db, _temp, members) = scanned(&["Volume A", "Volume B"]).await;
    let tables = crate::ImportTables::new(db.clone());
    let key = bae_import_base::CandidateKey::grouping("test");
    tables.combine_releases(key.clone(), members, crate::FoundReleases::Leave).await.unwrap();
    tables.separate_picked_grouping(&key, crate::FoundReleases::Leave).await.unwrap();

    let refused = tables.separate_picked_grouping(&key, crate::FoundReleases::Leave).await;

    assert!(
        matches!(
            &refused,
            Err(bae_import_base::ImportError::Separation(bae_import_base::grouping::SeparationRefusal::NotPicked(
                named
            ))) if *named == key
        ),
        "{refused:?}"
    );
}

/// Two folders whose names show the same once escaped — a Latin-1 `Café`
/// and a folder spelled `Caf\xE9` — combine into a release two of whose
/// files show one name, which no release can hold: it is stored as one that
/// cannot be imported, saying so.
#[cfg(unix)]
#[tokio::test]
async fn folders_whose_names_show_the_same_combine_into_no_importable_release() {
    use std::os::unix::ffi::OsStrExt;
    let root = host_root("/music");
    let named = |name: &std::ffi::OsStr| {
        let name = std::path::Path::new(name);
        let mut folder = candidate(&root, "Album");
        folder.path = root.join(name);
        folder.file_root = folder.path.clone();
        folder.name = coven::path_text(name);
        folder.relative_folder = bae_import_base::RelativeFolder::of(name).unwrap();
        folder
    };
    let (db, _temp, members) = scanned_folders(vec![
        named(std::ffi::OsStr::from_bytes(b"Caf\xE9")),
        named(std::ffi::OsStr::from_bytes(b"Caf\\xE9")),
    ])
    .await;
    let tables = crate::ImportTables::new(db.clone());
    let key = bae_import_base::CandidateKey::grouping("test");
    tables.combine_releases(key.clone(), members, crate::FoundReleases::Leave).await.unwrap();
    let Some(ScanItem::Invalid(release)) = stored(&db, &key).await else {
        panic!("the grouping's release cannot be imported");
    };
    assert_eq!(release.reason(), InvalidReason::SameName { name: "Caf\\xE9/01.flac".to_string() });
}

/// A folder already in one grouping cannot be taken into another.
#[tokio::test]
async fn a_release_is_taken_into_one_grouping_at_most() {
    let (db, _temp, members) = scanned(&["Volume A", "Volume B", "Volume C"]).await;
    let tables = crate::ImportTables::new(db.clone());
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("first"),
            members[..2].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    let error = tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("second"),
            members[1..].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .expect_err("a release in one grouping is not taken into another");
    assert!(
        matches!(
            &error,
            bae_import_base::ImportError::Combine(bae_import_base::grouping::CombineRefusal::MemberTaken(name))
                if *name == members[1].name
        ),
        "{error:?}"
    );
}

/// Folders that cannot be read as one release refuse the combination as the
/// reason they cannot, and nothing of it is written.
#[tokio::test]
async fn a_combination_that_does_not_compose_is_refused_as_its_reason() {
    let (db, _temp, members) = scanned(&["Volume A", "Volume B"]).await;
    let tables = crate::ImportTables::new(db.clone());
    let key = bae_import_base::CandidateKey::grouping("twice");

    let error = tables
        .combine_releases(
            key.clone(),
            vec![members[0].clone(), members[0].clone()],
            crate::FoundReleases::Leave,
        )
        .await
        .expect_err("one folder is not read twice into a release");

    assert!(matches!(error, bae_import_base::ImportError::Internal { .. }), "{error:?}");
    assert!(stored(&db, &key).await.is_none());
}

/// Fewer than two folders are no combination: `combine_releases` refuses them
/// as too few, and writes nothing.
#[tokio::test]
async fn fewer_than_two_folders_are_refused_as_too_few() {
    let (db, _temp, members) = scanned(&["Volume A"]).await;
    let tables = crate::ImportTables::new(db.clone());
    for (key, picked) in [("none", vec![]), ("one", members.clone())] {
        let key = bae_import_base::CandidateKey::grouping(key);
        let error = tables
            .combine_releases(key.clone(), picked, crate::FoundReleases::Leave)
            .await
            .expect_err("fewer than two folders are not combined");
        assert!(
            matches!(
                error,
                bae_import_base::ImportError::Combine(
                    bae_import_base::grouping::CombineRefusal::TooFewFolders
                )
            ),
            "{error:?}"
        );
        assert!(stored(&db, &key).await.is_none());
    }
}

/// One grouping table family holds every reading of folders as releases:
/// the two it replaced are gone from the schema.
#[tokio::test]
async fn the_schema_holds_one_grouping_model() {
    let tables = bae_store::test_fixtures::schema_checks::tables_and_triggers(crate::TEST_SCHEMA);
    for gone in [
        "folder_release_decisions",
        "candidate_combination",
        "candidate_combination_member",
        "scan_candidate_resolved_boundary",
    ] {
        assert!(!tables.iter().any(|table| table == gone), "{gone} is still in the schema");
    }
    for kept in ["release_grouping", "release_grouping_member"] {
        assert!(tables.iter().any(|table| table == kept), "{kept} is missing");
    }
}

// ── The files of the folder a grouping's releases sit in ────────────────────

/// The sidecar of `folder`, a `/`-separated path under `/music` spelled as
/// the scanner spells it on this host, holding `names` as artwork.
pub(crate) fn sidecar_of(folder: &str, names: &[&str]) -> FolderSidecar {
    let root = host_root("/music");
    let folder = folder_below(&root, folder);
    FolderSidecar {
        watched_folder_path: root,
        files: SidecarFiles::Valid(
            names
                .iter()
                .map(|name| CandidateFile {
                    file: ScannedFile::new(folder.join(name), name.to_string(), 10, 1),
                    role: FileRole::Artwork,
                })
                .collect(),
        ),
        folder,
    }
}

/// Store `item` under a scan generation opened for it, and say what the
/// write rebuilt.
pub(crate) async fn scan_in(db: &Store, item: ScanItem) -> crate::ScanItemWrite {
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &item)
        .await
        .unwrap()
        .expect("the scan generation is current")
}

/// Store `sidecar` under `/music` as a scan stores a folder's sidecar files.
pub(crate) async fn sidecar_in(db: &Store, sidecar: FolderSidecar) -> crate::ScanItemWrite {
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_sidecar(&root, generation, &sidecar)
        .await
        .unwrap()
        .expect("the scan generation is current")
}

/// The relative paths of the files the release at `key` holds, when it can be
/// imported.
async fn release_files(db: &Store, key: &bae_import_base::CandidateKey) -> Vec<String> {
    let Some(ScanItem::Valid(release)) = stored(db, key).await else {
        panic!("{key} is a release that can be imported");
    };
    release.files.files.iter().map(|entry| entry.file.relative_path.clone()).collect()
}

/// Two discs picked out of three in one album folder read the album's own
/// files, which follow the folder as it changes; discs from different folders
/// read none; and the album's files go with one release at most.
#[tokio::test]
async fn releases_in_one_folder_read_its_files_and_only_one_grouping_does() {
    let (db, _temp, members) =
        scanned(&["Album/Disc 1", "Album/Disc 2", "Album/Disc 3", "Album/Disc 4", "Other/Disc 1"])
            .await;
    let tables = crate::ImportTables::new(db.clone());
    sidecar_in(&db, sidecar_of("Album", &["cover.jpg"])).await;

    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("discs"),
            members[..2].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("discs")).await,
        ["cover.jpg", "Disc 1/01.flac", "Disc 2/01.flac"]
    );

    let write = sidecar_in(&db, sidecar_of("Album", &["booklet.pdf", "cover.jpg"])).await;
    assert_eq!(write.regrouped().unwrap().written.len(), 1);
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("discs")).await,
        ["booklet.pdf", "cover.jpg", "Disc 1/01.flac", "Disc 2/01.flac"]
    );

    let error = tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("more"),
            members[2..4].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .expect_err("the album's files already go with a release");
    assert!(
        matches!(
            &error,
            bae_import_base::ImportError::GroupingBlocked {
                reason: GroupingBlock::FolderFilesTaken { folder, .. }
            } if folder == "Album"
        ),
        "{error}"
    );

    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("apart"),
            vec![members[2].clone(), members[4].clone()],
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("apart")).await,
        ["Album/Disc 3/01.flac", "Other/Disc 1/01.flac"]
    );

    // A zero-byte track among the folder's files makes the release that
    // reads them one that cannot be imported, as a folder holding it would be.
    let album = host_root("/music").join("Album");
    let broken = FolderSidecar {
        files: SidecarFiles::Invalid(vec![SkippedFile {
            relative_path: "bonus.flac".into(),
            file: bae_import_base::folder_scanner::FileVersion {
                path: album.join("bonus.flac"),
                size: 0,
                modified_at_ns: 1,
            },
            role: ProposedRole::DamagedAudio { damage: AudioDamage::Empty },
        }]),
        ..sidecar_of("Album", &[])
    };
    sidecar_in(&db, broken).await;
    let Some(ScanItem::Invalid(invalid)) =
        stored(&db, &bae_import_base::CandidateKey::grouping("discs")).await
    else {
        panic!("the release reading the broken files is invalid");
    };
    assert_eq!(invalid.reason(), InvalidReason::DamagedAudio { count: 1 });
    assert!(
        invalid.files.iter().any(|file| file.relative_path == "bonus.flac"),
        "the release lists the folder's broken file among its own: {:?}",
        invalid.files
    );
}

/// A release that reads a folder's own files takes them from the sidecar:
/// the sidecar goes, and the grouping that read it is rebuilt without them.
/// A sidecar written again takes them back from a stale release there.
#[tokio::test]
async fn a_release_reading_the_folders_files_replaces_its_sidecar() {
    let (db, _temp, members) = scanned(&["Album/Disc 1", "Album/Disc 2"]).await;
    let tables = crate::ImportTables::new(db.clone());
    sidecar_in(&db, sidecar_of("Album", &["cover.jpg"])).await;
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("discs"),
            members.clone(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();

    let album = candidate_with(
        &host_root("/music"),
        "Album",
        sidecar_owner_files(),
        bae_import_base::folder_scanner::ReleaseFileScope::Direct,
    );
    let write = scan_in(&db, ScanItem::Valid(album.clone())).await;
    assert_eq!(write.regrouped().unwrap().written.len(), 1);
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("discs")).await,
        ["Disc 1/01.flac", "Disc 2/01.flac"]
    );

    let write = sidecar_in(&db, sidecar_of("Album", &["cover.jpg"])).await;
    assert_eq!(write.superseded_keys(), [album.key()]);
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("discs")).await,
        ["cover.jpg", "Disc 1/01.flac", "Disc 2/01.flac"]
    );
}

/// The files of a release at the album folder itself: one track and the cover.
fn sidecar_owner_files() -> bae_import_base::folder_scanner::CategorizedFiles {
    let folder = host_root("/music").join("Album");
    bae_import_base::folder_scanner::CategorizedFiles {
        files: vec![
            CandidateFile {
                file: ScannedFile::new(folder.join("00.flac"), "00.flac".into(), 1_000, 1)
                    .with_test_flac_audio(),
                role: FileRole::Audio,
            },
            CandidateFile {
                file: ScannedFile::new(folder.join("cover.jpg"), "cover.jpg".into(), 10, 1),
                role: FileRole::Artwork,
            },
        ],
        parts: Vec::new(),
    }
}

/// A grouping whose releases come to sit in a folder whose files another
/// grouping already reads is blocked, saying so, rather than reading them a
/// second time; separating the other lets it read them.
#[tokio::test]
async fn a_grouping_that_comes_to_read_taken_files_waits_for_them() {
    let (db, _temp, members) =
        scanned(&["Album/Disc 1", "Album/Disc 2", "Album/Disc 3/Audio", "Album/Disc 4/Audio"])
            .await;
    let tables = crate::ImportTables::new(db.clone());
    sidecar_in(&db, sidecar_of("Album", &["cover.jpg"])).await;
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("first"),
            members[..2].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    // Each of these sits in a disc folder of its own, so none is shared.
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("second"),
            members[2..].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    assert!(!release_files(&db, &bae_import_base::CandidateKey::grouping("second"))
        .await
        .contains(&"cover.jpg".to_string()));

    // The disc folders gain files of their own, which the releases below them
    // take in: now both sit directly in the album folder.
    for member in &members[2..] {
        let mut lent = member.clone();
        lent.file_root = lent.path.parent().unwrap().to_path_buf();
        scan_in(&db, ScanItem::Valid(lent)).await;
    }
    let error = tables
        .load_release_candidate(&bae_import_base::CandidateKey::grouping("second"))
        .await
        .unwrap()
        .expect_err("the album's files already go with the first release");
    assert!(
        matches!(&error, GroupingBlock::FolderFilesTaken { folder, .. } if folder == "Album"),
        "{error}"
    );
    assert!(release_files(&db, &bae_import_base::CandidateKey::grouping("first"))
        .await
        .contains(&"cover.jpg".to_string()));

    let (_, regrouped) = tables
        .separate_picked_grouping(
            &bae_import_base::CandidateKey::grouping("first"),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    assert_eq!(regrouped.written.len(), 1);
    assert!(tables
        .load_release_candidate(&bae_import_base::CandidateKey::grouping("second"))
        .await
        .unwrap()
        .unwrap()
        .is_some());
    assert!(release_files(&db, &bae_import_base::CandidateKey::grouping("second"))
        .await
        .contains(&"cover.jpg".to_string()));
}

/// Groupings sitting in a folder with no files of its own contend for
/// nothing, so any number may. Once the folder has files, none of them reads
/// them while several sit there — each is blocked, saying so — and separating
/// one lets the other read them.
#[tokio::test]
async fn groupings_contend_only_for_files_that_are_there() {
    let (db, _temp, members) = scanned(&["Box/CD1", "Box/CD2", "Box/CD3", "Box/CD4"]).await;
    let tables = crate::ImportTables::new(db.clone());
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("first"),
            members[..2].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("second"),
            members[2..].to_vec(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();

    let write = sidecar_in(&db, sidecar_of("Box", &["cover.jpg"])).await;
    assert!(write.regrouped().unwrap().written.is_empty());
    for key in [
        bae_import_base::CandidateKey::grouping("first"),
        bae_import_base::CandidateKey::grouping("second"),
    ] {
        let error = tables
            .load_release_candidate(&key)
            .await
            .unwrap()
            .expect_err("the box's files would go with two releases");
        assert_eq!(error, GroupingBlock::FolderFilesContested { folder: "Box".into() });
    }

    let (_, regrouped) = tables
        .separate_picked_grouping(
            &bae_import_base::CandidateKey::grouping("first"),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    assert_eq!(regrouped.written.len(), 1);
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("second")).await,
        ["cover.jpg", "CD3/01.flac", "CD4/01.flac"]
    );
}

/// Files still downloading into the folder hold the grouping back, as a
/// download holds back a release, until the download ends.
#[tokio::test]
async fn a_grouping_waits_for_its_folders_files_to_finish_downloading() {
    let (db, _temp, members) = scanned(&["Album/Disc 1", "Album/Disc 2"]).await;
    let tables = crate::ImportTables::new(db.clone());
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("discs"),
            members.clone(),
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    sidecar_in(&db, FolderSidecar { files: SidecarFiles::Downloading, ..sidecar_of("Album", &[]) })
        .await;
    let error = tables
        .load_release_candidate(&bae_import_base::CandidateKey::grouping("discs"))
        .await
        .unwrap()
        .expect_err("the album's files are not known yet");
    assert_eq!(error, GroupingBlock::FolderFilesDownloading { folder: "Album".into() });

    sidecar_in(&db, sidecar_of("Album", &["cover.jpg"])).await;
    assert_eq!(
        release_files(&db, &bae_import_base::CandidateKey::grouping("discs")).await,
        ["cover.jpg", "Disc 1/01.flac", "Disc 2/01.flac"]
    );
}

/// The release reading a folder's files is found by the index of each
/// folder's one reader, not by reading every grouping in the folder.
#[tokio::test]
async fn the_folder_files_reader_is_found_by_its_index() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let plan = db
        .read(|sql| {
            let reader = super::ParentFilesReaderParams {
                folder: b"/music/Album".to_vec(),
                key: bae_import_base::CandidateKey::grouping("grouping"),
            };
            Ok(bae_store::test_fixtures::query_plan::plan_of(&sql, &reader)?)
        })
        .await
        .unwrap();
    assert!(
        plan.iter().any(|step| step.contains("USING INDEX release_grouping_parent_reader")),
        "the reader is found by its index: {plan:?}"
    );
}

/// A grouping that goes finds the release it reads as one by the grouping
/// index, which holds no scanned release outside a grouping: removing it
/// reads no other release.
#[test]
fn a_grouping_going_finds_its_release_by_its_index() {
    let conn = rusqlite::Connection::open_in_memory().expect("an in-memory database opens");
    crate::TEST_SCHEMA.open_bare_library(&conn);
    let key = bae_import_base::CandidateKey::grouping("grouping");
    assert!(
        bae_store::test_fixtures::query_plan::opens_index(
            &conn,
            &super::DeleteGroupingParams { key: &key },
            "idx_scan_candidate_grouping",
        ),
        "the release is found by the grouping index"
    );
}
