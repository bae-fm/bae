use bae_gpui_app_host::{FakeApp, SceneHands};
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{
    bridge_reset_words, BridgeBootstrapState, BridgeBootstrapStatus, BridgeError, BridgeStoredAt,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::{
    settings::{kept_library::COMPUTER, sync_page},
    welcome_screen as fixture,
};
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 46] = [
    shot("gpui.welcome.libraries", libraries),
    shot("gpui.welcome.libraries.none", none),
    shot("gpui.welcome.libraries.unreadable", unreadable),
    shot("gpui.welcome.libraries.damaged-join", damaged_join),
    shot("gpui.welcome.libraries.discard-join", discard_join),
    shot("gpui.welcome.library-menu", library_menu),
    shot("gpui.welcome.library-details", library_details),
    shot("gpui.welcome.library-details.kept-on", |r, name, board| {
        after(r, name, board, fixture::libraries_with_one_kept_on_another_computer(), details)
    }),
    shot("gpui.welcome.library-details.unsent-changes", unsent_details),
    shot("gpui.welcome.add-library", add_library),
    shot("gpui.welcome.create.name", create_name),
    shot("gpui.welcome.add-code.entering", entering),
    shot("gpui.welcome.add-code.half-typed", half_typed),
    shot("gpui.welcome.add-code.no-answer", code_not_answered),
    shot("gpui.welcome.add-code.s3-key-needed", s3_key_needed),
    shot("gpui.welcome.add-code.adding", adding),
    shot("gpui.welcome.add-code.scanning", scanning),
    shot("gpui.welcome.join.name", join_name),
    shot("gpui.welcome.join.waiting", join_waiting),
    shot("gpui.welcome.join.waiting-no-answer", join_not_answered),
    shot("gpui.welcome.join.ended", join_ended),
    shot("gpui.welcome.add-this-device.waiting", pairing_waiting),
    shot("gpui.welcome.add-this-device.ended", pairing_ended),
    shot("gpui.welcome.remove", remove),
    shot("gpui.welcome.remove.unsent-changes", remove_unsent),
    shot("gpui.welcome.remove.removing", removing),
    shot("gpui.welcome.remove.failed", remove_failed),
    shot("gpui.welcome.delete-never-synced", delete_never_synced),
    shot("gpui.welcome.delete.kept-here", |r, name, board| {
        after(r, name, board, fixture::libraries_with_one_kept_here(), |hands| {
            hands.press("More")?;
            hands.press("Delete…")
        })
    }),
    shot("gpui.welcome.reset.offered", |r, name, board| {
        reset_after_sync_stopped(r, name, board, sync_page::replaced(), "Reset from cloud…")
    }),
    shot("gpui.welcome.reset.offered-kept-on", |r, name, board| {
        let host = sync_page::damaged_data(anas_mac());
        reset_after_sync_stopped(r, name, board, host, "Reset from Ana’s Mac…")
    }),
    shot("gpui.welcome.reset.offered-kept-here", |r, name, board| {
        let host = sync_page::damaged_data(BridgeStoredAt::ThisComputer);
        reset_after_sync_stopped(r, name, board, host, "Reset from shared copy…")
    }),
    shot("gpui.welcome.reset.open-failed", reset_after_failed_open),
    shot("gpui.welcome.reset.confirm", |r, name, board| {
        reset_confirm(r, name, board, BridgeStoredAt::Cloud)
    }),
    shot("gpui.welcome.reset.confirm-kept-on", |r, name, board| {
        reset_confirm(r, name, board, anas_mac())
    }),
    shot("gpui.welcome.reset.failed", |r, name, board| {
        reset_failed(r, name, board, BridgeStoredAt::Cloud, fixture::unreachable())
    }),
    shot("gpui.welcome.reset.failed-kept-on", |r, name, board| {
        reset_failed(r, name, board, anas_mac(), fixture::computer_not_reached())
    }),
    shot("gpui.welcome.reset.sign-in-refused", reset_sign_in_refused),
    shot("gpui.welcome.reset.unfinished", |r, name, board| {
        unfinished(r, name, board, BridgeStoredAt::Cloud, fixture::cancelled())
    }),
    shot("gpui.welcome.reset.unfinished-kept-on", |r, name, board| {
        unfinished(r, name, board, anas_mac(), fixture::cancelled())
    }),
    shot("gpui.welcome.reset.unfinished-failed", reset_unfinished_failed),
    shot("gpui.welcome.reset.unfinished-sign-in-refused", reset_unfinished_sign_in_refused),
    shot("gpui.welcome.opening.resetting", resetting),
    shot("gpui.welcome.opening.failed-kept-on", |r, name, board| {
        after(r, name, board, fixture::resettable(anas_mac()), |_| Ok(()))
    }),
    shot("gpui.welcome.opening.signing-in", signing_in),
    shot("gpui.welcome.opening.failed", open_failed),
];

