use super::*;
use bae_playback::{tables::PlaybackNowRow, PlaybackChange};
use bae_records::test_fixtures::{
    aggregate_ordering::queue_db, person_album_release, test_records, RELEASE_A, TRACK_A,
};
use bae_track_audio::PreviewTarget;
use bae_util::test_channels::HANG_GUARD;

#[tokio::test]
async fn the_media_controls_show_the_preview_only_while_it_is_held() {
    let (store, _home) = queue_db(bae_app_base::SCHEMA).await;
    let row = PlaybackNowRow::new(store.clone());
    let mut controls = subscribe_media_control(&store);
    assert_eq!(
        tokio::time::timeout(HANG_GUARD, controls.next_inline()).await.unwrap().unwrap().unwrap(),
        BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Stopped }
    );

    let track = PlayingTrack { track_id: TRACK_A.to_string(), duration_ms: Some(1_000) };
    row.apply(&PlaybackChange::State(PlaybackState::Playing { track })).await.unwrap();
    let library =
        tokio::time::timeout(HANG_GUARD, controls.next_inline()).await.unwrap().unwrap().unwrap();
    assert!(matches!(
        library,
        BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Playing { .. } }
    ));

    let target = PreviewTarget::whole_file("/music/clip.flac".into());
    row.apply(&PlaybackChange::Preview(PreviewState::Paused {
        target: target.clone(),
        duration_ms: 2_000,
    }))
    .await
    .unwrap();
    assert_eq!(
        tokio::time::timeout(HANG_GUARD, controls.next_inline()).await.unwrap().unwrap().unwrap(),
        BridgeMediaControlPlayback::Preview {
            target: bae_bridge_shared::BridgePreviewTarget::from_core(target),
            duration_ms: 2_000,
            is_playing: false,
        }
    );

    row.apply(&PlaybackChange::Preview(PreviewState::Idle)).await.unwrap();
    assert_eq!(
        tokio::time::timeout(HANG_GUARD, controls.next_inline()).await.unwrap().unwrap().unwrap(),
        library
    );
}

#[tokio::test]
async fn the_timeline_read_returns_the_stored_library_and_preview_lines() {
    use crate::types::{BridgePlaybackTimeline, BridgePreviewTimelinePoint, BridgeTimelinePoint};
    use bae_playback::{
        tables::PlaybackTimelineRow, PlaybackTimeline, PreviewTimelinePoint, TimelinePoint,
    };

    let (store, _home) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let row = PlaybackTimelineRow::new(store.clone());
    let mut timeline = super::timeline::subscribe(&store);
    let next = async |timeline: &mut coven::LiveQuery<BridgePlaybackTimeline, DbError>| {
        tokio::time::timeout(HANG_GUARD, timeline.next_inline()).await.unwrap().unwrap().unwrap()
    };
    assert_eq!(next(&mut timeline).await, BridgePlaybackTimeline { library: None, preview: None });

    let clip = PreviewTarget::sample_range("/music/clip.flac".into(), 44_100, None);
    let library = TimelinePoint {
        track_id: "track-1".to_string(),
        position_ms: -1_500,
        duration_ms: None,
        moving: true,
        at_ms: 1_700_000_000_000,
        seeks: 2,
    };
    let preview = PreviewTimelinePoint {
        target: clip.clone(),
        position_ms: 2_500,
        duration_ms: 30_000,
        moving: false,
        at_ms: 1_700_000_000_250,
        seeks: 1,
    };
    row.write(&PlaybackTimeline { library: Some(library), preview: Some(preview.clone()) })
        .await
        .unwrap();
    let shown_preview = BridgePreviewTimelinePoint {
        target: bae_bridge_shared::BridgePreviewTarget::from_core(clip),
        position_ms: 2_500,
        duration_ms: 30_000,
        moving: false,
        at_ms: 1_700_000_000_250,
        seeks: 1,
    };
    assert_eq!(
        next(&mut timeline).await,
        BridgePlaybackTimeline {
            library: Some(BridgeTimelinePoint {
                track_id: "track-1".to_string(),
                position_ms: -1_500,
                duration_ms: None,
                moving: true,
                at_ms: 1_700_000_000_000,
                seeks: 2,
            }),
            preview: Some(shown_preview.clone()),
        }
    );
    row.write(&PlaybackTimeline { library: None, preview: Some(preview) }).await.unwrap();
    assert_eq!(
        next(&mut timeline).await,
        BridgePlaybackTimeline { library: None, preview: Some(shown_preview) }
    );
}

