use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeRestoreCodeShare};
use bae_gpui_bae_kit_services::RestoreCodeReveal;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiQrCode};
use bae_gpui_components::{GpuiRestoreCode, GpuiScanCode};
use bae_gpui_fake_core::{FakeBridgeHost, FakeRestoreCode, OwedAnswers, RecordedCall};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, ClipboardItem, IntoElement, ParentElement, Styled, TestAppContext,
};
use qrcode::{Color, EcLevel, QrCode};

use super::{close, english, stage, theme};
use crate::FakeApp;

type Share = Rc<dyn Fn(&str, &mut gpui::Window, &mut gpui::App)>;

/// The margin around a QR symbol, in modules.
const QUIET_ZONE: usize = 4;

/// A bug sink for a drawing that reports none.
fn no_bugs() -> Rc<dyn Fn(&str)> {
    Rc::new(|bug| panic!("{bug}"))
}

/// The shape of a restore code with an S3 key inside: base32 after its
/// prefix, 497 bytes in all, which takes 65 modules a side.
fn code_with_key() -> String {
    let base32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".repeat(16);
    format!("CVR1-{}", &base32[..492])
}

/// The width of one QR code of `payload`.
async fn drawn_width(app: &FakeApp, payload: String) -> f32 {
    let strings = english();
    let mut window = stage(app, move |window, cx| {
        div()
            .flex()
            .child(GpuiQrCode { payload: payload.clone().into(), report_bug: no_bugs() }.element(
                theme(),
                &strings,
                window,
                cx,
            ))
            .into_any_element()
    })
    .await;
    let width = window.visual.debug_bounds("qr-code").unwrap().size.width.as_f32();
    close(window);
    width
}

#[gpui::test]
async fn key_carrying_code_is_at_least_the_documented_size(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    assert!(drawn_width(&app, code_with_key()).await >= 250.);
    app.finish();
}

#[gpui::test]
async fn short_code_stays_small(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let short = drawn_width(&app, "PAIR-1234-5678".into()).await;
    assert!(short < drawn_width(&app, code_with_key()).await);
    assert!(short < 120.);
    app.finish();
}

#[gpui::test]
async fn module_side_holds(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    // 65 modules and a quiet zone of four on each side, at 360 points for 105.
    let width = drawn_width(&app, code_with_key()).await;
    assert!((width - 73. * 360. / 105.).abs() < 1., "{width}");
    app.finish();
}

/// The modules of the QR code from the squares the window painted, row by
/// row.
fn drawn_modules(window: &mut HarnessWindow) -> Vec<Color> {
    let bounds = window.visual.debug_bounds("qr-code").unwrap();
    let black: gpui::Background = gpui::rgb(0x000000).into();
    window.visual.update(|window, _| {
        let scale = window.scale_factor();
        let side = bounds.size.width.as_f32() * scale;
        let squares = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background == black)
            .map(|quad| {
                let x = quad.bounds.origin.x.as_f32() - bounds.origin.x.as_f32() * scale;
                let y = quad.bounds.origin.y.as_f32() - bounds.origin.y.as_f32() * scale;
                (
                    x + quad.bounds.size.width.as_f32() / 2.,
                    y + quad.bounds.size.height.as_f32() / 2.,
                )
            })
            .collect::<Vec<_>>();
        let module = 360. / 105. * scale;
        let count = (side / module).round() as usize - 2 * QUIET_ZONE;
        let mut modules = vec![Color::Light; count * count];
        for (x, y) in squares {
            let column = (x / module) as usize - QUIET_ZONE;
            let row = (y / module) as usize - QUIET_ZONE;
            modules[row * count + column] = Color::Dark;
        }
        modules
    })
}

/// The modules the encoder makes of `payload`.
fn encoded(payload: &str) -> Vec<Color> {
    QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::L)
        .expect("a QR code holds the payload")
        .into_colors()
}

