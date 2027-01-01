use std::{any::type_name, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    code_as_entered, code_in_groups,
    diagnostics::BugReports,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCloudProvider, BridgeCodeInfo, BridgeCodeMetadata, BridgeCodeS3Key, BridgeError,
    BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{BootstrapCodeForm, CodeTarget, LibraryBootstrap};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, focus, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind,
    ButtonSize, ButtonTone, GpuiButton, Presentations,
};
use bae_gpui_fake_core::{code_picture, FakeBridgeHost, FakeScannerCamera};
use bae_gpui_services::scanner_camera::{CameraFailure, CameraFrame};
use bae_gpui_settings_window::{GpuiQrScanner, GpuiWelcomeAddCodeScanning, ScanCode};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, TestAppContext, Window,
};
use image::{imageops, Rgb, RgbImage};

use crate::test_strings::{english, strings_in};

const CODE: &str = "CVR1-RESTORECODE";
const NOT_A_CODE: &str = "https://example.invalid/not-a-code";

/// The screen that presents the scanner, whose button opens it.
struct Screen {
    camera: FakeScannerCamera,
    form: Entity<BootstrapCodeForm<FakeBridgeHost>>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    scan: FocusHandle,
    entered: usize,
}

impl Screen {
    fn open_scanner(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.form.clone();
        let screen = cx.weak_entity();
        let scan = ScanCode {
            camera: self.camera.source(),
            accept: Rc::new(move |code, _, cx| {
                form.update(cx, |form, cx| {
                    if form.accept_scan(code, cx) {
                        Ok(())
                    } else {
                        Err(form.error().expect("a refused code says why").clone())
                    }
                })
            }),
            enter_code: Rc::new(move |_, cx| {
                screen.update(cx, |screen, _| screen.entered += 1).unwrap();
            }),
            dismiss: Rc::new(|_, _| {}),
            bug_reporter: BugReports::new(Arc::new(RecordingBugReporter::default())),
        };
        let strings = strings_in("en-US").into_entity(cx);
        let theme = self.theme.clone();
        GpuiWelcomeAddCodeScanning::open(scan, &self.stack, theme, strings, window, cx);
    }
}

