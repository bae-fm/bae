use super::*;
use bae_members::collections::{AlbumRatings, OtherRating, RatingTarget, Stars};
use bae_members::profiles::fragments::subscribe_album_ratings;
use bae_members::profiles::{RatedItems, RatingSystem};

/// The album's next ratings that `wanted` accepts, failing when none comes.
async fn ratings_matching(
    values: &mut coven::LiveQuery<(RatingSystem, AlbumRatings), bae_store::DbError>,
    wanted: impl Fn(&(RatingSystem, AlbumRatings)) -> bool,
) -> (RatingSystem, AlbumRatings) {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let ratings = values
                .next_inline()
                .await
                .expect("the album ratings' read stays open")
                .expect("the album ratings read");
            if wanted(&ratings) {
                return ratings;
            }
        }
    })
    .await
    .expect("the album's ratings never showed the value waited for")
}

/// `name`'s rating of `stars`, beside this person's own.
fn other(name: &str, stars: Stars) -> OtherRating {
    OtherRating { name: name.to_string(), stars }
}

/// Rowan rates an album on his own device and Robin reads his rating under his name; an
/// admin then removes Rowan, and his rating still names him beside Robin's
/// own (§5.4: a removed person's ratings stay under their identity). Rowan's
/// removed device keeps its copy: his rating shows there as his own, and he
/// can change it.
#[test]
fn a_removed_person_s_rating_still_names_them() {
    on_app_runtime(async {
        let household = Household::new().await;
        let owner_dir = bae_util::test_files::TestFolder::new();
        let owner = household.owners_library(owner_dir.path()).await;
        let album = bae_util::test_ids::test_uuid("removed-rater-album");
        bae_records::test_fixtures::album_with_tracks(
            owner.records(),
            (&album, "Shared"),
            &bae_util::test_ids::test_uuid("removed-rater-release"),
            &[(&bae_util::test_ids::test_uuid("removed-rater-track"), "Only")],
        )
        .await;

        let invite = household.invite("guest-key").await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let joining = household.join(&invite.code, &guest, &control);
        let (joined, ()) = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            tokio::join!(joining, household.approve())
        })
        .await
        .unwrap();
        let guest = loaded(joined.unwrap().unwrap());
        let library_dir = bae_util::test_files::TestFolder::new();
        let (rowan_library, rowan) =
            joined_profile(guest.clone(), &household, library_dir.path()).await;

        let _often = (sync_often(&owner), sync_often(&rowan_library));

        // Rowan's device rates the album once it has the album.
        let mut rowans = subscribe_album_ratings(rowan_library.store(), &album);
        ratings_matching(&mut rowans, |_| true).await;
        rowan_library
            .profiles()
            .set_rating(RatingTarget::Album(album.clone()), Some(Stars::Two))
            .await
            .unwrap();

        // Robin rates it too and sees Rowan beside her.
        owner.manager().attach_and_start_sync().await.unwrap();
        owner
            .profiles()
            .set_rating(RatingTarget::Album(album.clone()), Some(Stars::Four))
            .await
            .unwrap();
        let mut robins = subscribe_album_ratings(owner.store(), &album);
        let both = ratings_matching(&mut robins, |(_, ratings)| {
            ratings.mine.is_some() && !ratings.others.is_empty()
        })
        .await;
        assert_eq!(both.0, RatingSystem::Stars);
        assert_eq!(both.1.mine, Some(Stars::Four));
        assert_eq!(both.1.others, [other("Rowan", Stars::Two)]);

        owner.profiles().set_rating_system(RatedItems::Albums, RatingSystem::Heart).await.unwrap();
        let hearts =
            ratings_matching(&mut robins, |(system, _)| *system == RatingSystem::Heart).await;
        assert_eq!(hearts.1.mine, Some(Stars::Four));
        assert_eq!(hearts.1.others, []);

        // Rowan's device must receive both changes while it can still sync.
        ratings_matching(&mut rowans, |(system, _)| *system == RatingSystem::Heart).await;
        owner.profiles().set_rating_system(RatedItems::Albums, RatingSystem::Stars).await.unwrap();
        let rowans_stars = |(system, ratings): &(RatingSystem, AlbumRatings)| {
            *system == RatingSystem::Stars
                && ratings.mine == Some(Stars::Two)
                && ratings.others == [other("Robin", Stars::Four)]
        };
        ratings_matching(&mut rowans, rowans_stars).await;

        // An admin removes Rowan. His rating stays, under his name.
        let mut running = owner.membership().subscribe_running_admin_changes();
        owner.membership().remove_member(&rowan.id).await.unwrap();
        bae_app_base::followed::query_matching(&mut running, |running| *running == 0).await;
        let after =
            ratings_matching(&mut subscribe_album_ratings(owner.store(), &album), |_| true).await;
        assert_eq!(after.0, RatingSystem::Stars);
        assert_eq!(after.1.mine, Some(Stars::Four));
        assert_eq!(after.1.others, [other("Rowan", Stars::Two)]);

        // History's menu drops him, and lists him while it shows his plays.
        let views = bae_views::LibraryViews::new(owner.store().clone());
        let offered = async |filter| {
            let count = views.subscribe_history_count(filter).next_inline().await.unwrap().unwrap();
            count.members.into_iter().map(|row| (row.name, row.chosen)).collect::<Vec<_>>()
        };
        assert_eq!(offered(None).await, [("Robin".to_string(), false)]);
        assert_eq!(
            offered(Some(rowan.id)).await,
            [("Robin".to_string(), false), ("Rowan".to_string(), true)]
        );

        // Rowan's device learns its person was removed. It keeps its copy:
        // his stars still show as his, and he can still rate.
        let mut status = guest.subscribe::<_, coven::CovenError>(coven::SyncStatus::live());
        guest.sync_now();
        bae_app_base::followed::query_matching(&mut status, |status| {
            matches!(
                status.state,
                coven::SyncState::Removed { removal: coven::Removal::Member, .. }
            )
        })
        .await;
        let removed =
            ratings_matching(&mut subscribe_album_ratings(rowan_library.store(), &album), |_| true)
                .await;
        assert!(rowans_stars(&removed), "{removed:?}");
        rowan_library
            .profiles()
            .set_rating(RatingTarget::Album(album.clone()), Some(Stars::Five))
            .await
            .unwrap();
        let rerated =
            ratings_matching(&mut subscribe_album_ratings(rowan_library.store(), &album), |_| true)
                .await;
        assert_eq!(rerated.1.mine, Some(Stars::Five));
        rowan_library.manager().close().await.unwrap();
        owner.manager().close().await.unwrap();
    });
}
