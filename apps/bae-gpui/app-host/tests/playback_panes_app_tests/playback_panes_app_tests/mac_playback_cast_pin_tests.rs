//! The sheet that asks for an AirPlay receiver's PIN or password: the field turns off while the
//! code is out, and when the receiver refuses the code, the field has the keyboard again with the
//! refused code selected, so typing replaces it. A receiver that asks for a PIN and then a
//! password gets a field for each.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAirPlayCode, BridgeAirPlayCodeAsked, BridgeAirPlayCodeRefused, BridgeAirPlayCodeRequest,
    BridgeCastReceiver, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::CastStart;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeCast, FakeCode, OwedAnswers, RecordedCall};
use bae_gpui_now_playing::{CastPinParts, GpuiPlaybackCastPin};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use crate::layer_window::LayerWindow;

struct Pairing {
    stack: Entity<Presentations>,
    root: FocusHandle,
    _pin: Entity<GpuiPlaybackCastPin>,
}

impl Render for Pairing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div().size_full().relative().child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// A window with the code sheet's host, and a cast to a receiver that asks for codes.
struct Sheet {
    layers: LayerWindow<Pairing>,
    start: Entity<CastStart>,
    /// What the cast asks of the fake, which a test holds to keep an answer out.
    calls: OwedAnswers,
    settling: Settling,
}

impl Sheet {
    async fn open(asks: Vec<FakeCode>) -> Self {
        let calls = OwedAnswers::default();
        let fake = FakeCast {
            line: calls.clone(),
            expects_codes: asks,
            outcome: Some(Ok(())),
            ..Default::default()
        };
        let made = Rc::new(RefCell::new(None));
        let start_made = made.clone();
        let layers = LayerWindow::open("en-US", move |parts, window, cx| {
            let start = cx.new(|_| {
                CastStart::new(Arc::new(fake), UnansweredCount::default(), |error, _| {
                    panic!("{error}")
                })
            });
            start_made.replace(Some(start.clone()));
            let pin = cx.new(|cx| {
                let parts =
                    CastPinParts::new(start, parts.stack.clone(), parts.theme, parts.strings);
                GpuiPlaybackCastPin::new(parts, window, cx)
            });
            Pairing { stack: parts.stack, root: parts.root, _pin: pin }
        })
        .await;
        let start = made.take().expect("the window made its cast start");
        let settling = layers.component.app.cx.update(|cx| Settling::install(cx, calls.clone()));
        Self { layers, start, calls, settling }
    }

    /// Cast to the receiver, which asks for its first code.
    fn cast(&mut self) {
        let receiver = BridgeCastReceiver {
            id: "kitchen".into(),
            name: "Kitchen".into(),
            kind: BridgeRendererKind::AirPlay,
            model: None,
            address: "192.0.2.40".into(),
            takes_volume: true,
        };
        let (start, settling) = (self.start.clone(), &self.settling);
        let opens = WorkBudget::discrete("The receiver asks for a code")
            .allow_draws(2, "GPUI draws the sheet and its field's focus");
        self.layers.component.app.counted(opens, |app| {
            app.cx.update(|cx| start.update(cx, |start, cx| start.cast(receiver, cx)));
            settling.wait(&app.cx, |_| 0).unwrap();
        });
    }

    /// Type `text`, a key at a time.
    fn type_text(&mut self, text: &str) {
        for character in text.chars() {
            self.layers
                .component
                .input("Type a character", |window| window.type_text(&character.to_string()));
        }
    }

    /// Press `keys`, and hand on what the cast owes for it.
    fn press(&mut self, name: &'static str, keys: &str) {
        self.layers.input(name, 3, "GPUI draws the key and what core answers it", |window| {
            window.shortcut(keys)
        });
        self.answer(name);
    }

    /// Hand on what the cast owes.
    fn answer(&mut self, name: &'static str) {
        let settling = &self.settling;
        let answered = WorkBudget::discrete(name).allow_draws(2, "GPUI draws core's answer");
        self.layers.component.app.counted(answered, |app| settling.wait(&app.cx, |_| 0).unwrap());
    }

    fn words(&mut self) -> Vec<String> {
        self.layers.component.input.painted_words()
    }

    /// What the sheet's one field, named `label`, reads.
    fn field(&mut self, label: &str) -> String {
        self.layers.component.input.activate_accessibility();
        self.layers.component.app.settle().unwrap();
        let tree = self.layers.component.input.tree();
        let mut fields = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["label"] == label && node["aria"]["value"].is_string());
        let value = fields.next().expect("the sheet has the field")["aria"]["value"].clone();
        assert!(fields.next().is_none(), "the sheet has one field");
        value.as_str().expect("the field has a value").to_owned()
    }
}

fn asks(code: BridgeAirPlayCode, entered: &str) -> FakeCode {
    FakeCode {
        request: BridgeAirPlayCodeRequest {
            code,
            why: BridgeAirPlayCodeAsked::FirstPairing,
            last_try: None,
        },
        entered: entered.to_owned(),
        refuses_first: None,
    }
}

