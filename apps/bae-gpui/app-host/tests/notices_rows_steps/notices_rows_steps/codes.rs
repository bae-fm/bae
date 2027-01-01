use std::{cell::RefCell, rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::AppBug, theme::GpuiWindowTheme, BridgeRestoreCodeShare, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::RestoreCodeReveal;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiQrCode, PageSegment, PageShape, PageWords,
    RestoreCodePage,
};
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
fn no_bugs() -> Rc<dyn Fn(AppBug)> {
    Rc::new(|bug| panic!("{bug}"))
}

/// Longer than the largest QR code holds.
fn too_long() -> String {
    "a".repeat(4_000)
}

/// The x where each outline starts, which the words and their style alone decide.
fn starts_across(shape: &PageShape) -> Vec<f32> {
    let starts = shape.segments.iter().filter_map(|segment| match *segment {
        PageSegment::Move(to) => Some(to.x),
        PageSegment::Line(_) | PageSegment::Curve(..) | PageSegment::Close => None,
    });
    starts.collect()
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

// As long as a real code, far wider than the column.
const CODE: &str = "CVR1 UJZD EGXD NCF3 2EPF DZDO CIS2 JHTL GMXG EDN7 3U55 XTPL PFT7 V4SE \
                    H2KV J72C EUVW 75EF R6ED T4SY WB5W 3DHO";

/// Settings' restore code, open and settled over a fake core that made `CODE`.
struct RestoreCode {
    app: FakeApp,
    window: HarnessWindow,
    core: OwedAnswers,
    counter: ViewWorkCounter,
    /// The codes Print asked to print.
    printed: Rc<RefCell<Vec<String>>>,
}

impl RestoreCode {
    async fn open() -> Self {
        Self::open_at(None).await
    }

    /// [`Self::open`], for a library stored at `location`.
    async fn open_at(location: Option<BridgeStorageLocation>) -> Self {
        let groups: Vec<String> = CODE.split(' ').map(Into::into).collect();
        let mut masked_groups = vec!["••••".to_owned(); groups.len()];
        masked_groups[0].clone_from(&groups[0]);
        masked_groups[1].clone_from(&groups[1]);
        masked_groups[groups.len() - 1].clone_from(&groups[groups.len() - 1]);
        let host = FakeBridgeHost::empty_device();
        let core = host.line.clone();
        let app = FakeApp::open(host).await;
        let share =
            BridgeRestoreCodeShare { code: CODE.into(), masked_groups, qr_text: CODE.into() };
        let calls = Arc::new(FakeRestoreCode::new(core.clone(), Ok(share)));
        let reveal = app.cx.update(|cx| cx.new(|_| RestoreCodeReveal::default()));
        let strings = english();
        let shown = reveal.clone();
        let printed = Rc::new(RefCell::new(Vec::new()));
        let taken = printed.clone();
        let view = app.cx.update(|cx| {
            let strings = strings.into_entity(cx);
            let theme = GpuiWindowTheme::fixed(theme(), cx);
            cx.new(|cx| {
                let print = move |code: &str, _: &mut gpui::Window, _: &mut gpui::App| {
                    taken.borrow_mut().push(code.to_owned());
                };
                let mut code = GpuiRestoreCode::new(shown, strings, theme, print, |_, _, _| (), cx);
                code.location = location;
                code
            })
        });
        let counter = app.cx.update(ViewWorkCounter::install);
        let window = stage(&app, move |_, _| {
            // A row gives the code its own width unless the code refuses it.
            let column = div().w(px(600.)).flex().items_center();
            column.child(view.clone()).into_any_element()
        })
        .await;
        app.cx.update(|cx| {
            reveal.update(cx, |reveal, cx| reveal.open(calls, &UnansweredCount::default(), cx));
        });
        app.settle().unwrap();
        Self { app, window, core, counter, printed }
    }

    /// Presses one of the view's buttons, which asks core for nothing, within
    /// the budget of one press.
    fn press(&mut self, button: &'static str, press: &'static str) {
        let calls = self.core.calls().len();
        self.counter.take();
        self.window.click(button);
        self.app.cx.run_until_parked();
        WorkBudget::discrete(press).check(&self.counter.take()).unwrap();
        assert_eq!(self.core.calls().len(), calls, "{press} calls core");
    }

    /// What the window reads out.
    fn read_out(&mut self) -> String {
        self.window.activate_accessibility();
        self.app.cx.run_until_parked();
        self.window.tree().to_string()
    }

    /// The code is partly hidden, and no group of it is read out.
    fn assert_masked(&mut self) {
        assert!(self.window.visual.debug_bounds("restore-code").is_none(), "the code shows");
        let tree = self.read_out();
        assert!(tree.contains("Restore code, partly hidden"));
        for group in ["CVR1", "UJZD", "3DHO"] {
            assert!(!tree.contains(group), "the tree states {group}");
        }
    }

    fn finish(self) {
        close(self.window);
        self.app.finish();
    }
}

#[gpui::test]
async fn masked_code_copies_whole_without_being_read_out(_cx: &mut TestAppContext) {
    let mut code = RestoreCode::open().await;
    let generate = RecordedCall::new("generate_restore_code", "");
    assert_eq!(code.core.calls().into_iter().filter(|call| *call == generate).count(), 1);
    let copy = code.window.visual.debug_bounds("restore-code-copy").expect("the code has its Copy");
    assert!(copy.right() <= px(600.), "Copy stays in the column");

    code.window.visual.write_to_clipboard(ClipboardItem::new_string("Before".into()));
    code.press("restore-code-copy", "Copy the restore code");
    assert_eq!(code.window.visual.read_from_clipboard().unwrap().text().as_deref(), Some(CODE));
    code.assert_masked();
    assert!(code.read_out().contains("Copied"));
    code.finish();
}

/// The notes of the code at `computer`, which keeps the library, contain `said`.
async fn a_kept_librarys_code_says(computer: Option<&str>, said: &str) {
    let computer = computer.map(Into::into);
    let location = BridgeStorageLocation::OwnComputer { computer };
    let mut code = RestoreCode::open_at(Some(location)).await;
    let words = code.window.painted_words().join(" ").replace('\u{a0}', " ");
    assert!(words.contains(said), "{words}");
    code.finish();
}

mod a_kept_librarys_code_says_what_it_cannot_do {
    use super::*;

    #[gpui::test]
    async fn on_this_computer(_cx: &mut TestAppContext) {
        let said = "It adds a new device while this computer keeps this library. It cannot bring \
                    the library back if you lose this computer.";
        a_kept_librarys_code_says(None, said).await;
    }

    #[gpui::test]
    async fn on_another_computer(_cx: &mut TestAppContext) {
        let said = "It adds a new device while Ana’s Mac keeps this library. It cannot bring the \
                    library back if you lose Ana’s Mac.";
        a_kept_librarys_code_says(Some("Ana’s Mac"), said).await;
    }
}

#[gpui::test]
async fn show_reveals_the_restore_code(_cx: &mut TestAppContext) {
    let mut code = RestoreCode::open().await;
    code.press("restore-code-show", "Show the restore code");
    assert!(code.window.visual.debug_bounds("restore-code").is_some(), "the code shows");
    let tree = code.read_out();
    assert!(tree.contains(CODE), "the shown code is read out");
    assert!(tree.contains("Hide"));
    code.finish();
}

#[gpui::test]
async fn hide_covers_the_restore_code_again(_cx: &mut TestAppContext) {
    let mut code = RestoreCode::open().await;
    code.press("restore-code-show", "Show the restore code");
    code.press("restore-code-show", "Hide the restore code");
    code.assert_masked();
    code.finish();
}

#[gpui::test]
async fn print_hands_over_the_whole_restore_code_once(_cx: &mut TestAppContext) {
    let mut code = RestoreCode::open().await;
    code.press("restore-code-print", "Print the restore code");
    assert_eq!(*code.printed.borrow(), [CODE]);
    code.assert_masked();
    code.finish();
}

#[gpui::test]
async fn scan_code_shows_the_notice(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let reported = Rc::new(RefCell::new(Vec::new()));
    let strings = english();
    let bugs = reported.clone();
    let mut window = stage(&app, move |window, cx| {
        let bugs = bugs.clone();
        GpuiScanCode {
            instruction: "Scan the QR code on their device.".into(),
            qr: too_long().into(),
            code: "PAIR-1234".into(),
            share: None,
            report_bug: Rc::new(move |bug| bugs.borrow_mut().push(bug.to_string())),
        }
        .element(theme(), &strings, window, cx)
    })
    .await;

    let words = window.painted_words().join(" ").replace('\u{a0}', " ");
    let said = "bae could not draw the QR code. You can still copy the code.";
    assert!(words.contains(said), "{words}");
    assert!(words.contains("Copy code"), "{words}");
    assert!(window.visual.debug_bounds("qr-code").is_none());
    assert!(window.visual.debug_bounds("scan-code-copy").is_some());
    assert_eq!(reported.borrow().len(), 1);
    close(window);
    app.finish();
}

#[test]
fn restore_code_page_shows_the_line() {
    let strings = english();
    let location = BridgeStorageLocation::OwnComputer { computer: Some("Ana’s Mac".into()) };
    let words = || PageWords::new("CVR1 UJZD", &location, SystemTime::UNIX_EPOCH, None, &strings);
    let too_long = PageWords { code: too_long(), ..words() };
    let said = PageWords {
        advice: "bae could not draw the QR code. You can still type the code.".into(),
        ..words()
    };

    let page = RestoreCodePage::new(&too_long, &strings).expect("every glyph has an outline");

    assert!(page.qr.is_err());
    // The page's words are outlines, so the line is compared with the same words set in the
    // same style.
    let said = RestoreCodePage::new(&said, &strings).expect("every glyph has an outline");
    let line = starts_across(said.texts.last().expect("the page has advice"));
    assert!(page.texts.iter().any(|part| starts_across(part) == line));
}
