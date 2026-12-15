use bae_app_base::test_libraries::{own_profile, storage_library};
use bae_members::profiles::HistorySharing;
use bae_util::test_ids::test_uuid;
use std::time::Duration;

#[tokio::test]
async fn qualifying_plays_keep_their_identity_and_original_audience() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let person = own_profile(library.profiles()).await;
    let release = test_uuid("history-release");
    let track = test_uuid("history-track");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("history-album"), "Listening"),
        &release,
        &[(&track, "Interlude")],
    )
    .await;
    let started = bae_util::timestamp::parse_rfc3339("2026-10-18T16:30:00Z").unwrap();
    let mut private_play = profiles
        .begin_play(
            coven::IdSource::new_id(&coven::UuidIds),
            &track,
            Some(Duration::from_secs(40)),
            started,
            started.date(),
        )
        .await
        .unwrap()
        .expect("recorded");
    private_play.set_played(Duration::from_secs(19));
    assert!(!profiles.record_play(&private_play).await.unwrap());
    assert!(profiles.history().await.unwrap().is_empty());
    private_play.set_played(Duration::from_secs(20));
    assert!(profiles.record_play(&private_play).await.unwrap());
    let private = coven::Audience::Circle(person.private_circle);
    let rows = profiles.history().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, private_play.entry().id);
    assert_eq!(rows[0].member, person.id);
    assert_eq!(rows[0].audience, private);
    assert_eq!(rows[0].started_at, started);
    library.profiles().set_history_sharing(HistorySharing::Household).await.unwrap();
    private_play.set_played(Duration::from_secs(24));
    profiles.record_play(&private_play).await.unwrap();
    assert_eq!(profiles.history().await.unwrap()[0].audience, private);
    let mut shared = profiles
        .begin_play(
            coven::IdSource::new_id(&coven::UuidIds),
            &track,
            Some(Duration::from_secs(100)),
            started,
            started.date(),
        )
        .await
        .unwrap()
        .expect("recorded");
    library.profiles().set_history_sharing(HistorySharing::Private).await.unwrap();
    shared.set_played(Duration::from_secs(29));
    assert!(!profiles.record_play(&shared).await.unwrap());
    shared.set_played(Duration::from_secs(30));
    profiles.record_play(&shared).await.unwrap();
    shared.set_played(Duration::from_secs(62));
    profiles.record_play(&shared).await.unwrap();
    profiles.record_play(&shared).await.unwrap();
    let rows = profiles.history().await.unwrap();
    assert_eq!(rows.len(), 2);
    let row = rows.iter().find(|row| row.id == shared.entry().id).unwrap();
    assert_eq!((row.member, &row.audience), (person.id, &coven::Audience::Store));
    assert_eq!(row.played, Duration::from_secs(62));
    assert_ne!(row.id, private_play.entry().id);
    let mut unknown = profiles
        .begin_play(coven::IdSource::new_id(&coven::UuidIds), &track, None, started, started.date())
        .await
        .unwrap()
        .expect("recorded");
    unknown.set_played(Duration::from_secs(8));
    assert!(!profiles.record_play(&unknown).await.unwrap());
    unknown.finish_at(Duration::from_secs(8));
    assert!(profiles.record_play(&unknown).await.unwrap());
    library.manager().close().await.unwrap();
}

/// Off keeps no record of new plays: not on this device, not in any circle.
/// A play begun before Off keeps the audience it began with.
#[tokio::test]
async fn off_records_no_new_plays_and_earlier_plays_keep_their_audience() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let release = test_uuid("off-release");
    let track = test_uuid("off-track");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("off-album"), "Listening"),
        &release,
        &[(&track, "Interlude")],
    )
    .await;
    let person = own_profile(library.profiles()).await;
    let started = bae_util::timestamp::parse_rfc3339("2026-10-18T16:30:00Z").unwrap();
    let mut before = profiles
        .begin_play(coven::IdSource::new_id(&coven::UuidIds), &track, None, started, started.date())
        .await
        .unwrap()
        .expect("a private setting keeps plays");

    library.profiles().set_history_sharing(HistorySharing::Off).await.unwrap();
    let off = profiles
        .begin_play(coven::IdSource::new_id(&coven::UuidIds), &track, None, started, started.date())
        .await
        .unwrap();
    assert!(off.is_none());
    before.set_played(Duration::from_secs(40));
    assert!(profiles.record_play(&before).await.unwrap());
    let rows = profiles.history().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].member, &rows[0].audience),
        (person.id, &coven::Audience::Circle(person.private_circle))
    );

    library.profiles().set_history_sharing(HistorySharing::Household).await.unwrap();
    assert!(profiles
        .begin_play(coven::IdSource::new_id(&coven::UuidIds), &track, None, started, started.date())
        .await
        .unwrap()
        .is_some());
    library.manager().close().await.unwrap();
}