/// The app over `host`, after `act` did what a person would.
fn after(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let locale = || Ok(BaeShotLook::locale());
    FakeApp::capture_after(renderer, name, board, host, None, locale, act)
}

fn libraries(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries(), |_| Ok(()))
}

fn none(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), |_| Ok(()))
}

fn unreadable(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries_with_an_unreadable_one(), |_| Ok(()))
}

fn damaged_join(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries_with_a_damaged_join(), |_| Ok(()))
}

fn discard_join(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries_with_a_damaged_join(), |hands| hands.press("Discard…"))
}

fn library_menu(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries(), |hands| hands.press("More"))
}

fn details(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    hands.press("More")?;
    hands.press("Details…")
}

fn library_details(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries(), details)
}

fn unsent_details(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries_with_unsent_changes(), details)
}

fn add_library(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries(), |hands| hands.press("Add library…"))
}

fn create_name(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), |hands| hands.press("Create new library…"))
}

fn enter_code(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    hands.press("Enter code")
}

fn entering(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), enter_code)
}

fn half_typed(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), |hands| {
        enter_code(hands)?;
        hands.type_text("CVR1UJZDEGXDNCF32EPF3DHO")
    })
}

/// Enters `code` and continues.
fn submit(hands: &mut SceneHands<'_>, code: &str) -> gpui::Result<()> {
    enter_code(hands)?;
    hands.type_text(code)?;
    hands.press("Continue")
}

fn s3_key_needed(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), |hands| {
        submit(hands, fixture::RESTORE_CODE_WITHOUT_KEY)
    })
}

fn adding(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::new_computer();
    host.line.hold("restore_from_code");
    after(r, name, board, host, |hands| {
        submit(hands, fixture::RESTORE_CODE)?;
        hands.host.bootstrap.step(fixture::downloading(30));
        hands.settle()
    })
}

fn scanning(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), |hands| hands.press("Scan code"))
}

fn join_name(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::new_computer(), |hands| submit(hands, fixture::INVITE_CODE))
}

fn join(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    submit(hands, fixture::INVITE_CODE)?;
    hands.type_text("Ines")?;
    hands.press("Join")
}

/// The setup says it waits for the other device's approval, and whether the computer that keeps the
/// library is `unanswered`.
fn await_approval(hands: &mut SceneHands<'_>, unanswered: bool) -> gpui::Result<()> {
    let status = BridgeBootstrapStatus::WaitingForApproval { confirmation: "412 778".into() };
    hands.host.bootstrap.state(BridgeBootstrapState { status, cancellable: false, unanswered });
    hands.settle()
}

/// A join that waits, where the computer that keeps the library is `unanswered`.
fn joining(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
    unanswered: bool,
) -> gpui::Result<CapturedShot> {
    let host = fixture::new_computer();
    host.line.hold("join_with_invite");
    after(r, name, board, host, |hands| {
        join(hands)?;
        await_approval(hands, unanswered)
    })
}

fn join_waiting(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    joining(r, name, board, false)
}

fn join_not_answered(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    joining(r, name, board, true)
}

/// A restore that did not reach the computer that keeps the library.
fn code_not_answered(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::new_computer();
    host.bootstrap.answer(Err(fixture::computer_not_reached()));
    after(r, name, board, host, |hands| submit(hands, fixture::LONG_RESTORE_CODE))
}

fn join_ended(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::new_computer();
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    after(r, name, board, host, join)
}

fn pairing_waiting(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::new_computer();
    host.line.hold("join_with_pairing");
    after(r, name, board, host, |hands| {
        submit(hands, fixture::PAIRING_CODE)?;
        await_approval(hands, false)
    })
}

fn pairing_ended(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::new_computer();
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    after(r, name, board, host, |hands| submit(hands, fixture::PAIRING_CODE))
}

