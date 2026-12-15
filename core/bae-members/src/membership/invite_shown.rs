//! Where an open invite stands, as People shows it.

/// Where an open invite stands, as People shows it (§5.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InviteShown {
    /// Sync is granting the invite's access; its code comes once it has.
    Granting,
    /// Its code, to show again, and how far its person has come.
    Code { code: String, progress: InviteProgress },
}

/// How far an invite whose code can be shown has come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InviteProgress {
    /// Waiting for its person's request.
    Waiting,
    /// Its person's request, waiting for the admin, who approves it only
    /// after comparing the confirmation number.
    Deciding(coven::JoinRequest),
    /// Its person is being let in, which finishes without the admin; the
    /// invite can no longer be cancelled.
    Joining,
}

/// Where `invite` stands.
pub fn invite_shown(invite: &coven::Invite) -> InviteShown {
    match &invite.stage {
        coven::InviteStage::Granting => InviteShown::Granting,
        coven::InviteStage::Waiting { code, request } => InviteShown::Code {
            code: code.clone(),
            progress: match request {
                Some(request) => InviteProgress::Deciding(request.clone()),
                None => InviteProgress::Waiting,
            },
        },
        coven::InviteStage::Approving { code, .. } => {
            InviteShown::Code { code: code.clone(), progress: InviteProgress::Joining }
        }
    }
}

#[cfg(test)]
#[path = "invite_shown_tests.rs"]
mod tests;
