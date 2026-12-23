//! The sheet that asks for an AirPlay receiver's PIN or password: the field turns off while the
//! code is out, and when the receiver refuses the code, the field has the keyboard again with the
//! refused code selected, so typing replaces it.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAirPlayCode, BridgeAirPlayCodeAsked, BridgeAirPlayCodeRefused, BridgeAirPlayCodeRequest,
    BridgeCastReceiver, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::CastStart;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeCast, OwedAnswers};
use bae_gpui_now_playing::{CastPinParts, GpuiPlaybackCastPin};
use bae_gpui_test_support::Settling;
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
    let line = OwedAnswers::default();
    let calls = line.clone();
    let request = BridgeAirPlayCodeRequest {
        code,
        why: BridgeAirPlayCodeAsked::FirstPairing,
        last_try: None,
    };
    let fake = FakeCast {
        line,
        expects_code: Some((request, typed.to_owned())),
        refuses_first: Some(BridgeAirPlayCodeRefused::WrongCode),
        outcome: Some(Ok(())),
        ..Default::default()
    };
    let made = Rc::new(RefCell::new(None));
    let start_made = made.clone();
    let mut layers = LayerWindow::open("en-US", move |parts, window, cx| {
        let start = cx.new(|_| {
            CastStart::new(Arc::new(fake), UnansweredCount::default(), |error, _| panic!("{error}"))
        });
        start_made.replace(Some(start.clone()));
        let pin = cx.new(|cx| {
            let parts = CastPinParts::new(start, parts.stack.clone(), parts.theme, parts.strings);
            GpuiPlaybackCastPin::new(parts, window, cx)
        });
        Pairing { stack: parts.stack, root: parts.root, _pin: pin }
    })
    .await;
    let start = made.take().expect("the window made its cast start");
    let settling = layers.component.app.cx.update(|cx| Settling::install(cx, calls.clone()));
    let receiver = BridgeCastReceiver {
        id: "kitchen".into(),
        name: "Kitchen".into(),
        kind: BridgeRendererKind::AirPlay,
        model: None,
        address: "192.0.2.40".into(),
        takes_volume: true,
    };
    calls.hold("receiver_checks");
    layers.component.input.visual.update(|_, cx| {
        start.update(cx, |start, cx| start.cast(receiver, cx));
    });
    settle(&mut layers, &settling);

    layers.component.input.type_text(typed);
    assert_eq!(field(&mut layers, label), shown, "the field takes the keyboard as the sheet opens");

    layers.component.input.shortcut("enter");
    settle(&mut layers, &settling);
    assert!(layers.component.input.painted_words().contains(&"Pairing…".to_owned()));
    layers.component.input.type_text("9");
    assert_eq!(field(&mut layers, label), shown, "the field is off while the code is out");

    calls.release("receiver_checks");
    settle(&mut layers, &settling);
    assert_eq!(field(&mut layers, label), shown, "the refused code stays");
    let words = layers.component.input.painted_words();
    assert!(words.iter().any(|words| words.contains("did not")), "{words:?}");
    layers.component.input.type_text("7");
    assert_eq!(field(&mut layers, label), replaced, "typing replaces the selected code");
    let words = layers.component.input.painted_words();
    assert!(!words.iter().any(|words| words.contains("did not")), "{words:?}");

    layers.component.input.shortcut("escape");
    settle(&mut layers, &settling);
    let words = layers.component.input.painted_words();
    assert!(!words.contains(&"Pair with Kitchen".to_owned()), "{words:?}");
    layers.close();
}

/// Draw what the window has and hand on what the cast service owes.
fn settle(layers: &mut LayerWindow<Pairing>, settling: &Settling) {
    layers.component.app.settle().unwrap();
    settling.wait(&layers.component.app.cx, |_| 0).unwrap();
    layers.component.app.settle().unwrap();
}

/// What the field named `label` reads.
fn field(layers: &mut LayerWindow<Pairing>, label: &str) -> String {
    layers.component.input.activate_accessibility();
    layers.component.app.settle().unwrap();
    let tree = layers.component.input.tree();
    let mut fields = tree["nodes"]
        .as_object()
        .expect("GPUI reports nodes")
        .values()
        .filter(|node| node["aria"]["label"] == label && node["aria"]["value"].is_string());
    let value = fields.next().expect("the sheet has the field")["aria"]["value"].clone();
    assert!(fields.next().is_none(), "the sheet has one field");
    value.as_str().expect("the field has a value").to_owned()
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
