use crate::test_playback_behavior::support::*;

/// `fixture`'s playback playing its first track with the queue's context
/// holding the rest of the release, and that release's id.
async fn playing_first_track(fixture: &PlaybackTestFixture) -> String {
    let release_id = fixture
        .library
        .manager()
        .get_track_display(&fixture.track_ids[0])
        .await
        .expect("read the first track's release")
        .release_id;
    let mut progress = fixture.playback_handle.subscribe_progress();
    let played = fixture
        .playback_handle
        .play_release(release_id.clone(), Some(fixture.track_ids[0].clone()), false)
        .await
        .expect("the play is answered");
    assert_eq!(played, bae_playback::PlayOutcome::Playing);
    bae_playback::test_capture::wait_until_playing(&mut progress, &fixture.track_ids[0]).await;
    release_id
}

/// `fixture`'s playback paused on its first track with the queue's context
/// holding the rest of the release, and that release's id.
async fn paused_on_first_track(fixture: &PlaybackTestFixture) -> String {
    let release_id = playing_first_track(fixture).await;
    fixture.playback_handle.pause();
    release_id
}

/// What the now-playing value shows for `track_id`, once a value shows it
/// paused and `accept` takes what it shows. The system media controls are
/// handed the same value, so they must show it too.
async fn now_playing_until(
    values: &bae_store::live_query::LiveValues<bae_playback::NowPlayingValues>,
    track_id: &str,
    what: &str,
    accept: impl Fn(&bae_playback::TrackDisplay) -> bool,
) -> bae_playback::TrackDisplay {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = values.next().await.expect("the playback values resolve");
            let media_control = value.playback.media_control();
            let PlaybackState::Paused { track, .. } = value.playback.state else {
                continue;
            };
            let bae_playback::NowPlayingDisplay::Library { track: listed } = track.display else {
                continue;
            };
            let display = listed.display;
            if track.track.track_id != track_id || !accept(&display) {
                continue;
            }
            assert_eq!(
                media_control,
                bae_playback::MediaControlPlayback::Library,
                "the media controls show the library's paused track"
            );
            return display;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the now-playing value never showed {what}"))
}

/// The queue's first upcoming item once `accept` takes it.
async fn first_upcoming_until(
    queue: &mut FirstUpcoming,
    accept: impl Fn(&bae_playback::QueueItem) -> bool,
) -> bae_playback::QueueItem {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = queue
                .next_inline()
                .await
                .expect("the queue's upcoming read stays open")
                .result
                .expect("the queue's upcoming read resolves");
            if let Some((item, _key)) =
                value.rows.into_iter().next().filter(|(item, _key)| accept(item))
            {
                return item;
            }
        }
    })
    .await
    .expect("the queue shows the edit")
}

/// The queue's upcoming window over its first track.
type FirstUpcoming = coven::ReconfigurableLiveQuery<
    bae_store::ListWindow,
    bae_store::WindowRead<bae_playback::QueueItem>,
    bae_store::DbError,
>;

/// The queue's upcoming read over its first track.
fn first_upcoming(library: &TestLibrary) -> FirstUpcoming {
    library.manager().subscribe_upcoming_window(false, bae_store::ListWindow::top(1))
}

/// Changing the cover of the release the paused track is on shows the new
/// cover for that track in the now-playing value and on the queue's rows,
/// with no track change.
#[tokio::test(flavor = "multi_thread")]
async fn a_changed_cover_reaches_the_paused_track_and_the_queue() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let release_id = paused_on_first_track(fixture).await;
        let track_id = fixture.track_ids[0].clone();
        let values = playback_values(fixture);
        let mut queue = first_upcoming(&fixture.library);
        let before =
            now_playing_until(&values, &track_id, "the paused track", |_| true).await.cover_image;
        first_upcoming_until(&mut queue, |item| item.track.display.cover_image == before).await;

        let image_dir = bae_util::test_files::TestFolder::new();
        let image_path = image_dir.path().join("front.gif");
        let image_bytes = bae_util::test_cover_art::SOLID_GIF.to_vec();
        image_dir.write(&image_path, &image_bytes);
        let file = bae_records::NewReleaseFile::new(
            &release_id,
            "front.gif",
            bae_util::content_type::ContentType::Gif,
            bae_records::ReleaseFileRole::Artwork,
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            time::UtcDateTime::now(),
        );
        fixture.library.manager().add_external_file_for_test(&file, &image_path).await.unwrap();
        fixture
            .library
            .manager()
            .change_cover(
                &release_id,
                bae_library::CoverSelection::ReleaseImage { file_id: file.id },
            )
            .await
            .unwrap();

        let changed = |cover: &Option<bae_records::ImageRef>| {
            cover.as_ref().is_some_and(|cover| {
                cover.id == release_id
                    && before.as_ref().is_none_or(|before| before.version != cover.version)
            })
        };
        let after = now_playing_until(&values, &track_id, "the new cover", |display| {
            changed(&display.cover_image)
        })
        .await
        .cover_image;
        let upcoming =
            first_upcoming_until(&mut queue, |item| changed(&item.track.display.cover_image)).await;
        assert_eq!(upcoming.track.display.cover_image, after, "the queue shows the same cover");
    })
    .await;
}

