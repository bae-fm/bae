use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    diagnostics::BugReports,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeDropboxLocation, BridgeError, BridgeErrorCategory, BridgeInvite, BridgeInviteProgress,
    BridgeInviteShown, BridgeJoinRequest, BridgeMemberAccess, BridgeMemberRole,
    BridgePendingReason, BridgePendingWait, BridgeStorageFailure, BridgeStorageLocation,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, InviteStorage, LibrarySessionHandle, MembershipStore, PreparedLibrary,
    SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, focus, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind,
    ButtonSize, ButtonTone, GpuiButton, Presentations,
};
use bae_gpui_fake_core::{FakeAppHandleSync, FakeBridgeHost, FakeMemberSettings};
use bae_gpui_services::{
    app_error_alert::{AppAlert, AppErrorAlert},
    ui_store::UiStore,
};
use bae_gpui_settings_window::{GpuiInviteParts, GpuiSettingsInvite, GpuiSettingsInviteCode};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, TestAppContext, WeakEntity, Window, WindowAppearance,
};

use crate::{test_strings::strings_in, FakeApp};

const INVITE: &str = "55555555-5555-4555-8555-555555555555";
const CODE: &str = "CVI1-MADEUPINVITECODE";
const EMAIL: &str = "dan@example.com";

type Parts = GpuiInviteParts<FakeAppHandleSync, FakeMemberSettings>;

/// The invites whose requests the code sheets closed over.
type Dismissed = Rc<RefCell<Vec<Option<String>>>>;

/// What each sheet the screen opens is given.
#[derive(Clone)]
struct Given {
    sync: Arc<FakeAppHandleSync>,
    membership: Entity<MembershipStore<FakeMemberSettings>>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    stack: WeakEntity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    dismissed: Dismissed,
}

impl Given {
    fn parts(&self, cx: &mut gpui::App) -> Parts {
        Parts::new(
            self.sync.clone(),
            self.membership.clone(),
            SyncStatusStore::new(cx),
            cx.new(|_| DeviceTimeZone::default()),
            self.ui.clone(),
            self.unanswered.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            self.stack.clone(),
            self.theme.clone(),
            strings_in("en-US").into_entity(cx),
        )
    }

    fn open_form(&self, storage: InviteStorage, window: &mut Window, cx: &mut gpui::App) {
        let given = self.clone();
        let parts = self.parts(cx);
        let created = move |invite, window: &mut Window, cx: &mut gpui::App| {
            given.open_code(invite, window, cx)
        };
        GpuiSettingsInvite::open(parts, storage, created, window, cx);
    }

    fn open_code(&self, invite: String, window: &mut Window, cx: &mut gpui::App) {
        let dismissed = self.dismissed.clone();
        let parts = self.parts(cx);
        let storage = BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: "fixture-space".into() },
            account_label: None,
            folder_label: None,
        };
        let told = move |undecided, _: &mut Window, _: &mut gpui::App| {
            dismissed.borrow_mut().push(undecided)
        };
        GpuiSettingsInviteCode::open(parts, invite, storage, told, window, cx);
    }
}

/// The screen that presents the sheets, as People does: a button for the form
/// on each kind of storage and one for the invite's row.
struct Screen {
    given: Given,
    invite: FocusHandle,
    invite_s3: FocusHandle,
    row: FocusHandle,
}

impl Render for Screen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.given.theme.read(cx).theme();
        let form = self.given.clone();
        let s3 = self.given.clone();
        let row = self.given.clone();
        div()
            .size_full()
            .flex()
            .items_start()
            .child(
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("open-invite", "Invite…", &self.invite),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| form.open_form(InviteStorage::Dropbox, window, cx),
                        cx,
                    ),
            )
            .child(
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("open-invite-s3", "Invite to S3…", &self.invite_s3),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| s3.open_form(InviteStorage::S3, window, cx),
                        cx,
                    ),
            )
            .child(
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("open-invite-row", EMAIL, &self.row),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| row.open_code(INVITE.into(), window, cx),
                        cx,
                    ),
            )
    }
}