/// Asks to remove the first library from its menu.
fn ask_to_remove(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    hands.press("More")?;
    hands.press("Remove…")
}

fn remove(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries(), ask_to_remove)
}

fn remove_unsent(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::removal_with_unsent_changes(), ask_to_remove)
}

fn confirm_removal(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    ask_to_remove(hands)?;
    hands.press("Remove")
}

fn removing(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::removing(), confirm_removal)
}

fn remove_failed(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::removal_that_fails(), confirm_removal)
}

fn delete_never_synced(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::libraries(), |hands| {
        hands.press_nth("More", 1)?;
        hands.press("Delete…")
    })
}

/// Where a library that another computer keeps is stored.
fn anas_mac() -> BridgeStoredAt {
    BridgeStoredAt::Computer { name: COMPUTER.into() }
}

/// Presses the button that offers a reset from `from`.
fn offer_reset(hands: &mut SceneHands<'_>, from: &BridgeStoredAt) -> gpui::Result<()> {
    let offer = bridge_reset_words(from.clone()).offer;
    hands.press(&BaeShotLook::strings().message(&offer))
}

/// The reset screen in the main window, after the Sync page's fix in Settings, whose button says
/// `offer`.
fn reset_after_sync_stopped(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    offer: &'static str,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("Library"), WindowStep::Click("Sync"), WindowStep::Click(offer)];
    FakeApp::capture_main_after_settings(r, name, board, host, &steps)
}

fn reset_after_failed_open(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let from = BridgeStoredAt::Cloud;
    after(r, name, board, fixture::resettable(from.clone()), |hands| offer_reset(hands, &from))
}

/// Opens the reset screen from the failed open's row, and then its question.
fn ask_to_reset(hands: &mut SceneHands<'_>, from: &BridgeStoredAt) -> gpui::Result<()> {
    offer_reset(hands, from)?;
    offer_reset(hands, from)
}

fn reset_confirm(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
    from: BridgeStoredAt,
) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::resettable(from.clone()), |hands| ask_to_reset(hands, &from))
}

/// The reset screen after a reset from `from` ended with `answer`.
fn reset_failed(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
    from: BridgeStoredAt,
    answer: BridgeError,
) -> gpui::Result<CapturedShot> {
    let host = fixture::resettable(from.clone());
    host.bootstrap.answer(Err(answer));
    after(r, name, board, host, |hands| {
        ask_to_reset(hands, &from)?;
        hands.press("Reset")
    })
}

fn reset_sign_in_refused(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    reset_failed(r, name, board, BridgeStoredAt::Cloud, fixture::signed_out())
}

/// The screen that finishes a reset from `from`, after the launch's try ended with `answer`.
fn unfinished(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
    from: BridgeStoredAt,
    answer: BridgeError,
) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::unfinished_reset(from, answer), |_| Ok(()))
}

fn reset_unfinished_failed(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    unfinished(r, name, board, BridgeStoredAt::Cloud, fixture::unreachable())
}

fn reset_unfinished_sign_in_refused(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    unfinished(r, name, board, BridgeStoredAt::Cloud, fixture::signed_out())
}

fn resetting(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::resettable(BridgeStoredAt::Cloud);
    host.line.hold("confirm_reset");
    // What the reset answers once the picture is taken.
    host.bootstrap.answer(Err(fixture::cancelled()));
    after(r, name, board, host, |hands| {
        ask_to_reset(hands, &BridgeStoredAt::Cloud)?;
        hands.press_holding("Reset", "confirm_reset")?;
        hands.host.bootstrap.step(fixture::downloading(50));
        hands.settle_holding("confirm_reset")
    })
}

fn signing_in(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = fixture::resettable(BridgeStoredAt::Cloud);
    host.line.hold("confirm_reset_signed_in");
    // Dropbox refuses the reset's saved sign-in, and the sign-in again answers once the picture
    // is taken.
    host.bootstrap.answer(Err(fixture::signed_out()));
    host.bootstrap.answer(Err(fixture::cancelled()));
    after(r, name, board, host, |hands| {
        ask_to_reset(hands, &BridgeStoredAt::Cloud)?;
        hands.press("Reset")?;
        hands.press_holding("Sign in again…", "confirm_reset_signed_in")
    })
}

fn open_failed(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(r, name, board, fixture::resettable(BridgeStoredAt::Cloud), |_| Ok(()))
}