/// Send `typed` to a receiver that asks for `code`, have it refuse it, and check that the field
/// has the keyboard with all of `typed` selected. `shown` is how the field reads it, and
/// `replaced` how it reads the one character typed over it.
async fn expect_refused_code_selected(
    code: BridgeAirPlayCode,
    label: &str,
    typed: &str,
    shown: &str,
    replaced: &str,
) {
    let refused =
        FakeCode { refuses_first: Some(BridgeAirPlayCodeRefused::WrongCode), ..asks(code, typed) };
    let mut sheet = Sheet::open(vec![refused]).await;
    sheet.calls.hold("receiver_checks");
    sheet.cast();
    sheet.type_text(typed);
    assert_eq!(sheet.field(label), shown, "the field takes the keyboard as the sheet opens");

    sheet.press("Press Enter to pair", "enter");
    assert!(sheet.words().contains(&"Pairing…".to_owned()));
    sheet.type_text("9");
    assert_eq!(sheet.field(label), shown, "the field is off while the code is out");

    sheet.calls.release("receiver_checks");
    sheet.answer("The receiver refuses the code");
    assert_eq!(sheet.field(label), shown, "the refused code stays");
    let words = sheet.words();
    assert!(words.iter().any(|words| words.contains("did not")), "{words:?}");
    sheet.type_text("7");
    assert_eq!(sheet.field(label), replaced, "typing replaces the selected code");
    let words = sheet.words();
    assert!(!words.iter().any(|words| words.contains("did not")), "{words:?}");

    sheet.press("Press Escape", "escape");
    let words = sheet.words();
    assert!(!words.contains(&"Pair with Kitchen".to_owned()), "{words:?}");
    sheet.layers.close();
}

#[gpui::test]
async fn refused_pin_keeps_the_keyboard(_cx: &mut TestAppContext) {
    expect_refused_code_selected(BridgeAirPlayCode::Pin, "PIN", "4821", "4821", "7").await;
}

#[gpui::test]
async fn refused_password_keeps_the_keyboard(_cx: &mut TestAppContext) {
    let masked = "•".repeat("gardenwall".len());
    expect_refused_code_selected(
        BridgeAirPlayCode::Password,
        "Password",
        "gardenwall",
        &masked,
        "•",
    )
    .await;
}

#[gpui::test]
async fn undo_and_redo_change_the_pin(_cx: &mut TestAppContext) {
    let answer = RecordedCall::new("cast_answer", "kitchen");
    let mut sheet = Sheet::open(vec![asks(BridgeAirPlayCode::Pin, "4821")]).await;
    sheet.cast();
    sheet.type_text("482");
    // Moving the caret away and back ends the run of typing.
    sheet.press("Move the caret left", "left");
    sheet.press("Move the caret right", "right");
    sheet.type_text("1");

    sheet.press("Undo the last digit", "ctrl-z");
    assert_eq!(sheet.field("PIN"), "482");
    sheet.press("Press Enter with a digit short", "enter");
    assert!(!sheet.calls.calls().contains(&answer), "Pair is off with a digit short");

    sheet.press("Redo the last digit", "ctrl-shift-z");
    sheet.press("Press Enter to pair", "enter");
    assert!(sheet.calls.calls().contains(&answer));
    sheet.layers.close();
}

#[gpui::test]
async fn undo_after_a_dropped_letter(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(vec![asks(BridgeAirPlayCode::Pin, "4821")]).await;
    sheet.cast();
    sheet.type_text("4x8");
    assert_eq!(sheet.field("PIN"), "48");
    sheet.press("Undo the typing", "ctrl-z");
    assert_eq!(sheet.field("PIN"), "");
    sheet.press("Redo the typing", "ctrl-shift-z");
    assert_eq!(sheet.field("PIN"), "48");
    sheet.press("Press Escape", "escape");
    sheet.layers.close();
}

#[gpui::test]
async fn a_password_asked_after_the_pin_gets_its_own_field(_cx: &mut TestAppContext) {
    let both =
        vec![asks(BridgeAirPlayCode::Pin, "4821"), asks(BridgeAirPlayCode::Password, "gardenwall")];
    let mut sheet = Sheet::open(both).await;
    sheet.cast();
    sheet.type_text("4821");
    sheet.press("Press Enter to send the PIN", "enter");
    assert_eq!(sheet.field("Password"), "", "the password field starts empty");

    sheet.type_text("gardenwall");
    assert_eq!(sheet.field("Password"), "•".repeat("gardenwall".len()));
    sheet.press("Press Enter to send the password", "enter");
    let words = sheet.words();
    assert!(!words.contains(&"Pair with Kitchen".to_owned()), "{words:?}");
    assert!(sheet.calls.calls().contains(&RecordedCall::new("cast_answer", "kitchen")));
    sheet.layers.close();
}
