//! The saves of a member of the library: their profile, their ratings, their
//! plays and their playlists.

use crate::library::{credited_album, ids, GrownLibrary};
use bae_members::collections::{BesideEntry, EntryPlace, InsertPlace, RatingTarget, Stars};
use bae_members::membership::test_fixtures::admin_operations;
use bae_members::profiles::{HistorySharing, RatedItems, RatingSystem, Sharing};
use bae_members::Profiles;
use bae_records::test_fixtures::bulk_library;
use std::time::Duration;

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let profiles = Profiles::new(library.store.clone(), coven::FileBudget::for_test());
    profile(&profiles).await;
    rated(&profiles).await;
    played(&profiles).await;
    listed(library, &profiles).await;
    renamed(library).await;
}

/// The member's name, picture and choices, and the library's.
async fn profile(profiles: &Profiles) {
    profiles.rename_profile("Member Name").await.unwrap();
    for avatar in [Some(crate::extras::picture(image::ImageFormat::Jpeg)), None] {
        profiles.set_avatar(avatar).await.unwrap();
    }
    for sharing in [HistorySharing::Private, HistorySharing::Household] {
        profiles.set_history_sharing(sharing).await.unwrap();
    }
    for items in [RatedItems::Albums, RatedItems::Tracks] {
        profiles.set_rating_system(items, RatingSystem::Heart).await.unwrap();
    }
    for languages in [vec!["en".to_string(), "ja".to_string()], vec!["en".to_string()]] {
        profiles.set_library_languages(languages).await.unwrap();
    }
}

/// An album and a track rated, rated otherwise, and no longer rated.
async fn rated(profiles: &Profiles) {
    let track = bulk_library::track_id(0);
    for target in [RatingTarget::Album(credited_album(0)), RatingTarget::Track(track)] {
        for stars in [Some(Stars::Three), Some(Stars::Five), None] {
            profiles.set_rating(target.clone(), stars).await.unwrap();
        }
    }
}

/// A track played.
async fn played(profiles: &Profiles) {
    let started = bulk_library::created_at(0);
    let id = ids("one more play", 1)[0];
    let track = bulk_library::track_id(0);
    let mut play = profiles
        .begin_play(id, &track, None, started, started.date())
        .await
        .unwrap()
        .expect("the member's plays are kept");
    play.set_played(Duration::from_secs(300));
    assert!(profiles.record_play(&play).await.unwrap());
}

/// The playlist with each of the library's tracks changed, and another playlist
/// made and deleted.
async fn listed(library: &GrownLibrary, profiles: &Profiles) {
    let playlist = uuid::Uuid::parse_str(&library.playlist).unwrap();
    let [first, second, .., last] = library.entries[..] else {
        panic!("the playlist has an entry for each album");
    };
    let [appended, inserted, beside] = ids("one more entry", 3)[..] else { unreachable!() };
    let track = bulk_library::track_id(0);
    profiles.edit_playlist(playlist, "Other Name", Sharing::Household).await.unwrap();
    profiles.append_playlist_entry(playlist, appended, track.clone()).await.unwrap();
    for (entry, place) in
        [(inserted, InsertPlace::Start), (beside, InsertPlace::Beside(BesideEntry::After(first)))]
    {
        profiles
            .insert_playlist_entries(playlist, vec![entry], vec![track.clone()].into(), place)
            .await
            .unwrap();
    }
    let place = EntryPlace::Beside(BesideEntry::After(last));
    profiles.move_playlist_entry(playlist, first, place).await.unwrap();
    profiles.remove_playlist_entry(playlist, second).await.unwrap();

    let [other, entry] = ids("other playlist", 2)[..] else { unreachable!() };
    profiles
        .create_playlist(other, "Playlist Name", Sharing::Private, vec![entry], vec![track].into())
        .await
        .unwrap();
    profiles.delete_playlist(other).await.unwrap();
}

/// The library renamed, and the person dismissing the rename while it waits.
async fn renamed(library: &GrownLibrary) {
    let membership = bae_members::Membership::new(library.store.clone());
    membership.rename_store("Library Name").await.unwrap();
    let asked = admin_operations(&library.store).await.unwrap();
    let [rename] = asked[..] else { panic!("the rename is the one admin change: {asked:?}") };
    // coven refuses it, since no storage is connected and the rename waits, and
    // the write that deletes the row of the change has run by then.
    assert!(membership.acknowledge_admin_change(rename).await.is_err());
}
