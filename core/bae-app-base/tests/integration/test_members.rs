use super::dropbox_sign_in::DropboxSignIn;
use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::{
    installation_in, loaded, on_app_runtime, own_profile, storage_library, Household, GUEST_ACCOUNT,
};
use bae_members::profiles::HistorySharing;

mod devices;
mod rating_systems;
mod ratings;
mod removed_member;

/// Idle sync passes of `library` at most `SYNC_OFTEN` apart until the guard
/// drops.
fn sync_often(library: &bae_app_base::test_libraries::TestLibrary) -> coven::SyncOftenGuard {
    library.store().sync_often(bae_store::test_devices::SYNC_OFTEN)
}

/// The diagnostics these tests' bootstrap calls report to: none.
static NO_DIAGNOSTICS: std::sync::LazyLock<bae_diagnostics::Diagnostics> =
    std::sync::LazyLock::new(bae_diagnostics::Diagnostics::noop);

/// The library's creator has their profile from the library's creation: a
/// private one, theirs alone in the library, which they rename and whose
/// history setting they change.
#[tokio::test]
async fn the_creator_changes_the_profile_the_library_was_created_with() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles = library.profiles().clone();
    let profile = own_profile(&profiles).await;
    assert_eq!(profile.name, bae_store::test_devices::TEST_CREATOR);
    assert_eq!(profile.history_sharing, HistorySharing::Private);
    profiles.rename_profile("New Name").await.unwrap();
    profiles.set_history_sharing(HistorySharing::Household).await.unwrap();
    let profile = profiles.profile(profile.id).await.unwrap().unwrap();
    assert_eq!(profile.name, "New Name");
    assert_eq!(profile.history_sharing, HistorySharing::Household);
    library.manager().close().await.unwrap();
}

/// The code of the owner's invite `id`, once its sync has granted its access.
async fn granted_code(owner: &coven::CovenHandle, id: coven::InviteId) -> String {
    let mut invites = owner.subscribe::<_, coven::CovenError>(coven::Invite::live());
    let granted = |invite: &coven::Invite| match bae_members::membership::invite_shown(invite) {
        bae_members::membership::InviteShown::Code { code, .. } if invite.id == id => Some(code),
        bae_members::membership::InviteShown::Code { .. }
        | bae_members::membership::InviteShown::Granting => None,
    };
    bae_app_base::followed::query_matching(&mut invites, |invites| {
        invites.iter().any(|invite| granted(invite).is_some())
    })
    .await
    .iter()
    .find_map(granted)
    .unwrap()
}

/// The inviter an invite made through `membership` names.
async fn inviter_named(
    owner: &coven::CovenHandle,
    membership: &bae_members::Membership,
) -> Result<String, bae_members::membership::InviteError> {
    let id = membership
        .invite_member(
            coven::MemberRole::Member,
            coven::InviteAccess::S3AccessKey {
                access_key_id: "guest-key".into(),
                secret_access_key: coven::SecretText::new("guest-secret".into()),
            },
            coven::InviteLifetime::SevenDays,
        )
        .await?;
    let code = granted_code(owner, id).await;
    let Ok(coven::CodeInfo::Invite(info)) = coven::decode_code_info(&code) else {
        panic!("an invite's code decodes as an invite's");
    };
    Ok(info.inviter)
}

/// An invite names its inviter by their profile's name.
#[test]
fn an_invite_names_its_inviter_by_their_profile_s_name() {
    on_app_runtime(async {
        let household = Household::new().await;
        let store = bae_store::test_devices::store_under(
            household.owner.clone(),
            household.sources.clock().clone(),
        );
        let membership = bae_members::Membership::new(store);
        assert_eq!(inviter_named(&household.owner, &membership).await.unwrap(), "Robin");
        household.owner.close().await.unwrap();
    });
}

