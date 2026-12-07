//! The form a release editor opens on: the track ids the library keeps, the
//! catalog read an apply tells, and the file each track plays from.

use super::release_edit_tests::{insert_editable_tracks, make_mb_release_for_re_identify};
use crate::manager::tests::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;

#[tokio::test]
async fn release_edit_seed_uses_persisted_track_ids() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    let track = bae_records::DbTrack::new_test(&release.id, TRACK_1, "Track Title", 1);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    manager.records.insert_track(&track).await.unwrap();
    add_track_audio_sources(
        manager,
        &track,
        &[("track.flac", bae_records::source_audio::SourceAudioLayout::File)],
    )
    .await;

    let form = editor.open_release_edit(&release.id).await.unwrap();

    assert_eq!(form.opened.edit.tracks[0].id, track.id);
}

#[tokio::test]
async fn an_applied_catalog_s_form_keeps_the_persisted_track_ids() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    insert_editable_tracks(manager.library.manager(), &release.id, 2).await;
    let persisted_ids = manager
        .library
        .manager()
        .records
        .get_tracks_for_release(&release.id)
        .await
        .unwrap()
        .into_iter()
        .map(|track| track.id)
        .collect::<Vec<_>>();

    let source_release_id = "reset-editor-release";
    let source_group_id = "reset-editor-group";
    let response = make_mb_release_for_re_identify(source_release_id, source_group_id, 2);
    let raw_json = serde_json::to_string(&response).unwrap();
    manager.fakes.seed_musicbrainz_release(source_release_id, raw_json);
    manager.fakes.seed_musicbrainz_release_group(
        source_group_id,
        r#"{"id":"reset-editor-group"}"#.to_string(),
    );
    let library = manager.library.release_editor();
    let form = library.open_release_edit(&release.id).await.unwrap();
    let applied = library
        .apply_release_edit_catalog(
            form,
            &bae_identify::PressingLink {
                record: LookupRef::new(LookupCatalog::MusicBrainz, source_release_id),
                partners: vec![],
            },
            &bae_import::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
    assert_eq!(
        applied.edit.tracks.into_iter().map(|track| track.id).collect::<Vec<_>>(),
        persisted_ids
    );
}

/// Applying a catalog release the library doesn't hold tells the read it
/// waits on, and that the read ended.
#[tokio::test]
async fn an_applied_catalog_tells_its_catalog_read() {
    use bae_catalogs::catalog::Catalog;
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    insert_editable_tracks(manager.library.manager(), &release.id, 2).await;
    let source_release_id = "steps-editor-release";
    let source_group_id = "steps-editor-group";
    let response = make_mb_release_for_re_identify(source_release_id, source_group_id, 2);
    manager
        .fakes
        .seed_musicbrainz_release(source_release_id, serde_json::to_string(&response).unwrap());
    manager.fakes.seed_musicbrainz_release_group(
        source_group_id,
        r#"{"id":"steps-editor-group"}"#.to_string(),
    );
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let keep = told.clone();
    let steps =
        bae_import::CatalogApplySteps::recorded(move |step| keep.lock().unwrap().push(step));
    let form = manager.library.release_editor().open_release_edit(&release.id).await.unwrap();

    manager
        .library
        .release_editor()
        .apply_release_edit_catalog(
            form,
            &bae_identify::PressingLink {
                record: LookupRef::new(LookupCatalog::MusicBrainz, source_release_id),
                partners: vec![],
            },
            &steps,
        )
        .await
        .unwrap();

    assert_eq!(
        *told.lock().unwrap(),
        vec![Some(bae_import::CatalogApplyStep::ReadingRelease(Catalog::MusicBrainz)), None,]
    );
}

#[tokio::test]
async fn release_edit_seed_refuses_a_track_without_stored_audio() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    let track = bae_records::DbTrack::new_test(&release.id, TRACK_1, "Track Title", 1);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    manager.records.insert_track(&track).await.unwrap();

    let error = editor
        .open_release_edit(&release.id)
        .await
        .expect_err("an editor seed needs the track's stored audio relationship");

    assert!(error.to_string().contains(&track.id), "{error}");
}

#[tokio::test]
async fn release_edit_seed_names_the_file_each_track_s_body_plays_from() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let album = create_test_album();
    let mut release = create_test_release(&album.id);
    release.pressing.facts = bae_types::pressing::made_of(bae_types::pressing::Medium::Cd, 2);
    let first = bae_records::DbTrack::new_test(&release.id, TRACK_1, "First Track", 1);
    let mut second = bae_records::DbTrack::new_test(&release.id, TRACK_2, "Second Track", 1);
    let second_disc = bae_records::DbReleaseMedium::new(
        &coven::UuidIds,
        &release.id,
        std::num::NonZeroU16::new(2).expect("disc 2"),
        bae_types::mediums::ReleaseMedium::one_sided(Some(bae_types::pressing::Medium::Cd)),
        time::UtcDateTime::now(),
    );
    second.medium_id.clone_from(&second_disc.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    manager.records.insert_release_medium(&second_disc).await.unwrap();
    manager.records.insert_track(&first).await.unwrap();
    manager.records.insert_track(&second).await.unwrap();
    add_track_audio_sources(
        manager,
        &first,
        &[("first.flac", bae_records::source_audio::SourceAudioLayout::File)],
    )
    .await;
    add_track_audio_sources(
        manager,
        &second,
        &[
            ("pregap.flac", bae_records::source_audio::SourceAudioLayout::Cue),
            ("body.flac", bae_records::source_audio::SourceAudioLayout::Cue),
        ],
    )
    .await;
    store_test_cover(manager, &release.id, b"cover").await;

    let form = editor.open_release_edit(&release.id).await.unwrap();
    let draft = editor.release_edit_parts(&form).await;

    assert_eq!(draft.head.cover.map(|cover| cover.id), Some(release.id.clone()));
    let sides = draft.sides.expect("the release has tracks");
    assert_eq!(
        sides.iter().map(|side| &side.side).collect::<Vec<_>>(),
        [
            &bae_types::mediums::TrackSide::Disc { disc: 1 },
            &bae_types::mediums::TrackSide::Disc { disc: 2 },
        ]
    );
    let bae_import::TrackTableRun::Track(first_row) = &sides[0].runs[0] else {
        panic!("a track on its own file is a run of its own");
    };
    assert_eq!(first_row.track.id, first.id);
    assert_eq!(first_row.audition, bae_import::TrackAudition::LibraryTrack);
    // A pregap stored in the file before is not the track's source.
    let bae_import::TrackTableRun::Track(second_row) = &sides[1].runs[0] else {
        panic!("the one track of its disc is a run of its own");
    };
    assert_eq!(second_row.track.id, second.id);
    assert_eq!(second_row.track.title, "Second Track");
    assert_eq!(second_row.source, bae_import::TrackSource::File { name: "body.flac".to_string() });
    assert!(matches!(
        draft.head.source_audio,
        Some(bae_records::source_audio::SourceAudioSummary::Mixed { .. })
    ));
}