pub(super) async fn queue_tracks(
    count: usize,
) -> (Store, bae_util::test_files::TestFolder, Vec<String>) {
    let (store, home) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let tracks: Vec<_> = (0..count)
        .map(|i| {
            (bae_util::test_ids::test_uuid(&format!("queue-track-{i}")), format!("Track Title {i}"))
        })
        .collect();
    let rows: Vec<_> = tracks.iter().map(|(id, title)| (id.as_str(), title.as_str())).collect();
    person_album_release().tracks(RELEASE_A, &rows).write(&test_records(&store)).await;
    (store, home, tracks.into_iter().map(|(id, _)| id).collect())
}

async fn next_playback_value(
    values: &mut coven::LiveQuery<BridgePlaybackValues, DbError>,
) -> BridgePlaybackValues {
    tokio::time::timeout(HANG_GUARD, values.next_inline()).await.unwrap().unwrap().unwrap()
}

#[tokio::test]
async fn up_nexts_count_and_entries_come_in_one_answer() {
    use bae_playback::tables::{ManualPlace, PlaybackQueueTables};

    let (store, _home, tracks) = queue_tracks(2).await;
    let mut up_next = super::queue::subscribe_up_next(&store);
    let mut next = async || {
        tokio::time::timeout(HANG_GUARD, up_next.next_inline()).await.unwrap().unwrap().unwrap()
    };
    let empty = next().await;
    assert_eq!((empty.count, empty.entries.len()), (0, 0));

    PlaybackQueueTables::new(store.clone()).add_manual(tracks, ManualPlace::End).await.unwrap();
    let added = next().await;
    assert_eq!((added.count, added.entries.len()), (2, 2));
}

#[tokio::test]
async fn now_playing_lists_the_unprepared_track_and_then_shows_its_removal() {
    let (store, _home, tracks) = queue_tracks(2).await;
    let row = PlaybackNowRow::new(store.clone());
    let mut values = subscribe_playback_values(&store);
    let track = |index: usize| PlayingTrack { track_id: tracks[index].clone(), duration_ms: None };
    row.apply(&PlaybackChange::State(PlaybackState::Playing { track: track(0) })).await.unwrap();
    let first = next_playback_value(&mut values).await.state;
    assert!(matches!(
        first,
        BridgePlaybackValueState::Playing { track: BridgeNowPlayingTrack {
            display: BridgeNowPlayingDisplay::Library { track }, ..
        } } if track.display.title == "Track Title 0"
    ));

    row.apply(&PlaybackChange::State(PlaybackState::Loading {
        track: LoadingTrack::Unprepared(tracks[1].clone()),
        waits_on_storage: false,
    }))
    .await
    .unwrap();
    let loading = next_playback_value(&mut values).await.state;
    assert!(matches!(
        loading,
        BridgePlaybackValueState::Loading {
            track: BridgeLoadingTrack::Unprepared {
                track_id, display: BridgeNowPlayingDisplay::Library { track },
            }, ..
        } if track_id == tracks[1] && track.display.title == "Track Title 1"
    ));

    row.apply(&PlaybackChange::State(PlaybackState::Playing { track: track(1) })).await.unwrap();
    next_playback_value(&mut values).await;
    bae_records::test_fixtures::delete_release(&test_records(&store), RELEASE_A).await;
    let removed = next_playback_value(&mut values).await.state;
    assert!(matches!(
        removed,
        BridgePlaybackValueState::Playing { track: BridgeNowPlayingTrack {
            track, display: BridgeNowPlayingDisplay::Removed,
        } } if track.track_id == tracks[1]
    ));
}