/// History lists the plays newest first, each with its track and whose it
/// is; the newest play of each day opens the day, which the play's write
/// stores; and one person's History holds only their plays.
#[tokio::test]
async fn history_lists_plays_newest_first_under_their_days() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let person = own_profile(library.profiles()).await;
    let release = test_uuid("days-release");
    let (first, second) = (test_uuid("days-first"), test_uuid("days-second"));
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("days-album"), "Album Title"),
        &release,
        &[(&first, "First Track"), (&second, "Second Track")],
    )
    .await;
    // The second play began at 02:30 UTC on the 18th, while the device's
    // calendar still showed the 17th, so History keeps it under the 17th.
    for (track, started, played_on) in [
        (&first, "2026-10-17T12:00:00Z", (2026, time::Month::October, 17)),
        (&second, "2026-10-18T02:30:00Z", (2026, time::Month::October, 17)),
        (&first, "2026-10-18T12:05:00Z", (2026, time::Month::October, 18)),
    ] {
        let mut play = profiles
            .begin_play(
                coven::IdSource::new_id(&coven::UuidIds),
                track,
                Some(Duration::from_secs(40)),
                bae_util::timestamp::parse_rfc3339(started).unwrap(),
                time::Date::from_calendar_date(played_on.0, played_on.1, played_on.2).unwrap(),
            )
            .await
            .unwrap()
            .expect("recorded");
        play.set_played(Duration::from_secs(30));
        assert!(profiles.record_play(&play).await.unwrap());
    }
    let views = bae_views::LibraryViews::new(library.store().clone());

    let everyone = views
        .subscribe_history_window(None, bae_store::ListWindow::top(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let rows: Vec<_> = everyone
        .rows
        .iter()
        .map(|(row, _)| {
            (row.track.display.title.as_str(), row.played_on.to_string(), row.opens_day)
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("First Track", "2026-10-18".to_string(), true),
            ("Second Track", "2026-10-17".to_string(), true),
            ("First Track", "2026-10-17".to_string(), false),
        ]
    );
    let newest = &everyone.rows[0].0;
    assert_eq!(newest.member.member, person.id);
    assert_eq!(newest.member.name, person.name);
    let count = views.subscribe_history_count(None).next_inline().await.unwrap().unwrap();
    let menu = |chosen| {
        vec![bae_views::history::HistoryMember {
            member: person.id,
            name: person.name.clone(),
            chosen,
        }]
    };
    assert_eq!(
        count,
        bae_views::history::HistoryCount {
            plays: 3,
            members: menu(false),
            shown: bae_views::history::HistoryShown::Everyone,
        }
    );

    let own = views
        .subscribe_history_window(Some(person.id), bae_store::ListWindow::top(10))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert_eq!(own.rows.len(), 3);
    let own_counted =
        views.subscribe_history_count(Some(person.id)).next_inline().await.unwrap().unwrap();
    assert_eq!(
        own_counted,
        bae_views::history::HistoryCount {
            plays: 3,
            members: menu(true),
            shown: bae_views::history::HistoryShown::Member { name: person.name.clone() },
        }
    );
    let nobody = coven::MemberId(test_uuid("days-nobody").parse().unwrap());
    let none = views
        .subscribe_history_window(Some(nobody), bae_store::ListWindow::top(10))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert!(none.rows.is_empty());
    assert!(
        views.subscribe_history_count(Some(nobody)).next_inline().await.unwrap().is_err(),
        "History's menu offers only people with a profile, so a filter naming nobody fails"
    );
    library.manager().close().await.unwrap();
}

/// A window holds its limit of plays from its key on, `history_key_at` returns
/// the key of the play at a position, or of the last one past the end, and a
/// key's position is the number of plays before it. A play begun before a full
/// window's last one reruns neither that window nor the position of its key; a
/// play begun after them reruns both.
#[tokio::test]
async fn a_history_window_reads_from_its_key_and_reruns_for_its_own_plays() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let person = own_profile(library.profiles()).await;
    let track = test_uuid("window-track");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("window-album"), "Album Title"),
        &test_uuid("window-release"),
        &[(&track, "Track Title")],
    )
    .await;
    let record = |hour: u8| {
        let (profiles, track) = (&profiles, &track);
        async move {
            let started =
                bae_util::timestamp::parse_rfc3339(&format!("2026-10-18T{hour:02}:00:00Z"))
                    .unwrap();
            let id = coven::IdSource::new_id(&coven::UuidIds);
            let mut play = profiles
                .begin_play(id, track, Some(Duration::from_secs(40)), started, started.date())
                .await
                .unwrap()
                .expect("recorded");
            play.set_played(Duration::from_secs(30));
            assert!(profiles.record_play(&play).await.unwrap());
            id
        }
    };
    let mut newest_first = Vec::new();
    for hour in [10, 11, 12, 13, 14] {
        newest_first.insert(0, record(hour).await);
    }
    let views = bae_views::LibraryViews::new(library.store().clone());

    for filter in [None, Some(person.id)] {
        let second = views.history_key_at(filter, 1).await.unwrap().expect("a play at 1");
        let mut window = views.subscribe_history_window(
            filter,
            bae_store::ListWindow { from: Some(second.clone()), limit: 2 },
        );
        let read = window.next_inline().await.expect("open").result.unwrap();
        let shown: Vec<_> = read.rows.iter().map(|(row, _key)| row.id).collect();
        assert_eq!(shown, newest_first[1..3].to_vec(), "{filter:?}");
        assert_eq!(read.rows[0].1, second);
        let mut position = views.subscribe_history_position(filter, second);
        assert_eq!(position.next_inline().await.expect("open").result.unwrap(), 1);
        let last = views.history_key_at(filter, 4).await.unwrap();
        assert_eq!(views.history_key_at(filter, 99).await.unwrap(), last);
    }
    let nobody = coven::MemberId(test_uuid("window-nobody").parse().unwrap());
    assert_eq!(views.history_key_at(Some(nobody), 0).await.unwrap(), None);

    for (round, filter) in [None, Some(person.id)].into_iter().enumerate() {
        let second = views.history_key_at(filter, 1).await.unwrap().expect("a play at 1");
        let mut window = views.subscribe_history_window(filter, bae_store::ListWindow::top(2));
        let mut position = views.subscribe_history_position(filter, second);
        window.next_inline().await.expect("open").result.unwrap();
        position.next_inline().await.expect("open").result.unwrap();

        record(1 + round as u8).await;
        assert!(!window.is_marked_for_rerun(), "{filter:?}");
        assert!(!position.is_marked_for_rerun(), "{filter:?}");

        record(20 + round as u8).await;
        assert!(window.is_marked_for_rerun(), "{filter:?}");
        assert!(position.is_marked_for_rerun(), "{filter:?}");
    }
    library.manager().close().await.unwrap();
}