/// An invite made through `Membership` is for a new person and lasts as long
/// as the form chose.
#[test]
fn an_invite_is_for_a_new_person_and_lasts_the_lifetime_chosen() {
    for (lifetime, days) in
        [(coven::InviteLifetime::SevenDays, 7), (coven::InviteLifetime::ThirtyDays, 30)]
    {
        on_app_runtime(async move {
            let household = Household::new().await;
            let store = bae_store::test_devices::store_under(
                household.owner.clone(),
                household.sources.clock().clone(),
            );
            let membership = bae_members::Membership::new(store);
            let before = household.sources.clock().now();

            membership
                .invite_member(
                    coven::MemberRole::Admin,
                    coven::InviteAccess::S3AccessKey {
                        access_key_id: "guest-key".into(),
                        secret_access_key: coven::SecretText::new("guest-secret".into()),
                    },
                    lifetime,
                )
                .await
                .unwrap();

            let open = household.owner.read(coven::Invite::list).await.unwrap();
            let [invite] = open.as_slice() else {
                panic!("one open invite: {open:?}");
            };
            let lasts = std::time::Duration::from_secs(days * 24 * 60 * 60);
            assert_eq!(invite.admits, coven::Invitee::NewPerson { role: coven::MemberRole::Admin });
            assert!(invite.expires_at >= before + lasts, "{:?}", invite.expires_at);
            assert!(
                invite.expires_at <= before + lasts + std::time::Duration::from_secs(60),
                "{:?}",
                invite.expires_at
            );
            household.owner.close().await.unwrap();
        });
    }
}

/// A grant Dropbox refuses for good ends the invite: coven lists its operation
/// as refused, with the address and the refusal, in place of the open invite,
/// until the person dismisses it; dismissing anything else is refused.
#[test]
fn an_invite_dropbox_refuses_to_share_ends_as_refused_until_dismissed() {
    on_app_runtime(async {
        let sign_in = DropboxSignIn::start().await;
        let household = on_dropbox(&sign_in).await;
        let store = bae_store::test_devices::store_under(
            household.owner.clone(),
            household.sources.clock().clone(),
        );
        let membership = bae_members::Membership::new(store.clone());
        let mut invites = membership.subscribe_invite_operations();
        let access = || coven::InviteAccess::ProviderAccount { email: GUEST_ACCOUNT.into() };

        household
            .storage
            .set_faults(coven::Faults {
                grant_failure: Some(coven::StorageFailure::SharingRefused(
                    coven::SharingRefusal::InvalidAddress,
                )),
                ..coven::Faults::none()
            })
            .await;
        membership
            .invite_member(coven::MemberRole::Member, access(), coven::InviteLifetime::SevenDays)
            .await
            .unwrap();
        let listed = bae_app_base::followed::query_matching(&mut invites, |entries| {
            entries.iter().any(|entry| entry.outcome.is_some())
        })
        .await;
        let [bae_members::membership::InviteOperation {
            operation: refused,
            outcome: Some(coven::InviteOutcome::SharingRefused { account, refusal }),
        }] = listed.as_slice()
        else {
            panic!("one refused invite and nothing open: {listed:?}");
        };
        let refused = *refused;
        assert_eq!(account, GUEST_ACCOUNT);
        assert_eq!(*refusal, coven::SharingRefusal::InvalidAddress);

        // An open invite's operation is no refused invite's.
        household.storage.set_faults(coven::Faults::none()).await;
        membership
            .invite_member(coven::MemberRole::Member, access(), coven::InviteLifetime::SevenDays)
            .await
            .unwrap();
        let both = bae_app_base::followed::query_matching(&mut invites, |entries| {
            entries.iter().any(|entry| entry.outcome.is_none())
        })
        .await;
        let open = both.iter().find(|entry| entry.outcome.is_none()).unwrap();
        assert!(matches!(
            membership.dismiss_refused_invite(open.operation).await,
            Err(bae_members::membership::RefusedInviteDismissError::NotRefusedInvite(_))
        ));

        membership.dismiss_refused_invite(refused).await.unwrap();
        let after = bae_app_base::followed::query_matching(&mut invites, |entries| {
            !entries.iter().any(|entry| entry.outcome.is_some())
        })
        .await;
        assert_eq!(after.len(), 1, "only the open invite remains: {after:?}");
        assert!(matches!(
            membership.dismiss_refused_invite(refused).await,
            Err(bae_members::membership::RefusedInviteDismissError::NotRefusedInvite(_))
        ));
        household.owner.close().await.unwrap();
    });
}

/// The library a join let `guest` into, opened as the app opens one in
/// `dir`, and the profile the joining write made under the invite's name, in
/// the circle the admission made, as the device registered, before any sync
/// of the joined device runs; sync then runs on.
async fn joined_profile(
    guest: coven::CovenHandle,
    household: &Household,
    dir: &std::path::Path,
) -> (bae_app_base::test_libraries::TestLibrary, bae_members::profiles::Profile) {
    let library = household.library(guest, dir).await;
    let written = library
        .profiles()
        .own_profile()
        .await
        .unwrap()
        .expect("the joining write made the profile as the device registered");
    library.manager().attach_and_start_sync().await.unwrap();
    (library, written)
}

