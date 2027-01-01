use std::borrow::Cow;

use bae_bridge_settings::{BridgeInvite, BridgeMemberRole};

use super::FactList;
use crate::strings::{DesktopTimeZone, Strings};

/// The words of an invite that names nobody, as each invite does in a library that a computer
/// keeps. The times are in `zone`, and an invite says none while the computer's zone is not known.
pub trait InviteWords {
    /// The invite by the role it gives: "Member invite".
    fn role_line(&self, strings: &Strings) -> Cow<'static, str>;

    /// When the person made it and when it ends: "Made Dec 31, 2:14 PM · Ends Jan 7".
    fn lifetime_line(&self, zone: Option<&DesktopTimeZone>, strings: &Strings) -> Option<String>;

    /// What the question before a cancel says: "The member invite that ends Jan 7 will stop
    /// working."
    fn cancel_line(&self, zone: Option<&DesktopTimeZone>, strings: &Strings) -> Cow<'static, str>;
}

impl InviteWords for BridgeInvite {
    fn role_line(&self, strings: &Strings) -> Cow<'static, str> {
        match self.role {
            Some(BridgeMemberRole::Member) => text!(strings, KeptLibrary, "Member invite"),
            Some(BridgeMemberRole::Admin) => text!(strings, KeptLibrary, "Admin invite"),
            // An invite for a member's new keys gives no role.
            None => text!(strings, Core, "core.invite.open"),
        }
    }

    fn lifetime_line(&self, zone: Option<&DesktopTimeZone>, strings: &Strings) -> Option<String> {
        let made = strings.time_of_year(self.made_at, zone?)?;
        let ends = strings.day_of_year(self.ends_at, zone?)?;
        let facts = [
            Some(text!(strings, KeptLibrary, "Made %@", made)),
            Some(text!(strings, KeptLibrary, "Ends %@", ends)),
        ];
        Some(FactList::joined(facts, strings))
    }

    fn cancel_line(&self, zone: Option<&DesktopTimeZone>, strings: &Strings) -> Cow<'static, str> {
        let ends = zone.and_then(|zone| strings.day_of_year(self.ends_at, zone));
        match (self.role, ends) {
            (Some(BridgeMemberRole::Member), Some(ends)) => text!(
                strings,
                KeptLibrary,
                "The member invite that ends %@ will stop working.",
                ends
            ),
            (Some(BridgeMemberRole::Admin), Some(ends)) => text!(
                strings,
                KeptLibrary,
                "The admin invite that ends %@ will stop working.",
                ends
            ),
            (None, _) | (_, None) => text!(strings, Core, "core.invite.cancel_confirm.nobody"),
        }
    }
}
