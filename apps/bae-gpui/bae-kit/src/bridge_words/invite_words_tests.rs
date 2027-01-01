use std::time::{Duration, UNIX_EPOCH};

use bae_bridge_settings::{
    BridgeInvite, BridgeInviteProgress, BridgeInviteShown, BridgeMemberAccess, BridgeMemberRole,
};

use super::{strings, InviteWords};
use crate::strings::DesktopTimeZone;

/// An invite for `role`, made at 2:14 PM on Dec 31 in UTC, which ends a week later.
fn invite(role: Option<BridgeMemberRole>) -> BridgeInvite {
    let made_at = UNIX_EPOCH + Duration::from_secs(1_798_726_440);
    BridgeInvite {
        id: "invite".into(),
        member: "member".into(),
        label: None,
        label_initials: None,
        role,
        made_at,
        ends_at: made_at + Duration::from_secs(7 * 24 * 60 * 60),
        access: BridgeMemberAccess::KeepingComputer,
        shown: BridgeInviteShown::Code {
            code: "CODE".into(),
            progress: BridgeInviteProgress::Waiting,
        },
        held: None,
    }
}

#[test]
fn an_invite_that_names_nobody_says_its_role_and_times() {
    let (strings, zone) = (strings("en-US"), DesktopTimeZone::UTC);
    let member = invite(Some(BridgeMemberRole::Member));
    assert_eq!(member.role_line(&strings), "Member invite");
    // The system's clock times have a narrow space before "PM".
    let times =
        member.lifetime_line(Some(&zone), &strings).map(|line| line.replace('\u{202f}', " "));
    assert_eq!(times.as_deref(), Some("Made Dec 31, 2:14 PM · Ends Jan 7"));
    let stops = "The member invite that ends Jan 7 will stop working.";
    assert_eq!(member.cancel_line(Some(&zone), &strings), stops);

    let admin = invite(Some(BridgeMemberRole::Admin));
    assert_eq!(admin.role_line(&strings), "Admin invite");
    let stops = "The admin invite that ends Jan 7 will stop working.";
    assert_eq!(admin.cancel_line(Some(&zone), &strings), stops);
}

#[test]
fn an_invite_says_no_time_without_the_zone() {
    let strings = strings("en-US");
    let member = invite(Some(BridgeMemberRole::Member));
    assert_eq!(member.lifetime_line(None, &strings), None);
    let keys = invite(None);
    assert_eq!(member.cancel_line(None, &strings), keys.cancel_line(None, &strings));
}