/// The joining write gives Rowan a profile under the name Robin typed in the
/// invite, in a private circle named for the member the invite fixed; it is
/// Rowan's own row, which Rowan can't use to edit Robin's (§5.4).
#[test]
fn joining_writes_the_invites_name_and_cannot_edit_another_person() {
    on_app_runtime(async {
        let household = Household::new().await;
        let invite = household.invite("guest-key").await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let joining = household.join(&invite.code, &guest, &control);
        let joined = household.join_while_approving(joining, household.approve()).await;
        let guest = loaded(joined.unwrap().unwrap());
        let library_dir = bae_util::test_files::TestFolder::new();
        let (library, profile) =
            joined_profile(guest.clone(), &household, library_dir.path()).await;
        let owner_profile = household.robin.clone();
        assert_eq!(profile.name, "Rowan");
        assert_eq!(profile.id, invite.member);
        let circle_store =
            bae_store::test_devices::store_under(guest.clone(), household.sources.clock().clone());
        let circle_names =
            bae_members::test_fixtures::circle_names(&circle_store, profile.private_circle).await;
        assert_eq!(circle_names, [format!("bae-person:{}", invite.member)]);
        assert_ne!(profile.id, owner_profile.id);
        assert_ne!(profile.private_circle, owner_profile.private_circle);
        let members = guest.circles().members(profile.private_circle).await.unwrap();
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].member, profile.id);
        let error = bae_members::Profiles::new(
            bae_store::test_devices::store_under(guest.clone(), household.sources.clock().clone()),
            household.sources.files().clone(),
        )
        .rename_profile_of_for_test(owner_profile.id, "Impersonated")
        .await
        .expect_err("only the profile's owner may rename it");
        assert!(
            matches!(error, coven::CovenError::Database(coven::DbError::NotOwner { .. })),
            "{error:?}"
        );
        library.manager().close().await.unwrap();
        household.owner.close().await.unwrap();
    });
}

/// Rowan closes bae while waiting. The next start lists the join with the
/// invite's names, resumes it without the code, and writes Rowan's profile
/// (§5.6).
#[test]
fn a_stopped_join_resumes_and_writes_the_profile() {
    on_app_runtime(async {
        let household = Household::new().await;
        let invite = household.invite("guest-key").await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let (waiting, mut waits) = tokio::sync::watch::channel(false);
        let joining = bae_app_base::join_with_invite(
            || household.device(&guest),
            &invite.code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Guest Device",
            household.sources.clock().clone(),
            |status| {
                if matches!(
                    status,
                    bae_app_base::BootstrapStatus::Coven(
                        coven::BootstrapStatus::WaitingForApproval { .. }
                    )
                ) {
                    waiting.send_replace(true);
                }
            },
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        );
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            tokio::select! {
                result = joining => panic!("the join ended while waiting: {:?}", result.err()),
                changed = waits.wait_for(|waiting| *waiting) => drop(changed.unwrap()),
            }
        })
        .await
        .unwrap();
        let builder = household.device(&guest);
        let join = the_join_under_way(&builder).await;
        assert_eq!(
            (join.store_name.as_str(), join.inviter.as_str(), join.admits),
            ("Household", "Ana", coven::InviteAdmits::NewPerson)
        );
        let resuming = bae_app_base::resume_join(
            || household.device(&guest),
            &join,
            household.sources.clock().clone(),
            |_| {},
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        );
        let joined = household.join_while_approving(resuming, household.approve()).await;
        let guest = loaded(joined.unwrap().unwrap());
        let library_dir = bae_util::test_files::TestFolder::new();
        let (library, profile) = joined_profile(guest, &household, library_dir.path()).await;
        assert_eq!(profile.name, "Rowan");
        library.manager().close().await.unwrap();
        household.owner.close().await.unwrap();
    });
}

