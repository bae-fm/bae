//! A person as several screens' rows refer to them.

/// A person as a screen's row refers to them: who made a playlist, whose play
/// it is.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMemberRef {
    pub member: String,
    pub name: String,
    /// The letters an avatar draws while the person has no picture.
    pub initials: String,
    /// The version of the person's avatar, which an app caches the image
    /// `AppHandle::avatar` reads under; `None` without an avatar.
    pub avatar_version: Option<String>,
}

impl BridgeMemberRef {
    pub fn from_core(member: bae_members::profiles::MemberRef) -> Self {
        Self {
            member: member.member.0.to_string(),
            initials: bae_members::profiles::initials(&member.name),
            name: member.name,
            avatar_version: member.avatar_version,
        }
    }
}