/// Rating the paused track shows this person's rating in the now-playing
/// value, with no track change.
#[tokio::test(flavor = "multi_thread")]
async fn a_rating_reaches_the_paused_track() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        paused_on_first_track(fixture).await;
        let track_id = fixture.track_ids[0].clone();
        let values = playback_values(fixture);
        let rating = |value: &bae_playback::NowPlayingValues| match &value.playback.state {
            PlaybackState::Paused { track, .. } if track.track.track_id == track_id => match &track
                .display
            {
                bae_playback::NowPlayingDisplay::Library { track: listed } => Some(listed.rating),
                bae_playback::NowPlayingDisplay::Removed => None,
            },
            _ => None,
        };

        let profiles = fixture.library.profiles();
        bae_library::test_libraries::own_profile(profiles).await;
        profiles
            .set_rating(
                bae_members::collections::RatingTarget::Track(track_id.clone()),
                Some(bae_members::collections::Stars::Four),
            )
            .await
            .unwrap();

        tokio::time::timeout(HANG_GUARD, async {
            loop {
                let value = values.next().await.expect("the playback values resolve");
                if rating(&value)
                    == Some(bae_members::profiles::TrackRating::Stars(Some(
                        bae_members::collections::Stars::Four,
                    )))
                {
                    return;
                }
            }
        })
        .await
        .expect("the now-playing value never showed the rating");
    })
    .await;
}

/// Renaming the paused track and its album shows the new names in the
/// now-playing value and on the queue's rows, with no track change.
#[tokio::test(flavor = "multi_thread")]
async fn renamed_titles_reach_the_paused_track_and_the_queue() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let release_id = paused_on_first_track(fixture).await;
        let track_id = fixture.track_ids[0].clone();
        let values = playback_values(fixture);
        let mut queue = first_upcoming(&fixture.library);
        now_playing_until(&values, &track_id, "the paused track", |_| true).await;
        first_upcoming_until(&mut queue, |_| true).await;

        let manager = fixture.library.manager();
        let mut edit =
            manager.open_release_edit(&release_id).await.expect("open the release's editor").edit;
        edit.album_title = "Renamed Album".to_string();
        edit.tracks[0].title = "Renamed Opening Track".to_string();
        edit.tracks[1].title = "Renamed Second Track".to_string();
        let edit = edit.shape().expect("the edit shapes").metadata;
        fixture
            .library
            .manager()
            .apply_release_metadata_user_edit(&release_id, &edit)
            .await
            .expect("apply the edit");

        now_playing_until(&values, &track_id, "the new names", |display| {
            display.title == "Renamed Opening Track" && display.album_title == "Renamed Album"
        })
        .await;
        first_upcoming_until(&mut queue, |item| {
            item.track.display.title == "Renamed Second Track"
                && item.track.display.album_title == "Renamed Album"
        })
        .await;
    })
    .await;
}

/// While a track plays its positions move, and no playback value follows
/// them: a value is sent only when one changes.
#[tokio::test(flavor = "multi_thread")]
async fn a_playing_track_moves_its_positions_without_sending_a_value() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        playing_first_track(fixture).await;
        let track_id = fixture.track_ids[0].clone();
        let values = playback_values(fixture);
        let mut positions = fixture.playback_handle.subscribe_positions();
        let value = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("the playing value arrives")
            .expect("the playback values resolve");
        let PlaybackState::Playing { track } = &value.playback.state else {
            panic!("the first value shows the track playing, not {:?}", value.playback.state);
        };
        assert_eq!(track.track.track_id, track_id);

        let mut seen = Vec::new();
        while seen.len() < 3 {
            // The positions take each report before the progress feed shows it.
            play_report(&fixture.playback_handle, &fixture.audio_clock, &mut fixture.progress_rx)
                .await;
            let position = positions.positions().library;
            if let Some(position) = position.filter(|position| position.track_id == track_id) {
                seen.push(position.position_ms);
            }
        }
        assert!(
            seen.windows(2).all(|pair| pair[0] < pair[1]),
            "the position moves forward: {seen:?}"
        );
        // A volume change commits after those positions, so its value comes
        // after any value they would have sent: the next value must be it,
        // the first value with only the volume changed.
        fixture
            .playback_handle
            .set_volume(SENTINEL_VOLUME)
            .await
            .expect("playback stores the volume");
        let next = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("the volume's value arrives")
            .expect("the playback values resolve");
        let mut expected = value.clone();
        expected.playback.volume = SENTINEL_VOLUME;
        assert_eq!(next, expected, "no playback value follows the positions");
    })
    .await;
}