/// Rowan's join waits on the guest device when someone types the owner's
/// restore code there. A restore can't start on the join's installation:
/// coven refuses it as another call's under way, and the join stays listed
/// to go on with (§5.6).
#[test]
fn a_restore_onto_a_device_whose_join_waits_leaves_the_join() {
    on_app_runtime(async {
        let household = Household::new().await;
        let invite = household.invite("guest-key").await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let (waiting, mut waits) = tokio::sync::watch::channel(false);
        let joining = bae_app_base::join_with_invite(
            || household.device(&guest),
            &invite.code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Guest Device",
            household.sources.clock().clone(),
            |status| {
                if matches!(
                    status,
                    bae_app_base::BootstrapStatus::Coven(
                        coven::BootstrapStatus::WaitingForApproval { .. }
                    )
                ) {
                    waiting.send_replace(true);
                }
            },
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        );
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            tokio::select! {
                result = joining => panic!("the join ended while waiting: {:?}", result.err()),
                changed = waits.wait_for(|waiting| *waiting) => drop(changed.unwrap()),
            }
        })
        .await
        .unwrap();
        let code = household.owner.restore_code().await.unwrap();
        let (_sender, cancel) = tokio::sync::watch::channel(false);

        let refused = bae_app_base::restore_from_code(
            household.device(&guest),
            &code,
            Some(coven::S3Credentials {
                access_key_id: "owner-key".into(),
                secret_access_key: coven::SecretText::new("owner-secret".into()),
            }),
            "Guest Device",
            |_| {},
            &cancel,
            &NO_DIAGNOSTICS,
        )
        .await
        .unwrap_err();

        let bae_app_base::RestoreFromCodeError::Restore(error) = &refused else {
            panic!("coven refuses the restore: {refused:?}");
        };
        assert!(
            matches!(
                **error,
                coven::BootstrapError::Directory(coven::BootstrapDirectoryError::Lock(
                    coven::StoreLockError::BootstrapPending(_),
                ))
            ),
            "{error:?}"
        );
        the_join_under_way(&household.device(&guest)).await;
        household.owner.close().await.unwrap();
    });
}

/// The join that the device of `builder` has under way, which bae goes on with.
async fn the_join_under_way(builder: &coven::CovenBuilder) -> coven::InviteInfo {
    match bae_app_base::unfinished_setup(builder, None, &NO_DIAGNOSTICS).await.unwrap() {
        Some(bae_app_base::UnfinishedSetup::Join(join)) => join,
        Some(bae_app_base::UnfinishedSetup::Restore(_)) | None => panic!("no join under way"),
    }
}

/// The household on Dropbox, its owner signed in through `sign_in`.
async fn on_dropbox(sign_in: &DropboxSignIn) -> Household {
    Household::on(coven::CloudProvider::Dropbox, |builder| sign_in.configure(builder)).await
}

/// Start Rowan's join on the Dropbox household and stop it while it waits,
/// as closing bae does. Joining signs Rowan in.
async fn stopped_dropbox_join(
    household: &Household,
    sign_in: &DropboxSignIn,
    guest: &coven::Coven,
    control: &bae_app_base::JoinControl,
) -> (String, coven::InviteInfo) {
    let invite = household.invite("").await;
    let (waiting, mut waits) = tokio::sync::watch::channel(false);
    let joining = bae_app_base::join_with_invite(
        || sign_in.configure(household.device(guest)),
        &invite.code,
        bae_store::EnteredName::parse("Rowan").unwrap(),
        "Guest Device",
        household.sources.clock().clone(),
        |status| {
            if matches!(
                status,
                bae_app_base::BootstrapStatus::Coven(
                    coven::BootstrapStatus::WaitingForApproval { .. }
                )
            ) {
                waiting.send_replace(true);
            }
        },
        control,
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &NO_DIAGNOSTICS,
    );
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        tokio::select! {
            result = joining => panic!("the join ended while waiting: {:?}", result.err()),
            changed = waits.wait_for(|waiting| *waiting) => drop(changed.unwrap()),
        }
    })
    .await
    .unwrap();
    (invite.code, the_join_under_way(&household.device(guest)).await)
}

/// Rowan closes bae while his Dropbox join waits. coven kept his sign-in
/// beside the join, so the next start resumes it without signing him in
/// again (§5.6).
#[test]
fn a_stopped_dropbox_join_resumes_with_the_sign_in_it_kept() {
    on_app_runtime(async {
        let sign_in = DropboxSignIn::start().await;
        let household = on_dropbox(&sign_in).await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let (_, join) = stopped_dropbox_join(&household, &sign_in, &guest, &control).await;
        let presented = sign_in.presented();
        let resuming = bae_app_base::resume_join(
            || sign_in.configure(household.device(&guest)),
            &join,
            household.sources.clock().clone(),
            |_| {},
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        );
        let joined = household.join_while_approving(resuming, household.approve()).await;
        let guest = loaded(joined.unwrap().unwrap());
        assert_eq!(sign_in.presented(), presented);
        let library_dir = bae_util::test_files::TestFolder::new();
        let (library, profile) = joined_profile(guest, &household, library_dir.path()).await;
        assert_eq!(profile.name, "Rowan");
        library.manager().close().await.unwrap();
        household.owner.close().await.unwrap();
    });
}

