//! People and devices in the Settings window: its first page, a person's page, the sheet of
//! the person's name, the listening history menu and the invite's sheets, and Your devices of a
//! library that a computer keeps.

use std::sync::Arc;

use bae_gpui_app_host::{FakeApp, SceneWindow};
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{
    BridgeAdminChangeState, BridgeHistorySharing, BridgeInvite, BridgeInviteEntry,
    BridgeInviteProgress, BridgeInviteShown, BridgeRefusedInvite, BridgeSharingRefusal,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeMemberSettings};
use bae_gpui_fixtures::settings::people as fixture;
use bae_gpui_settings_window::GpuiSettingsWindow;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{system, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 32] = [
    shot("gpui.settings.people", people),
    shot("gpui.settings.people.invite-failed", invite_failed),
    shot("gpui.settings.people.invite-listed", invite_listed),
    shot("gpui.settings.people.invite-waiting", invite_waiting),
    shot("gpui.settings.people.member", member),
    shot("gpui.settings.people.picture", own_picture),
    shot("gpui.settings.person", person),
    shot("gpui.settings.person.admin", person_admin),
    shot("gpui.settings.person.make-admin-done", make_admin_done),
    shot("gpui.settings.person.make-admin-waiting", make_admin_waiting),
    shot("gpui.settings.person.s3", person_s3),
    shot("gpui.settings.your-name.blank", name_blank),
    shot("gpui.settings.your-name.editing", name_editing),
    shot("gpui.settings.your-name.save-failed", name_save_failed),
    shot("gpui.settings.your-name.saved", name_saved),
    shot("gpui.settings.listening-history.changed", history_changed),
    shot("gpui.settings.listening-history.choosing", history_choosing),
    shot("gpui.settings.invite.cancel", invite_cancel),
    shot("gpui.settings.invite.code", invite_code),
    shot("gpui.settings.invite.dropbox", invite_dropbox),
    shot("gpui.settings.invite.joining", invite_joining),
    shot("gpui.settings.invite.no-code-yet", invite_no_code_yet),
    shot("gpui.settings.invite.onedrive", invite_onedrive),
    shot("gpui.settings.invite.request", invite_request),
    shot("gpui.settings.invite.s3", invite_s3),
    shot("gpui.settings.invite.s3-own-key", invite_s3_own_key),
    shot("gpui.settings.invite.sharing", invite_sharing),
    shot("gpui.settings.invite.kept-here", |renderer, name, board| {
        stepped(renderer, name, board, fixture::with_picture(fixture::kept_here()), &[INVITE])
    }),
    shot("gpui.settings.people.invite-listed-kept-here", |renderer, name, board| {
        let publish = |members: &FakeMemberSettings| list(members, fixture::invite_for_nobody());
        let library = fixture::with_picture(fixture::kept_here());
        invited(renderer, name, board, library, publish, &[])
    }),
    shot("gpui.settings.person.kept-on", |renderer, name, board| {
        let library = fixture::with_picture(fixture::kept_on_anas_computer());
        stepped(renderer, name, board, library, &[WindowStep::Click("Ana")])
    }),
    shot("gpui.settings.devices.kept-here", |renderer, name, board| {
        let library = fixture::with_picture(fixture::kept_here_with_removed_devices());
        stepped(renderer, name, board, library, &[DEVICES])
    }),
    shot("gpui.settings.add-device.no-answer", |renderer, name, board| {
        let steps = [DEVICES, WindowStep::Click("Add device…")];
        let library = fixture::with_picture(fixture::kept_on_a_silent_computer());
        stepped(renderer, name, board, library, &steps)
    }),
];

/// The Settings window of a scene.
type Window<'a> = SceneWindow<'a, GpuiSettingsWindow>;

/// People and devices of `library`, after `then` did what a person or core would.
fn page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    then: impl FnOnce(&mut Window<'_>, &FakeBridgeHost) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let core = host.clone();
    FakeApp::capture_settings_after(renderer, name, board, host, system(), |scene| {
        scene.step(WindowStep::Click("Library"))?;
        scene.step(WindowStep::Click("People and devices"))?;
        then(scene, &core)
    })
}

/// The page after `steps`.
fn stepped(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, library, |scene, _| {
        steps.iter().try_for_each(|step| scene.step(*step))
    })
}

/// The page after the invitations of the library change as `publish` does, and then `steps`.
fn invited(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    publish: impl FnOnce(&FakeMemberSettings) -> gpui::Result<()>,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, library, |scene, core| {
        publish(&core.opened_settings().members)?;
        scene.settle()?;
        steps.iter().try_for_each(|step| scene.step(*step))
    })
}

/// Lists `invite` among the library's open ones.
fn list(members: &FakeMemberSettings, invite: BridgeInvite) -> gpui::Result<()> {
    members.publish_invite(invite).map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(())
}

/// The page with `invite` listed, and then `steps`.
fn listing(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    invite: BridgeInvite,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    let library = fixture::on_dropbox();
    invited(renderer, name, board, library, |members| list(members, invite), steps)
}

/// The invite to dan@example.com, which shows `shown`.
fn to_dan(shown: BridgeInviteShown) -> BridgeInvite {
    fixture::invite("dan@example.com", "D", shown)
}

/// An invite whose code nobody has answered yet.
fn unanswered() -> BridgeInviteShown {
    BridgeInviteShown::Code {
        code: "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".into(),
        progress: BridgeInviteProgress::Waiting,
    }
}

fn people(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let invite = fixture::invite("another@example.com", "A", unanswered());
    listing(renderer, name, board, invite, &[])
}