/// The window: the screen, and the sheets over it, which are not its children.
struct Root {
    root: FocusHandle,
    screen: Entity<Screen>,
    stack: Entity<Presentations>,
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div()
            .size_full()
            .relative()
            .child(self.screen.clone().cached(StyleRefinement::default().size_full()))
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

struct Sheets {
    app: FakeApp,
    window: HarnessWindow,
    members: Arc<FakeMemberSettings>,
    given: Given,
    alert: Entity<AppErrorAlert>,
}

impl Sheets {
    async fn show() -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let library = FakeBridgeHost::device_with_a_library().libraries[0].clone();
        let handle = app.host.prepared(library).open(false).unwrap();
        let members = handle.membership_reads();
        let sync = LibrarySessionHandle::sync(&*handle);
        let unanswered = UnansweredCount::default();
        let count = unanswered.clone();
        app.also_await(move |_| count.value());
        let alert = app.cx.new(AppErrorAlert::new);
        let membership = app.cx.new(|cx| {
            MembershipStore::new(
                members.clone(),
                &unanswered,
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                |error| assert!(matches!(error, BridgeError::Diagnostic { .. }), "{error}"),
                cx,
            )
        });
        let (ui_alert, dismissed) = (alert.clone(), Dismissed::default());
        let opened = dismissed.clone();
        let opening = app.cx.update(|cx| {
            let ui = cx.new(|cx| UiStore::new(ui_alert, cx));
            cx.open_window(Default::default(), move |window, cx| {
                let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
                let theme = GpuiWindowTheme::fixed(theme, cx);
                cx.new(|cx| {
                    let root = cx.focus_handle();
                    let strings = strings_in("en-US").into_entity(cx);
                    let stack = cx.new(|cx| {
                        Presentations::new(root.clone(), theme.clone(), strings, true, window, cx)
                    });
                    let given = Given {
                        sync,
                        membership,
                        ui,
                        unanswered,
                        stack: stack.downgrade(),
                        theme,
                        dismissed: opened,
                    };
                    let invite = cx.focus_handle().tab_stop(true);
                    window.focus(&invite, cx);
                    let screen = cx.new(|cx| Screen {
                        given: given.clone(),
                        invite,
                        invite_s3: cx.focus_handle().tab_stop(true),
                        row: cx.focus_handle().tab_stop(true),
                    });
                    cx.set_global(Staged(given));
                    Root { root, screen, stack }
                })
            })
        });
        app.cx.run_until_parked();
        let mut window = HarnessWindow::new(opening.await.unwrap().into(), &app.cx);
        window.set_viewport();
        window.visual.update(|window, _| window.activate_window());
        app.settle().unwrap();
        // The window's error alert takes the errors it is told of.
        let id = window.visual.update(|window, _| window.window_handle().window_id());
        app.cx.update(|cx| alert.update(cx, |alert, cx| alert.place_pending(id, cx)));
        let given = app.cx.update(|cx| cx.global::<Staged>().0.clone());
        Self { app, window, members, given, alert }
    }

    /// Press the control `id`, within a discrete input's budget and a draw for
    /// each of the `answers` it then shows.
    fn press(&mut self, id: &'static str, answers: usize) {
        let window = &mut self.window;
        let budget = WorkBudget::discrete(id)
            .allow_draws(2 + answers, "the press, the release and each visible answer");
        self.app.counted(budget, |_| window.click(id));
    }

    /// Make the library change as `change` does, which the window shows within
    /// a draw for each of its `answers`.
    fn library(
        &mut self,
        label: &'static str,
        answers: usize,
        change: impl FnOnce(&FakeMemberSettings),
    ) {
        let members = self.members.clone();
        let budget =
            WorkBudget::discrete(label).allow_draws(answers, "a draw for each visible answer");
        self.app.counted(budget, |_| change(&members));
    }

    fn publish(&mut self, label: &'static str, answers: usize, invite: BridgeInvite) {
        self.library(label, answers, |members| members.publish_invite(invite).unwrap());
    }

    fn end(&mut self, label: &'static str, answers: usize) {
        self.library(label, answers, |members| members.end_invite(INVITE).unwrap());
    }

    fn calls(&self, name: &str) -> Vec<String> {
        self.app.host.line.arguments(name)
    }

    /// The words the window paints, with plain spaces where a line keeps its
    /// last words together.
    fn words(&mut self) -> Vec<String> {
        let painted = self.window.painted_words().into_iter();
        painted.map(|words| words.replace('\u{a0}', " ")).collect()
    }

