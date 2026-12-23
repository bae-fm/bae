use std::sync::Arc;

use bae_gpui_bae_kit::BridgeAddDevice;
use bae_gpui_bae_kit_services::MembershipReads;
use bae_gpui_bae_kit_store::{ScreenSubscription, UnansweredCount};
use bae_gpui_fake_core::{
    FakeAddDevice, FakeMemberReads, FakeMemberSettings, OwedAnswers, RecordedCall,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

#[derive(Default)]
struct InvitePage {
    read: ScreenSubscription,
    answered: bool,
}

#[gpui::test]
fn invite_screen_releases_its_read_and_sync_hold(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let mut reads = FakeMemberReads::default();
    reads.invite.set("invite-1".to_owned(), vec![Ok(None)]);
    let pairing = Arc::new(FakeAddDevice::new(
        line.clone(),
        BridgeAddDevice { id: "1".into(), code: "CODE".into(), qr_text: "CODE".into() },
    ));
    let settings = FakeMemberSettings::new(line.clone(), reads, pairing);
    let count = UnansweredCount::default();
    let page = cx.new(|_| InvitePage::default());

    let hold = settings.hold_invite_screen_sync();
    let source = settings.invite("invite-1".to_owned()).unwrap();
    page.update(cx, |page, cx| {
        page.read.start(
            source,
            &count,
            cx,
            |page, answer| {
                assert!(answer.unwrap().is_none());
                page.answered = true;
            },
            |error| panic!("{error}"),
        );
    });
    settling.wait(cx, |_| count.value()).unwrap();
    page.read_with(cx, |page, _| assert!(page.answered));
    page.update(cx, |page, _| drop(page.read.stop()));
    drop(hold);
    settling.wait(cx, |_| count.value()).unwrap();

    let calls = line.calls();
    assert_eq!(calls.iter().filter(|call| call.name == "release_invite_screen_sync").count(), 1);
    assert!(calls.contains(&RecordedCall::new("subscribe_invite.cancel", "\"invite-1\"")));
    assert!(line.snapshot().open_reads.is_empty());
}