/// Dropbox refuses the sign-in Rowan's waiting join kept, and it can't be
/// refreshed: resuming signs him in once more, then goes on to approval
/// (§5.6).
#[test]
fn a_stopped_join_whose_sign_in_dropbox_refuses_signs_in_again_and_resumes() {
    on_app_runtime(async {
        let sign_in = DropboxSignIn::start().await;
        let household = on_dropbox(&sign_in).await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let (_, join) = stopped_dropbox_join(&household, &sign_in, &guest, &control).await;
        // The owner's sign-in was the first; Rowan's join kept the second.
        household.storage.reject_access_token("access-1").await;
        let presented = sign_in.presented();
        let resuming = bae_app_base::resume_join(
            || sign_in.configure(household.device(&guest)),
            &join,
            household.sources.clock().clone(),
            |_| {},
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        );
        let joined = household.join_while_approving(resuming, household.approve()).await;
        let guest = loaded(joined.unwrap().unwrap());
        assert_eq!(sign_in.presented(), presented + 1);
        let library_dir = bae_util::test_files::TestFolder::new();
        let (library, profile) = joined_profile(guest, &household, library_dir.path()).await;
        assert_eq!(profile.name, "Rowan");
        library.manager().close().await.unwrap();
        household.owner.close().await.unwrap();
    });
}

/// The system clock run ahead to the end of the invite `code` holds, as the
/// clock of a device that opens it once it has ended.
fn ended_clock(code: &str) -> coven::ClockRef {
    let coven::CodeInfo::Invite(invite) = coven::decode_code_info(code).unwrap() else {
        panic!("an invite code");
    };
    let ahead = invite.expires_at.duration_since(std::time::SystemTime::now()).unwrap();
    std::sync::Arc::new(AheadClock(ahead))
}

/// The system clock, `self.0` ahead.
struct AheadClock(std::time::Duration);

impl coven::Clock for AheadClock {
    fn now(&self) -> std::time::SystemTime {
        coven::Clock::now(&coven::SystemClock) + self.0
    }
    fn elapsed(&self) -> std::time::Duration {
        coven::Clock::elapsed(&coven::SystemClock)
    }
    fn sleep_until(
        &self,
        at: std::time::SystemTime,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), coven::WallTimerError>> + Send>,
    > {
        coven::Clock::sleep_until(&coven::SystemClock, at - self.0)
    }
}

/// Rowan opens his Dropbox invite only after it has ended. His phone would
/// send no request, so it says the invite ended without asking him to sign in
/// to Dropbox first, and leaves no join behind (§5.6).
#[test]
fn an_ended_dropbox_invite_ends_before_any_sign_in() {
    on_app_runtime(async {
        let sign_in = DropboxSignIn::start().await;
        let household = on_dropbox(&sign_in).await;
        let invite = household.invite("").await;
        let ended = ended_clock(&invite.code);
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let presented = sign_in.presented();
        let joined = bae_app_base::join_with_invite(
            || sign_in.configure(household.device(&guest)).clock(ended.clone()),
            &invite.code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Guest Device",
            ended.clone(),
            |_| {},
            &bae_app_base::JoinControl::checking_often(),
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        )
        .await;
        assert!(matches!(joined, Ok(None)), "{:?}", joined.err());
        assert_eq!(sign_in.presented(), presented, "no sign-in for an ended invite");
        assert!(bae_app_base::unfinished_setup(&household.device(&guest), None, &NO_DIAGNOSTICS)
            .await
            .unwrap()
            .is_none());
        household.owner.close().await.unwrap();
    });
}

/// Rowan's request was sent before his invite ended, and he enters the code
/// again after: his join is still under way, so it goes on to Robin's
/// approval rather than ending.
#[test]
fn a_join_whose_request_was_sent_goes_on_after_its_invite_ends() {
    on_app_runtime(async {
        let sign_in = DropboxSignIn::start().await;
        let household = on_dropbox(&sign_in).await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::checking_often();
        let (code, _) = stopped_dropbox_join(&household, &sign_in, &guest, &control).await;
        let ended = ended_clock(&code);
        let joining = bae_app_base::join_with_invite(
            || sign_in.configure(household.device(&guest)).clock(ended.clone()),
            &code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Guest Device",
            ended.clone(),
            |_| {},
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        );
        let joined = household.join_while_approving(joining, household.approve()).await;
        let guest = loaded(joined.unwrap().expect("the sent request is approved"));
        let library_dir = bae_util::test_files::TestFolder::new();
        let (library, profile) = joined_profile(guest, &household, library_dir.path()).await;
        assert_eq!(profile.name, "Rowan");
        library.manager().close().await.unwrap();
        household.owner.close().await.unwrap();
    });
}