impl Render for Screen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let screen = cx.weak_entity();
        div().size_full().flex().items_start().child(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("scan-code", "Scan code", &self.scan),
                    self.theme.read(cx).theme(),
                    ButtonAction::Press,
                    move |window, cx| {
                        screen.update(cx, |screen, cx| screen.open_scanner(window, cx)).unwrap();
                    },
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

struct Scanner {
    camera: FakeScannerCamera,
    host: Arc<FakeBridgeHost>,
    screen: Entity<Screen>,
    window: HarnessWindow,
    settling: Settling,
    unanswered: UnansweredCount,
    work: ViewWorkCounter,
}

impl Scanner {
    /// A screen whose code form reads `CODE` as a restore code.
    async fn show(cx: &mut TestAppContext) -> Self {
        let host = Arc::new(FakeBridgeHost::empty_device());
        host.bootstrap.code(CODE.into(), Ok(restore_code()));
        let camera = FakeScannerCamera::default();
        let unanswered = UnansweredCount::default();
        let (settling, work) = cx.update(|cx| {
            cx.set_reduce_motion(true);
            focus::bind_keys(cx);
            (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx))
        });
        let bootstrap = cx.new(|_| LibraryBootstrap::default());
        let form = cx.new(|cx| {
            BootstrapCodeForm::new(
                host.clone(),
                bootstrap,
                CodeTarget::Add,
                "Test computer".into(),
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                unanswered.clone(),
                |error| panic!("{error}"),
                cx,
            )
        });
        let opened = camera.clone();
        let opening = cx.update(|cx| {
            cx.open_window(Default::default(), move |window, cx| {
                let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                let theme = GpuiWindowTheme::fixed(theme, cx);
                cx.new(|cx| {
                    let root = cx.focus_handle();
                    let strings = strings_in("en-US").into_entity(cx);
                    let stack = cx.new(|cx| {
                        Presentations::new(root.clone(), theme.clone(), strings, true, window, cx)
                    });
                    let scan = cx.focus_handle().tab_stop(true);
                    window.focus(&scan, cx);
                    let screen = cx.new(|_| Screen {
                        camera: opened,
                        form,
                        stack: stack.clone(),
                        theme,
                        scan,
                        entered: 0,
                    });
                    Root { root, screen, stack }
                })
            })
        });
        let handle = opening.await.unwrap();
        let screen = cx.read(|cx| handle.read(cx).unwrap().screen.clone());
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.set_viewport();
        window.visual.update(|window, _| window.activate_window());
        let scanner = Self { camera, host, screen, window, settling, unanswered, work };
        scanner.settle(cx);
        scanner.work.take();
        scanner
    }

    fn settle(&self, cx: &TestAppContext) {
        let unanswered = &self.unanswered;
        self.settling.wait(cx, |_| unanswered.value()).unwrap();
    }

    /// Settle, and hold the work since the last check to `budget`.
    fn check(&self, cx: &TestAppContext, budget: WorkBudget) {
        self.settle(cx);
        budget.check(&self.work.take()).unwrap();
    }

    fn open_scanner(&mut self, cx: &TestAppContext) {
        self.window.click("scan-code");
        self.check(cx, WorkBudget::discrete("Open the scanner"));
        assert!(self.is_open());
    }

    fn send(&self, cx: &TestAppContext, opening: usize, picture: RgbImage) {
        assert!(self.camera.send(opening, Ok(CameraFrame::new(picture))));
        self.settle(cx);
    }

    fn fail(&self, cx: &TestAppContext, failure: CameraFailure) {
        assert!(self.camera.send(0, Err(failure)));
        self.check(
            cx,
            WorkBudget::discrete("Say why the camera shows nothing")
                .allow_draws(1, "The sheet shows the failure"),
        );
    }

    fn is_open(&mut self) -> bool {
        self.window.visual.debug_bounds("sheet").is_some()
    }

    fn scan_button_is_focused(&mut self, cx: &TestAppContext) -> bool {
        let focus = cx.read(|cx| self.screen.read(cx).scan.clone());
        self.window.visual.update(|window, _| focus.is_focused(window))
    }

    fn entered(&self, cx: &TestAppContext) -> usize {
        cx.read(|cx| self.screen.read(cx).entered)
    }

    fn decodes(&self) -> usize {
        self.host.line.call_count("decode_code_info")
    }

    /// The accepted code started its restore once, and the scanner is gone.
    fn accepted_once(&mut self, cx: &TestAppContext) {
        assert!(!self.is_open());
        assert_eq!(self.camera.running(), 0);
        assert_eq!(self.host.bootstrap.submitted_codes(), [CODE]);
        assert!(self.scan_button_is_focused(cx));
    }

    fn finish(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}

fn restore_code() -> BridgeCodeInfo {
    BridgeCodeInfo::Restore {
        metadata: BridgeCodeMetadata {
            library_id: "library-1".into(),
            member_id: "member-1".into(),
            provider: BridgeCloudProvider::S3,
            location: Some(BridgeStorageLocation::S3 {
                bucket: "music-library".into(),
                region: "us-east-1".into(),
                endpoint: None,
                profile: None,
            }),
            oauth_access: None,
            s3_key: BridgeCodeS3Key::Held,
        },
    }
}

fn blank_picture() -> RgbImage {
    RgbImage::from_pixel(64, 64, Rgb([0, 0, 0]))
}

#[gpui::test]
async fn camera_stops_after_accepted_code(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.host.bootstrap.answer(Err(BridgeError::Cancelled));
    scanner.open_scanner(cx);
    assert_eq!(scanner.camera.openings(), 1);

    // The camera goes on showing the code before the scanner reads it.
    for _ in 0..3 {
        assert!(scanner.camera.send(0, Ok(CameraFrame::new(code_picture(CODE)))));
    }
    scanner.check(
        cx,
        WorkBudget::discrete("Accept a scanned code")
            .allow_draws(2, "The picture shows, then the sheet closes"),
    );

    scanner.accepted_once(cx);
    assert!(!scanner.camera.send(0, Ok(CameraFrame::new(code_picture(CODE)))));
    assert_eq!(scanner.decodes(), 1);
    scanner.finish();
}

#[gpui::test]
async fn a_turned_code_reads(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.host.bootstrap.answer(Err(BridgeError::Cancelled));
    scanner.open_scanner(cx);

    scanner.send(cx, 0, imageops::rotate90(&code_picture(CODE)));

    scanner.accepted_once(cx);
    scanner.finish();
}

#[gpui::test]
async fn a_refused_code_says_why_and_the_camera_reads_on(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.host.bootstrap.answer(Err(BridgeError::Cancelled));
    scanner.open_scanner(cx);
    scanner.window.activate_accessibility();
    scanner.check(
        cx,
        WorkBudget::discrete("Activate the accessibility tree")
            .allow_draws(1, "GPUI draws its active accessibility tree"),
    );
    let refused = BridgeError::config("The fixture cannot read the code");
    let why = refused.display_error(&english()).unwrap().line;
    // The field takes a scanned code in groups, and the form decodes what the groups say.
    let scanned = code_as_entered(code_in_groups(NOT_A_CODE.into()));
    scanner.host.bootstrap.code(scanned, Err(refused));

    assert!(scanner.camera.send(0, Ok(CameraFrame::new(code_picture(NOT_A_CODE)))));
    scanner.check(
        cx,
        WorkBudget::discrete("Refuse a scanned code")
            .allow_draws(2, "The picture shows, then the line says why")
            .allow_renders(type_name::<GpuiQrScanner>(), 2, "The picture shows, then moves up")
            .allow_renders(type_name::<Screen>(), 0, "The refusal is the sheet's"),
    );

    assert!(scanner.is_open());
    assert_eq!(scanner.camera.running(), 1);
    let tree = scanner.window.tree();
    assert!(
        tree["nodes"].as_object().unwrap().values().any(|node| node["aria"]["value"] == why),
        "{tree}"
    );
    scanner.work.take();
    assert!(scanner.camera.send(0, Ok(CameraFrame::new(code_picture(NOT_A_CODE)))));
    scanner.check(
        cx,
        WorkBudget::discrete("Show the refused code again")
            .allow_draws(1, "The newest picture shows")
            .allow_renders(type_name::<Screen>(), 0, "The pictures are not the screen's"),
    );
    assert_eq!(scanner.decodes(), 1);

    scanner.send(cx, 0, code_picture(CODE));
    scanner.accepted_once(cx);
    scanner.finish();
}

#[gpui::test]
async fn access_off_offers_the_code_field(cx: &mut TestAppContext) {
    offers_the_code_field(cx, CameraFailure::AccessOff).await;
}

#[gpui::test]
async fn no_camera_offers_the_code_field(cx: &mut TestAppContext) {
    offers_the_code_field(cx, CameraFailure::Unavailable).await;
}

#[gpui::test]
async fn no_media_foundation_names_the_pack_to_add(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.open_scanner(cx);

    scanner.fail(cx, CameraFailure::NoMediaFoundation);

    let line = "The camera needs Windows’ Media Feature Pack. \
                Add it in Windows Settings under Optional features.";
    let words = scanner.window.painted_words();
    assert!(words.iter().any(|painted| painted == line), "{words:?}");
    assert!(scanner.window.visual.debug_bounds("qr-scanner-enter-code").is_some());
    scanner.finish();
}

async fn offers_the_code_field(cx: &mut TestAppContext, failure: CameraFailure) {
    let mut scanner = Scanner::show(cx).await;
    scanner.open_scanner(cx);
    assert!(scanner.window.visual.debug_bounds("qr-scanner-enter-code").is_none());

    scanner.fail(cx, failure);
    scanner.window.click("qr-scanner-enter-code");
    scanner.check(cx, WorkBudget::discrete("Continue by typing the code"));

    assert!(!scanner.is_open());
    assert_eq!(scanner.entered(cx), 1);
    assert_eq!(scanner.camera.openings(), 1);
    assert_eq!(scanner.camera.running(), 0);
    scanner.finish();
}

#[gpui::test]
async fn a_cancelled_scan_ignores_its_camera(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.host.bootstrap.answer(Err(BridgeError::Cancelled));
    scanner.open_scanner(cx);

    // The sheet closes while the camera is still opening.
    scanner.window.shortcut("escape");
    scanner.check(cx, WorkBudget::discrete("Close the scanner with Escape"));
    assert!(!scanner.is_open());
    assert_eq!(scanner.camera.running(), 0);
    assert!(scanner.scan_button_is_focused(cx));

    // The first camera answers after the second one opened.
    scanner.open_scanner(cx);
    assert!(!scanner.camera.send(0, Ok(CameraFrame::new(code_picture(CODE)))));
    scanner.check(
        cx,
        WorkBudget::discrete("A stopped camera answers").allow_draws(0, "Nothing shows it"),
    );
    assert!(scanner.host.bootstrap.submitted_codes().is_empty());

    scanner.send(cx, 1, blank_picture());
    scanner.work.take();
    scanner.window.click("qr-scanner-cancel");
    scanner.check(cx, WorkBudget::discrete("Close the scanner with Cancel"));
    assert!(!scanner.is_open());
    assert_eq!(scanner.camera.openings(), 2);
    assert_eq!(scanner.camera.running(), 0);
    assert!(scanner.scan_button_is_focused(cx));
    assert_eq!(scanner.decodes(), 0);
    scanner.finish();
}

#[gpui::test]
async fn closing_the_window_stops_the_camera(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.open_scanner(cx);
    let camera = scanner.camera.clone();

    scanner.finish();
    // An update releases the window's entities.
    cx.update(|_| {});
    cx.run_until_parked();

    assert_eq!(camera.running(), 0);
}

#[gpui::test]
async fn a_burst_of_pictures_draws_the_newest_once(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.open_scanner(cx);

    for _ in 0..3 {
        assert!(scanner.camera.send(0, Ok(CameraFrame::new(blank_picture()))));
    }
    scanner.check(
        cx,
        WorkBudget::discrete("Show a burst of pictures")
            .allow_draws(1, "The newest picture shows")
            .allow_renders(type_name::<GpuiQrScanner>(), 1, "The newest picture shows")
            .allow_renders(type_name::<Screen>(), 0, "The pictures are not the screen's"),
    );
    scanner.finish();
}

#[gpui::test]
async fn the_sheet_names_its_parts_and_keeps_the_keys(cx: &mut TestAppContext) {
    let mut scanner = Scanner::show(cx).await;
    scanner.open_scanner(cx);
    scanner.send(cx, 0, blank_picture());
    scanner.work.take();
    scanner.window.activate_accessibility();
    scanner.check(
        cx,
        WorkBudget::discrete("Activate the accessibility tree")
            .allow_draws(1, "GPUI draws its active accessibility tree"),
    );
    let named = |scanner: &mut Scanner, role: &str, label: &str| {
        let tree = scanner.window.tree();
        tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .any(|node| node["aria"]["role"] == role && node["aria"]["label"] == label)
    };
    assert!(named(&mut scanner, "Dialog", "Scan a code"));
    assert!(named(&mut scanner, "Image", "Camera"));
    assert!(named(&mut scanner, "Button", "Cancel"));
    assert!(!named(&mut scanner, "DefaultButton", "Enter code"));

    scanner.fail(cx, CameraFailure::Unavailable);
    assert!(named(&mut scanner, "DefaultButton", "Enter code"));
    assert!(!named(&mut scanner, "Image", "Camera"));

    // Tab goes from Cancel to Enter code, and Return presses it.
    scanner.window.shortcut("tab");
    scanner.window.shortcut("enter");
    scanner.settle(cx);
    assert_eq!(scanner.entered(cx), 1);
    scanner.finish();
}