/// A library whose person played the track `first`, then the track `second`,
/// then `first` again.
struct PlayedHistory {
    _directory: bae_util::test_files::TestFolder,
    _library: bae_app_base::test_libraries::TestLibrary,
    _storage: std::sync::Arc<coven::MemoryStorage>,
    views: bae_views::LibraryViews,
    person: coven::MemberId,
    first: String,
    second: String,
}

async fn played_history() -> PlayedHistory {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let person = own_profile(library.profiles()).await;
    let release = test_uuid("order-release");
    let (first, second) = (test_uuid("order-first"), test_uuid("order-second"));
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("order-album"), "Order"),
        &release,
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    for (track, at) in [
        (&first, "2026-10-18T16:30:00Z"),
        (&second, "2026-10-18T16:40:00Z"),
        (&first, "2026-10-18T16:50:00Z"),
    ] {
        let started = bae_util::timestamp::parse_rfc3339(at).unwrap();
        let mut play = profiles
            .begin_play(
                coven::IdSource::new_id(&coven::UuidIds),
                track,
                Some(Duration::from_secs(40)),
                started,
                started.date(),
            )
            .await
            .unwrap()
            .expect("recorded");
        play.set_played(Duration::from_secs(30));
        assert!(profiles.record_play(&play).await.unwrap());
    }
    PlayedHistory {
        views: bae_views::LibraryViews::new(library.store().clone()),
        _directory: directory,
        _library: library,
        _storage: storage,
        person: person.id,
        first,
        second,
    }
}

/// A range or a pick among everyone's History comes in its order, newest play
/// first, a track once at its newest play.
#[tokio::test]
async fn history_ranges_and_picks_follow_its_order() {
    let history = played_history().await;
    let (first, second) = (history.first.clone(), history.second.clone());

    assert_eq!(
        history.views.history_track_range(None, second.clone(), first.clone()).await.unwrap(),
        [first.clone(), second.clone()]
    );
    assert_eq!(
        history
            .views
            .history_picked_tracks(None, vec![second.clone(), first.clone()])
            .await
            .unwrap(),
        [first, second]
    );
}

/// A person's filter keeps that person's plays, in History's order.
#[tokio::test]
async fn a_persons_history_ranges_and_picks_keep_their_plays() {
    let history = played_history().await;
    let (first, second) = (history.first.clone(), history.second.clone());
    let person = Some(history.person);
    let other = Some(coven::MemberId(uuid::Uuid::from_u128(99)));

    assert_eq!(
        history.views.history_track_range(person, second.clone(), first.clone()).await.unwrap(),
        [first.clone(), second.clone()]
    );
    assert_eq!(
        history
            .views
            .history_picked_tracks(person, vec![second.clone(), first.clone()])
            .await
            .unwrap(),
        [first.clone(), second.clone()]
    );
    assert!(history
        .views
        .history_track_range(other, second.clone(), first.clone())
        .await
        .unwrap()
        .is_empty());
    // A pick that History does not show for that person still comes back, after the shown ones.
    assert_eq!(
        history
            .views
            .history_picked_tracks(other, vec![second.clone(), first.clone()])
            .await
            .unwrap()
            .len(),
        2
    );
}