    fn shows(&mut self, words: &str) -> bool {
        self.words().iter().any(|painted| painted == words)
    }

    fn sheet_is_open(&mut self) -> bool {
        self.window.visual.debug_bounds("sheet").is_some()
    }

    fn dismissed(&self) -> Vec<Option<String>> {
        self.given.dismissed.borrow().clone()
    }

    fn alerted(&mut self) -> Option<(Option<String>, String)> {
        let window = self.window.visual.update(|window, _| window.window_handle().window_id());
        self.app.cx.update(|cx| match &self.alert.read(cx).shown(window)?.alert {
            AppAlert::Error { error, title, .. } => Some((title.clone(), error.line.clone())),
            AppAlert::CutOff { .. } => panic!("the invite sheets ask about no removed device"),
        })
    }

    /// Close the staged window, and then the app.
    fn finish(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.cx.run_until_parked();
        self.app.finish();
    }

    fn assert_held(&self, held: usize, released: usize) {
        assert_eq!(self.calls("hold_invite_screen_sync").len(), held);
        assert_eq!(self.calls("release_invite_screen_sync").len(), released);
    }

    /// Open the invite's row over `invite` as the library has it.
    fn open_row(&mut self, invite: BridgeInvite) {
        self.members.publish_invite(invite).unwrap();
        self.app.settle().unwrap();
        self.press("open-invite-row", 1);
        assert!(self.sheet_is_open());
    }

    fn refuse_writes(&self) {
        self.members.replies.lock().unwrap().write = Err(refusal());
    }
}

/// The staged window's parts, for the test to read once it opened.
struct Staged(Given);

impl gpui::Global for Staged {}

fn refusal() -> BridgeError {
    BridgeError::diagnostic(
        BridgeErrorCategory::Storage { failure: BridgeStorageFailure::ProviderUnavailable },
        "the fixture refuses the call".to_owned(),
    )
}

fn invite(shown: BridgeInviteShown) -> BridgeInvite {
    BridgeInvite {
        id: INVITE.into(),
        member: "invitee".into(),
        label: Some(EMAIL.into()),
        label_initials: Some("D".into()),
        role: Some(BridgeMemberRole::Member),
        made_at: std::time::UNIX_EPOCH,
        ends_at: std::time::UNIX_EPOCH,
        access: BridgeMemberAccess::ProviderAccount { email: EMAIL.into() },
        shown,
        held: None,
    }
}

fn granting() -> BridgeInvite {
    invite(BridgeInviteShown::Granting)
}

fn with_progress(progress: BridgeInviteProgress) -> BridgeInvite {
    invite(BridgeInviteShown::Code { code: CODE.into(), progress })
}

fn waiting() -> BridgeInvite {
    with_progress(BridgeInviteProgress::Waiting)
}

fn deciding() -> BridgeInvite {
    let request = BridgeJoinRequest::fixture(INVITE, "Dan", "Dan's laptop", 412_778);
    with_progress(BridgeInviteProgress::Deciding { request: Arc::new(request) })
}

fn joining() -> BridgeInvite {
    with_progress(BridgeInviteProgress::Joining { name: "Dan".into(), initials: "D".into() })
}

#[gpui::test]
async fn a_request_approved_once_sends_one_answer(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(deciding());
    assert!(sheets.shows("Dan wants to join"));
    assert!(sheets.shows("Approve if the codes match."));
    assert!(sheets.shows("412 778"));

    let budget = WorkBudget::discrete("Approve, pressed twice")
        .allow_draws(6, "two clicks, the answers going off and coming back");
    let window = &mut sheets.window;
    sheets.app.counted(budget, |app| {
        app.host.line.hold("approve_join_request");
        for _ in 0..2 {
            window.click("invite-approve");
            app.cx.run_until_parked();
        }
        app.host.line.release("approve_join_request");
    });
    assert_eq!(sheets.calls("approve_join_request"), [INVITE]);

    sheets.publish("The person joins", 1, joining());
    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.dismissed(), [None]);
    sheets.assert_held(1, 1);
    sheets.finish();
}

