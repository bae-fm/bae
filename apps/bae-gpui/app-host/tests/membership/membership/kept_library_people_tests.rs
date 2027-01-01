//! People and devices of a library that a computer keeps (spec §6.5): an invite names nobody, and
//! nobody removes the computer or its person.

use bae_gpui_fixtures::settings::{kept_library, people as fixture};
use gpui::TestAppContext;

use super::settings_people::{SettingsPeople, BEN_ROW};

fn says(settings: &mut SettingsPeople, words: &str) -> bool {
    // The system's clock times have a narrow space before "PM".
    settings.texts().iter().any(|painted| painted.replace('\u{202f}', " ").contains(words))
}

#[gpui::test]
async fn an_invite_that_names_nobody_says_when_it_ends(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(fixture::kept_here()).await;
    settings.members().publish_invite(fixture::invite_for_nobody()).expect("the invite is listed");
    settings.settle();

    assert!(says(&mut settings, "Member invite"));
    assert!(says(&mut settings, "Made Dec 31, 2:14 PM · Ends Jan 7"));
    assert!(!says(&mut settings, "Invited"));

    settings.click("invite-11");
    settings.read_aloud();
    settings.click("invite-cancel-invite");
    let question = settings.window.alert_message().expect("the question shows");
    assert!(
        question.contains("The member invite that ends Jan 7 will stop working."),
        "{question}"
    );
    settings.finish();
}

#[gpui::test]
async fn the_computer_that_keeps_the_library_has_no_removal(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(fixture::kept_on_a_silent_computer()).await;
    settings.click("you-devices");

    assert!(says(&mut settings, "Keeps this library"));
    assert!(settings.window.visual.debug_bounds("device-more-4").is_none());
    assert!(settings.window.visual.debug_bounds("device-more-2").is_some());
    settings.finish();
}

#[gpui::test]
async fn the_page_of_the_keeping_computers_person_says_so(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(fixture::kept_on_anas_computer()).await;
    settings.click(BEN_ROW);

    let why = "Ana’s Mac keeps this library, so you cannot remove Ana.";
    assert!(says(&mut settings, why));
    assert!(!says(&mut settings, "Remove from library…"));
    settings.finish();
}

#[gpui::test]
async fn a_code_says_that_the_keeping_computer_does_not_answer(_cx: &mut TestAppContext) {
    let advice = "The new device cannot connect until it does.";
    let mut settings = SettingsPeople::open(fixture::kept_on_a_silent_computer()).await;
    settings.members().publish_invite(fixture::invite_for_nobody()).expect("the invite is listed");
    settings.settle();
    settings.click("invite-11");
    assert!(says(&mut settings, "Ana’s Mac does not answer"));
    assert!(says(&mut settings, advice));
    settings.click("invite-done");

    settings.click("you-devices");
    settings.click("devices-add");
    assert!(says(&mut settings, "Scan or enter the code on the new device."));
    assert!(says(&mut settings, advice));

    // The computer answers, and the notice leaves.
    let synced = kept_library::synced(Some(kept_library::COMPUTER));
    settings.app.host.opened_settings().sync().set_status(synced);
    settings.settle();
    assert!(!says(&mut settings, advice));
    settings.finish();
}