#[gpui::test]
async fn scanned_and_typed_codes_stay_apart(_cx: &mut TestAppContext) {
    const TYPED: &str = "4F7K-2M9Q";
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let scanned = format!("bae-pairing-{TYPED}-with-the-storage-key");
    let counter = app.cx.update(ViewWorkCounter::install);
    for shares in [true, false] {
        let shared = Rc::new(RefCell::new(Vec::new()));
        let strings = english();
        let qr = scanned.clone();
        let taken = shared.clone();
        let mut window = stage(&app, move |window, cx| {
            let taken = taken.clone();
            let share = shares.then(|| {
                let share: Share =
                    Rc::new(move |code, _, _| taken.borrow_mut().push(code.to_owned()));
                share
            });
            GpuiScanCode {
                instruction: "Scan the QR code on their device, or share the code.".into(),
                qr: qr.clone().into(),
                code: TYPED.into(),
                share,
                report_bug: no_bugs(),
            }
            .element(theme(), &strings, window, cx)
        })
        .await;
        window.scale(2.);
        app.cx.run_until_parked();

        let drawn = drawn_modules(&mut window);
        assert!(drawn == encoded(&scanned), "the QR code carries the scanned code");
        assert!(drawn != encoded(TYPED), "the QR code is not the typed code");
        counter.take();
        window.click("scan-code-copy");
        app.cx.run_until_parked();
        WorkBudget::discrete("Copy the scan code").check(&counter.take()).unwrap();
        assert_eq!(window.visual.read_from_clipboard().unwrap().text().as_deref(), Some(TYPED));
        assert_eq!(window.visual.debug_bounds("scan-code-share").is_some(), shares);
        if shares {
            counter.take();
            window.click("scan-code-share");
            app.cx.run_until_parked();
            WorkBudget::discrete("Share the scan code").check(&counter.take()).unwrap();
            assert_eq!(*shared.borrow(), [TYPED]);
        }
        window.activate_accessibility();
        app.cx.run_until_parked();
        assert!(!window.tree().to_string().contains(TYPED), "the tree states a code");
        close(window);
    }
    app.finish();
}

#[gpui::test]
async fn masked_code_copies_whole_without_being_read_out(_cx: &mut TestAppContext) {
    // As long as a real code, far wider than the column.
    const CODE: &str = "CVR1 UJZD EGXD NCF3 2EPF DZDO CIS2 JHTL GMXG EDN7 3U55 XTPL PFT7 V4SE \
                        H2KV J72C EUVW 75EF R6ED T4SY WB5W 3DHO";
    let groups: Vec<String> = CODE.split(' ').map(Into::into).collect();
    let mut masked_groups = vec!["••••".to_owned(); groups.len()];
    masked_groups[0].clone_from(&groups[0]);
    masked_groups[1].clone_from(&groups[1]);
    masked_groups[groups.len() - 1].clone_from(&groups[groups.len() - 1]);
    let host = FakeBridgeHost::empty_device();
    let line = host.line.clone();
    let app = FakeApp::open(host).await;
    let share = BridgeRestoreCodeShare { code: CODE.into(), masked_groups, qr_text: CODE.into() };
    let calls = Arc::new(FakeRestoreCode::new(line.clone(), Ok(share)));
    let reveal = app.cx.update(|cx| cx.new(|_| RestoreCodeReveal::default()));
    let strings = english();
    let shown = reveal.clone();
    let code = app.cx.update(|cx| {
        let strings = cx.new(|_| strings);
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        cx.new(|cx| GpuiRestoreCode::new(shown, strings, theme, |_, _, _| (), |_, _, _| (), cx))
    });
    let counter = app.cx.update(ViewWorkCounter::install);
    let mut window = stage(&app, move |_, _| {
        // A row gives the code its own width unless the code refuses it.
        let column = div().w(px(600.)).flex().items_center();
        column.child(code.clone()).into_any_element()
    })
    .await;
    app.cx.update(|cx| {
        reveal.update(cx, |reveal, cx| reveal.open(calls, &UnansweredCount::default(), cx));
    });
    app.settle().unwrap();
    let generate = RecordedCall::new("generate_restore_code", "");
    let generated =
        |line: &OwedAnswers| line.calls().into_iter().filter(|call| *call == generate).count();
    assert_eq!(generated(&line), 1);
    let copy = window.visual.debug_bounds("restore-code-copy").expect("the code has its Copy");
    assert!(copy.right() <= px(600.), "Copy stays in the column");

    window.visual.write_to_clipboard(ClipboardItem::new_string("Before".into()));
    counter.take();
    window.click("restore-code-copy");
    app.cx.run_until_parked();
    WorkBudget::discrete("Copy the restore code").check(&counter.take()).unwrap();
    assert_eq!(window.visual.read_from_clipboard().unwrap().text().as_deref(), Some(CODE));

    window.activate_accessibility();
    app.cx.run_until_parked();
    let tree = window.tree().to_string();
    assert!(tree.contains("Restore code, partly hidden"));
    assert!(tree.contains("Copied"));
    for group in ["CVR1", "UJZD", "3DHO"] {
        assert!(!tree.contains(group), "the tree states {group}");
    }
    close(window);
    app.finish();
}