#[gpui::test]
async fn a_refused_invitation_keeps_its_fields(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.press("open-invite", 1);
    sheets.type_email();
    sheets.refuse_writes();

    sheets.press("invite-create", 2);

    assert_eq!(sheets.calls("invite_member").len(), 1);
    assert!(sheets.shows("Invite a person"));
    assert!(sheets.shows(EMAIL));
    assert!(sheets.shows(&refusal_line()));
    sheets.press("invite-cancel", 0);
    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.calls("subscribe_invite"), Vec::<String>::new());
    sheets.finish();
}

#[gpui::test]
async fn a_made_invitation_opens_its_code(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.press("open-invite", 1);
    sheets.type_email();

    sheets.enter(3);

    let member = "Member, account dan@example.com, SevenDays";
    assert_eq!(sheets.calls("invite_member"), [member]);
    assert!(!sheets.shows("Invite a person"));
    assert!(sheets.shows("Sharing the library with dan@example.com…"));
    sheets.press("invite-done", 0);
    sheets.assert_held(1, 1);
    sheets.finish();
}

#[gpui::test]
async fn an_invitation_asks_for_the_chosen_role_and_lifetime(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.press("open-invite", 1);
    sheets.type_email();
    sheets.press("admin", 1);
    sheets.press("thirty-days", 1);

    sheets.press("invite-create", 3);

    let admin = "Admin, account dan@example.com, ThirtyDays";
    assert_eq!(sheets.calls("invite_member"), [admin]);
    sheets.finish();
}

#[gpui::test]
async fn my_key_replaces_the_fields_for_theirs(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.press("open-invite-s3", 1);
    assert!(sheets.shows("Access key ID"));

    sheets.press("invite-key-owner", 1);
    assert!(!sheets.shows("Access key ID"));
    assert!(sheets.words().join(" ").contains("To remove them later"));
    sheets.press("invite-key-owner", 1);
    assert!(sheets.shows("Access key ID"));
    sheets.press("invite-key-owner", 1);
    sheets.press("invite-create", 3);

    assert_eq!(sheets.calls("invite_member"), ["Member, held key, SevenDays"]);
    sheets.finish();
}

#[gpui::test]
async fn copy_code_copies_the_invitations_code(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());

    sheets.press("scan-code-copy", 0);

    let copied = sheets.app.cx.update(|cx| cx.read_from_clipboard()).and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(CODE));
    sheets.finish();
}

#[gpui::test]
async fn keeping_an_invitation_cancels_nothing(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());
    sheets.press("invite-cancel-invite", 0);

    sheets.press("alert-answer-1", 0);

    assert!(!sheets.shows("Cancel this invite?"));
    assert!(sheets.sheet_is_open());
    assert_eq!(sheets.calls("cancel_invite"), Vec::<String>::new());
    sheets.finish();
}

#[gpui::test]
async fn a_sheet_closed_and_opened_again_reads_again(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());
    sheets.press("invite-done", 0);
    assert!(!sheets.sheet_is_open());
    sheets.assert_held(1, 1);
    assert_eq!(sheets.calls("subscribe_invite.cancel").len(), 1);

    sheets.press("open-invite-row", 1);

    assert!(sheets.shows("Scan or enter the code on their device."));
    assert_eq!(sheets.calls("subscribe_invite").len(), 2);
    sheets.window.shortcut("escape");
    sheets.app.settle().unwrap();
    assert!(!sheets.sheet_is_open());
    sheets.assert_held(2, 2);
    assert_eq!(sheets.calls("subscribe_invite.cancel").len(), 2);
    assert_eq!(sheets.dismissed(), [None, None]);
    sheets.finish();
}

#[gpui::test]
async fn a_declined_request_sends_one_answer(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(deciding());

    sheets.press("invite-decline", 2);
    sheets.end("The declined invite leaves", 1);

    assert_eq!(sheets.calls("decline_join_request"), [INVITE]);
    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.dismissed(), [None]);
    sheets.assert_held(1, 1);
    sheets.finish();
}

#[gpui::test]
async fn a_cancelled_invitation_closes(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());

    sheets.press("invite-cancel-invite", 0);
    assert!(sheets.shows("Cancel this invite?"));
    assert!(sheets.shows("dan@example.com will not be able to use this invite."));
    assert_eq!(sheets.calls("cancel_invite"), Vec::<String>::new());
    sheets.press("alert-answer-0", 2);

    assert_eq!(sheets.calls("cancel_invite"), [INVITE]);
    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.dismissed(), [None]);
    sheets.assert_held(1, 1);
    sheets.finish();
}

