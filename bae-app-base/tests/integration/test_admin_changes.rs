//! An admin change a library's manager asks for, listed from its journaled
//! operation until the person dismisses it (§5.6).

use super::test_members::{installation_in, on_app_runtime, Household};
use bae_members::admin_change::{AdminChange, AdminChangeKind, AdminChangeState};

/// Robin approves Rowan's request on her laptop. The approval is listed as
/// letting Rowan in, by the name he typed when he joined, and is done once her
/// sync has bound his keys; dismissing it ends it.
#[test]
fn an_approval_is_listed_by_the_joiners_name_until_dismissed() {
    on_app_runtime(async {
        let household = Household::new().await;
        let dir = bae_util::test_files::TestFolder::new();
        let library = household.owners_library(dir.path()).await;
        let invite = household.invite("guest-key").await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::new();
        // The waiting screen shows: the join checks every few seconds.
        control.set_screen_shown(true);
        let joining = household.join(&invite.code, &guest, &control);
        let approving = async {
            let mut invites =
                bae_views::LibraryViews::new(library.store().clone()).subscribe_invites();
            let deciding = |entry: &bae_views::InviteEntry| {
                let open = entry.open()?;
                match bae_members::membership::invite_shown(&open.invite) {
                    bae_members::membership::InviteShown::Code {
                        progress: bae_members::membership::InviteProgress::Deciding(request),
                        ..
                    } => Some((request, open.requester.clone())),
                    bae_members::membership::InviteShown::Code { .. }
                    | bae_members::membership::InviteShown::Granting => None,
                }
            };
            let request = bae_app_base::followed::query_matching(&mut invites, |invites| {
                invites.iter().any(|open| deciding(open).is_some())
            })
            .await
            .iter()
            .find_map(deciding)
            .unwrap();
            // The request shows the name Rowan typed.
            assert_eq!(request.1.as_deref(), Some("Rowan"));
            library.membership().approve_join_request(&request.0).await.unwrap();
        };
        let (joined, ()) = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            tokio::join!(joining, approving)
        })
        .await
        .unwrap();
        let guest = super::test_joined_library::loaded(joined.unwrap().unwrap());

        let mut changes = library
            .membership()
            .subscribe_admin_changes(bae_members::admin_change::AdminChangePlace::Members);
        let done = bae_app_base::followed::query_matching(&mut changes, |changes| {
            changes.changes.iter().any(|change| change.state == AdminChangeState::Done)
        })
        .await;
        let [AdminChange {
            operation,
            change: AdminChangeKind::Approve { member, member_name: person },
            state: AdminChangeState::Done,
        }] = done.changes.as_slice()
        else {
            panic!("one approval, done: {done:?}");
        };
        assert_eq!((*member, person.as_deref()), (invite.member, Some("Rowan")));
        library.membership().acknowledge_admin_change(*operation).await.unwrap();
        bae_app_base::followed::query_matching(&mut changes, |changes| !changes.any).await;
        guest.close().await.unwrap();
        library.manager().close().await.unwrap();
    });
}