#[cfg(desktop)]
#[tokio::test]
async fn the_playing_track_and_queue_follow_library_edits() {
    use bae_playback::tables::{ContextFill, PlaybackQueueTables, ReleaseStart};
    use bae_records::test_fixtures::ALBUM_A;
    use bae_store::ListWindow;

    let (store, home, tracks) = queue_tracks(2).await;
    let library = bae_app_base::test_libraries::TestLibrary::open(
        store.clone(),
        bae_app_dir::AppDir::under_home(home.path()).unwrap(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    PlaybackQueueTables::new(store.clone())
        .fill(ContextFill::Release {
            release_id: RELEASE_A.to_string(),
            start: ReleaseStart::First,
        })
        .await
        .unwrap();
    PlaybackNowRow::new(store.clone())
        .apply(&PlaybackChange::State(PlaybackState::Paused {
            track: PlayingTrack { track_id: tracks[0].clone(), duration_ms: None },
            reason: bae_playback::PlaybackPauseReason::Manual,
        }))
        .await
        .unwrap();

    let mut values = subscribe_playback_values(&store);
    let mut queue = super::upcoming::subscribe_upcoming_window(&store, false, ListWindow::top(1));
    let next_track = async |values: &mut coven::LiveQuery<BridgePlaybackValues, DbError>| {
        match next_playback_value(values).await.state {
            BridgePlaybackValueState::Paused {
                track:
                    BridgeNowPlayingTrack {
                        display: BridgeNowPlayingDisplay::Library { track }, ..
                    },
                ..
            } => track,
            state => panic!("the playback row names a paused library track: {state:?}"),
        }
    };
    let next_queue_track = async |queue: &mut coven::ReconfigurableLiveQuery<
        ListWindow,
        bae_store::WindowRead<crate::types::BridgeUpcomingEntry>,
        DbError,
    >| {
        let window: bae_store::WindowRead<crate::types::BridgeUpcomingEntry> =
            tokio::time::timeout(HANG_GUARD, queue.next_inline())
                .await
                .unwrap()
                .unwrap()
                .result
                .unwrap();
        window.rows.into_iter().next().unwrap().0.entry.track
    };
    let first = next_track(&mut values).await;
    let second = next_queue_track(&mut queue).await;
    assert_eq!(first.track_id, tracks[0]);
    assert_eq!(second.track_id, tracks[1]);

    let records = library.records();
    records
        .save_release_metadata_for_test(RELEASE_A, |rows| {
            assert_eq!(rows.album.id, ALBUM_A);
            rows.album.title = "Renamed Album".to_string();
            for (id, track) in rows.track_updates.iter_mut() {
                if id == &tracks[0] {
                    track.title = "Renamed First Track".to_string();
                }
                if id == &tracks[1] {
                    track.title = "Renamed Second Track".to_string();
                }
            }
        })
        .await
        .unwrap();
    let renamed = next_track(&mut values).await;
    assert_eq!(renamed.display.title, "Renamed First Track");
    assert_eq!(renamed.display.album_title, "Renamed Album");
    let renamed = next_queue_track(&mut queue).await;
    assert_eq!(renamed.display.title, "Renamed Second Track");
    assert_eq!(renamed.display.album_title, "Renamed Album");

    let profiles = library.profiles();
    bae_app_base::test_libraries::own_profile(profiles).await;
    profiles
        .set_rating(
            bae_members::collections::RatingTarget::Track(tracks[0].clone()),
            Some(bae_members::collections::Stars::Four),
        )
        .await
        .unwrap();
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            if matches!(
                next_track(&mut values).await.rating,
                bae_bridge_shared::BridgeTrackRating::Stars {
                    mine: Some(bae_bridge_shared::BridgeStars::Four)
                }
            ) {
                break;
            }
        }
    })
    .await
    .expect("the playing track shows the new rating");

    let image_path = home.path().join("front.gif");
    home.write(&image_path, bae_util::test_cover_art::SOLID_GIF);
    let file = bae_records::NewReleaseFile::new(
        RELEASE_A,
        "front.gif",
        bae_util::content_type::ContentType::Gif,
        bae_records::ReleaseFileRole::Artwork,
        coven::IdSource::new_id(&coven::UuidIds).to_string(),
        time::UtcDateTime::now(),
    );
    library.manager().add_external_file_for_test(&file, &image_path).await.unwrap();
    library
        .manager()
        .change_cover(RELEASE_A, bae_app_base::CoverSelection::ReleaseImage { file_id: file.id })
        .await
        .unwrap();
    let cover = tokio::time::timeout(HANG_GUARD, async {
        loop {
            if let Some(cover) = next_track(&mut values).await.display.cover_image {
                if cover.id == RELEASE_A && first.display.cover_image.as_ref() != Some(&cover) {
                    break cover;
                }
            }
        }
    })
    .await
    .expect("the playing track shows the new cover");
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            if next_queue_track(&mut queue).await.display.cover_image.as_ref() == Some(&cover) {
                break;
            }
        }
    })
    .await
    .expect("the queue shows the same cover");
}
