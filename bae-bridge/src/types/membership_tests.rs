use super::*;

/// Each refusal to share has its own core string.
#[test]
fn each_sharing_refusal_has_its_own_string() {
    let keys: std::collections::BTreeSet<_> = [
        BridgeSharingRefusal::InvalidAddress,
        BridgeSharingRefusal::EmailUnverified,
        BridgeSharingRefusal::TeamSharingOff,
        BridgeSharingRefusal::PlanWithoutSharing,
        BridgeSharingRefusal::TooManyMembers,
    ]
    .map(|refusal| refusal.loc_key())
    .into();
    assert_eq!(keys.len(), 5);
}

/// The invite's access crosses as coven's: an account, a key typed for the
/// invited person, or the key this device holds, whose secret the app never
/// handles.
#[test]
fn an_invite_access_crosses_as_covens() {
    assert!(matches!(
        BridgeInviteAccess::HeldS3AccessKey.into_core(),
        coven::InviteAccess::HeldS3AccessKey
    ));
    assert!(matches!(
        BridgeInviteAccess::ProviderAccount { email: "dan@example.com".into() }.into_core(),
        coven::InviteAccess::ProviderAccount { email } if email == "dan@example.com"
    ));
}

/// The invite's lifetime and role cross as coven's.
#[test]
fn an_invite_lifetime_crosses_as_covens() {
    assert_eq!(BridgeInviteLifetime::SevenDays.into_core(), coven::InviteLifetime::SevenDays);
    assert_eq!(BridgeInviteLifetime::ThirtyDays.into_core(), coven::InviteLifetime::ThirtyDays);
    assert_eq!(BridgeMemberRole::Admin.into_core(), coven::MemberRole::Admin);
}