fn own_picture(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let invite = fixture::invite("another@example.com", "A", unanswered());
    let library = fixture::own_picture();
    invited(renderer, name, board, library, |members| list(members, invite), &[])
}

fn invite_listed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    listing(renderer, name, board, to_dan(unanswered()), &[])
}

fn invite_waiting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let publish =
        |members: &FakeMemberSettings| list(members, to_dan(BridgeInviteShown::WaitingForStorage));
    invited(renderer, name, board, fixture::offline(), publish, &[])
}

fn invite_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let refused = BridgeRefusedInvite {
        operation: 7,
        address: "dan@example.com".into(),
        address_initials: "D".into(),
        refusal: BridgeSharingRefusal::InvalidAddress,
        reason_key: "core.invite.refused.invalid_address".into(),
    };
    let publish = |members: &FakeMemberSettings| {
        members.publish_invites(vec![BridgeInviteEntry::Refused { refused }]);
        Ok(())
    };
    invited(renderer, name, board, fixture::on_dropbox(), publish, &[])
}

fn member(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::as_member(), &[])
}

/// Your devices.
const DEVICES: WindowStep = WindowStep::Click("Devices");

/// Ben's page.
const BEN: WindowStep = WindowStep::Click("Ben");

fn person(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::on_dropbox(), &[BEN])
}

fn person_admin(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::ben_admin(), &[BEN])
}

fn person_s3(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::ben_with_key(), &[BEN])
}

/// Ben's page over `library`, where the change that makes him an admin is in `state`.
fn making_admin(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    state: BridgeAdminChangeState,
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, library, |scene, core| {
        scene.step(BEN)?;
        let (place, changes) = fixture::make_ben_admin(state);
        core.opened_settings().members.publish_admin_changes(place, changes);
        scene.settle()
    })
}

fn make_admin_waiting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let state = BridgeAdminChangeState::Waiting;
    making_admin(renderer, name, board, fixture::on_dropbox(), state)
}

fn make_admin_done(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let state = BridgeAdminChangeState::Done;
    making_admin(renderer, name, board, fixture::ben_admin(), state)
}

/// Opens the sheet of the person's name and clears its field.
const CLEAR_NAME: [WindowStep; 3] =
    [WindowStep::Click("Change…"), WindowStep::Key("ctrl-a"), WindowStep::Key("backspace")];

fn name_blank(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::on_dropbox(), &CLEAR_NAME)
}

fn name_editing(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [&CLEAR_NAME[..], &[WindowStep::Type("Annie")]].concat();
    stepped(renderer, name, board, fixture::on_dropbox(), &steps)
}

fn name_save_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::on_dropbox(), |scene, core| {
        fixture::refuse_writes(&core.opened_settings().members);
        let steps =
            [&CLEAR_NAME[..], &[WindowStep::Type("Annie"), WindowStep::Key("enter")]].concat();
        steps.into_iter().try_for_each(|step| scene.step(step))
    })
}

fn name_saved(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::renamed("Annie"), &[])
}

fn history_changed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let library = fixture::sharing(BridgeHistorySharing::Household);
    stepped(renderer, name, board, library, &[])
}

fn history_choosing(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let choose = [WindowStep::Click("Listening history")];
    stepped(renderer, name, board, fixture::on_dropbox(), &choose)
}

/// Opens the sheet of the invite to dan@example.com from its row.
const DAN: WindowStep = WindowStep::Click("dan@example.com");

fn invite_code(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    listing(renderer, name, board, to_dan(unanswered()), &[DAN])
}

fn invite_cancel(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [DAN, WindowStep::Click("Cancel invite")];
    listing(renderer, name, board, to_dan(unanswered()), &steps)
}

fn invite_sharing(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    listing(renderer, name, board, to_dan(BridgeInviteShown::Granting), &[DAN])
}

fn invite_no_code_yet(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let publish =
        |members: &FakeMemberSettings| list(members, to_dan(BridgeInviteShown::WaitingForStorage));
    invited(renderer, name, board, fixture::offline(), publish, &[DAN])
}

fn invite_joining(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let progress = BridgeInviteProgress::Joining { name: "Dan".into(), initials: "D".into() };
    let code = "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".into();
    listing(renderer, name, board, to_dan(BridgeInviteShown::Code { code, progress }), &[])
}

fn invite_request(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let invite = fixture::deciding();
    let publish = |members: &FakeMemberSettings| {
        list(members, invite.clone())?;
        members.publish_waiting_request(Vec::new(), Some(invite));
        Ok(())
    };
    invited(renderer, name, board, fixture::on_dropbox(), publish, &[])
}

const INVITE: WindowStep = WindowStep::Click("Invite…");

/// Opens the form of a new invite and types the address it goes to.
const INVITE_DAN: [WindowStep; 2] = [INVITE, WindowStep::Type("dan@example.com")];

fn invite_dropbox(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::on_dropbox(), &INVITE_DAN)
}

fn invite_onedrive(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    stepped(renderer, name, board, fixture::on_onedrive(), &INVITE_DAN)
}

fn invite_s3(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    // The secret is typed first, so that the board's focused field is the key's id.
    let steps = [
        INVITE,
        WindowStep::Key("tab"),
        WindowStep::Type("abcdefghijkl"),
        WindowStep::Key("shift-tab"),
        WindowStep::Type("AKIAEXAMPLEKEY"),
    ];
    stepped(renderer, name, board, fixture::on_s3(), &steps)
}

fn invite_s3_own_key(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [INVITE, WindowStep::Click("Use my key instead")];
    stepped(renderer, name, board, fixture::on_s3(), &steps)
}