#[gpui::test]
async fn an_expired_invitation_closes(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());

    sheets.end("The invite expires", 2);

    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.dismissed(), [None]);
    sheets.assert_held(1, 1);
    sheets.finish();
}

#[gpui::test]
async fn a_closed_request_is_told_to_the_caller(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(deciding());

    sheets.press("invite-close", 0);

    assert_eq!(sheets.dismissed(), [Some(INVITE.to_owned())]);
    assert_eq!(sheets.calls("approve_join_request"), Vec::<String>::new());
    assert_eq!(sheets.calls("decline_join_request"), Vec::<String>::new());
    sheets.finish();
}

#[gpui::test]
async fn a_closed_window_releases_the_hold(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());

    sheets.window.visual.update(|window, _| window.remove_window());
    sheets.app.cx.run_until_parked();

    sheets.assert_held(1, 1);
    sheets.app.settle().unwrap();
    sheets.app.finish();
}

#[gpui::test]
async fn a_request_after_the_sheet_closed_opens_nothing(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());
    sheets.press("invite-done", 0);

    sheets.publish("A request arrives", 0, deciding());

    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.calls("subscribe_invite.cancel").len(), 1);
    sheets.finish();
}

#[gpui::test]
async fn closing_one_code_leaves_the_others(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());
    let given = sheets.given.clone();
    sheets.window.visual.update(|window, cx| given.open_code(INVITE.into(), window, cx));
    sheets.app.settle().unwrap();
    sheets.assert_held(2, 0);

    sheets.press("invite-done", 0);

    sheets.assert_held(2, 1);
    sheets.publish("The request arrives", 1, deciding());
    assert!(sheets.shows("Dan wants to join"));
    sheets.window.shortcut("escape");
    sheets.app.settle().unwrap();
    assert!(!sheets.sheet_is_open());
    sheets.assert_held(2, 2);
    sheets.finish();
}

#[gpui::test]
async fn a_cancel_that_fails_after_the_sheet_closed_shows_in_the_alert(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());
    sheets.refuse_writes();
    sheets.press("invite-cancel-invite", 0);
    sheets.app.host.line.hold("cancel_invite");
    sheets.window.click("alert-answer-0");
    sheets.app.cx.run_until_parked();
    sheets.window.click("invite-done");
    sheets.app.cx.run_until_parked();
    sheets.app.host.line.release("cancel_invite");
    sheets.app.settle().unwrap();

    let line = format!("Could not cancel the invite: {}", refusal_line());
    assert_eq!(sheets.alerted(), Some((None, line)));
    sheets.finish();
}

#[gpui::test]
async fn an_offline_computer_says_the_code_waits(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(granting());
    assert!(sheets.shows("Sharing the library with dan@example.com…"));

    let waiting = invite(BridgeInviteShown::WaitingForStorage);
    sheets.publish("The computer goes offline", 1, waiting);

    let waits = "bae will show the code when this computer reconnects and Dropbox shares the \
                 library with dan@example.com.";
    assert!(sheets.words().join(" ").contains(waits));
    assert!(!sheets.shows("Sharing the library with dan@example.com…"));
    sheets.finish();
}

#[gpui::test]
async fn a_failed_read_shows_in_the_sheet(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.members.fail_invite_reads(INVITE, refusal());

    sheets.press("open-invite-row", 1);

    assert!(sheets.shows(&refusal_line()));
    assert!(!sheets.shows("Cancel invite"));
    sheets.press("invite-done", 0);
    sheets.finish();
}

#[gpui::test]
async fn held_invite_opens_its_error_behind_details(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    let cause = "the fixture's storage refused the request";
    let reason = BridgePendingReason {
        key: "core.pending.reason.storage".into(),
        detail: Some(cause.into()),
        causes: Vec::new(),
    };
    sheets.open_row(BridgeInvite { held: Some(BridgePendingWait { reason }), ..granting() });
    assert!(sheets.shows("Cloud request failed"));
    assert!(!sheets.shows(cause));

    sheets.press("invite-held-details", 1);

    assert!(sheets.words().join(" ").contains(cause));
    sheets.finish();
}

#[gpui::test]
async fn a_failed_call_shows_beside_a_failed_read(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.open_row(waiting());
    sheets.refuse_writes();
    sheets.press("invite-cancel-invite", 0);

    let budget = WorkBudget::discrete("Cancel invite, then its read and its call fail")
        .allow_draws(4, "the press, the release, the failed read and the failed call");
    let (window, members) = (&mut sheets.window, sheets.members.clone());
    sheets.app.counted(budget, |app| {
        app.host.line.hold("cancel_invite");
        window.click("alert-answer-0");
        app.cx.run_until_parked();
        members.fail_invite_reads(INVITE, refusal());
        app.cx.run_until_parked();
        app.host.line.release("cancel_invite");
    });

    assert_eq!(sheets.calls("cancel_invite"), [INVITE]);
    let line = refusal_line();
    assert_eq!(sheets.words().iter().filter(|words| **words == line).count(), 2);
    assert_eq!(sheets.alerted(), None);
    sheets.finish();
}

#[gpui::test]
async fn the_form_names_its_controls_in_tab_order(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.window.activate_accessibility();
    sheets.press("open-invite", 1);

    sheets.window.accessible_node("Dialog", "Invite a person");
    assert_eq!(sheets.focused(), "Dropbox email");
    for label in ["Member", "7 days"] {
        assert_eq!(sheets.window.accessible_node("RadioButton", label)["aria"]["toggled"], "True");
    }
    for label in ["Admin", "30 days"] {
        assert_eq!(sheets.window.accessible_node("RadioButton", label)["aria"]["toggled"], "False");
    }
    sheets.window.type_text("d@example.com");
    sheets.app.settle().unwrap();
    let order = ["Member", "7 days", "Cancel", "Create invite", "Dropbox email"];
    for label in order {
        sheets.window.shortcut("tab");
        assert_eq!(sheets.focused(), label);
    }
    sheets.window.shortcut("escape");
    sheets.app.settle().unwrap();
    assert!(!sheets.sheet_is_open());
    assert_eq!(sheets.focused(), "Invite…");
    sheets.finish();
}

#[gpui::test]
async fn a_request_names_its_answers_in_tab_order(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.window.activate_accessibility();
    sheets.members.publish_invite(deciding()).unwrap();
    sheets.app.settle().unwrap();
    sheets.press("open-invite-row", 1);

    sheets.window.accessible_node("Dialog", "Dan wants to join");
    assert_eq!(sheets.focused(), "Close");
    for label in ["Decline", "Approve", "Close"] {
        sheets.window.shortcut("tab");
        assert_eq!(sheets.focused(), label);
    }
    sheets.finish();
}

#[gpui::test]
async fn a_code_names_its_buttons_in_tab_order(_cx: &mut TestAppContext) {
    let mut sheets = Sheets::show().await;
    sheets.window.activate_accessibility();
    sheets.members.publish_invite(waiting()).unwrap();
    sheets.app.settle().unwrap();
    sheets.press("open-invite-row", 1);

    sheets.window.accessible_node("Dialog", "Invite");
    assert_eq!(sheets.focused(), "Done");
    for label in ["Copy code", "Cancel invite", "Done"] {
        sheets.window.shortcut("tab");
        assert_eq!(sheets.focused(), label);
    }
    sheets.finish();
}

impl Sheets {
    /// Press Enter in the form, within the budget of one key and the `answers` it then shows.
    fn enter(&mut self, answers: usize) {
        let window = &mut self.window;
        let budget = WorkBudget::discrete("Enter")
            .allow_draws(2 + answers, "the key and each visible answer");
        self.app.counted(budget, |_| window.shortcut("enter"));
    }

    /// Type the account email into the form's field.
    fn type_email(&mut self) {
        let window = &mut self.window;
        let budget = WorkBudget::discrete("Type the account email")
            .allow_draws(EMAIL.len() + 1, "a draw for each character, and Create invite on");
        self.app.counted(budget, |_| window.type_text(EMAIL));
    }

    /// The name of the control that has the keys.
    fn focused(&mut self) -> String {
        let aria = self.window.focused_aria();
        aria["label"].as_str().unwrap_or_else(|| panic!("no name: {aria}")).to_owned()
    }
}

fn refusal_line() -> String {
    refusal().display_error(&crate::test_strings::english()).unwrap().line
}
