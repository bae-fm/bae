use std::{fmt::Display, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    diagnostics::report_bug,
    strings::Strings,
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeError, BugReporter,
};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, GpuiButton, GpuiErrorLine, PresentationId,
    Presentations, SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use bae_gpui_services::{
    qr_code_decoder::qr_payload,
    scanner_camera::{CameraFailure, CameraFrames, ScannerCamera},
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    SharedString, StyleRefinement, Styled, Task, WeakEntity, Window,
};

use crate::{gpui_qr_scanner::HEIGHT, GpuiQrScanner, QrScannerState};

/// Takes a code the camera read. An error keeps the scanner open and says why.
pub type AcceptCode = Rc<dyn Fn(String, &mut Window, &mut App) -> Result<(), BridgeError>>;

/// What a presented scanner reads with and where its code goes.
pub struct ScanCode {
    pub camera: ScannerCamera,
    pub accept: AcceptCode,
    /// Continues with a typed or pasted code, which the scanner offers when the
    /// camera fails.
    pub enter_code: WindowAction,
    /// Takes a failure to read a picture, which is a bug.
    pub bug_reporter: Arc<dyn BugReporter>,
}

/// The sheet that reads a code with the camera, over a screen whose code field
/// stays the way in when the camera fails.
pub struct GpuiWelcomeAddCodeScanning {
    scanner: Entity<GpuiQrScanner>,
    accept: AcceptCode,
    enter_code: WindowAction,
    bug_reporter: Arc<dyn BugReporter>,
    /// The camera's pictures and their reading. Dropping them stops the camera.
    reading: Option<[Task<()>; 2]>,
    /// The code that did not read, which the camera goes on showing.
    rejected: Option<String>,
    /// What the sheet says went wrong, under the picture.
    error_line: Option<SharedString>,
    stack: WeakEntity<Presentations>,
    presentation: Option<PresentationId>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    cancel: FocusHandle,
    enter: FocusHandle,
}

impl GpuiWelcomeAddCodeScanning {
    /// Open the camera and the sheet over `stack`'s window. The sheet closes on
    /// Cancel, Escape or an accepted code.
    pub fn open(
        scan: ScanCode,
        stack: &Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let frames = (scan.camera)();
        let scanner = cx.new(|cx| {
            GpuiQrScanner::new(QrScannerState::Starting, theme.clone(), strings.clone(), window, cx)
        });
        let sheet = cx.new(|cx| Self {
            scanner,
            accept: scan.accept,
            enter_code: scan.enter_code,
            bug_reporter: scan.bug_reporter,
            reading: Some(Self::read(frames, window, cx)),
            rejected: None,
            error_line: None,
            stack: stack.downgrade(),
            presentation: None,
            theme,
            strings,
            cancel: cx.focus_handle().tab_stop(true),
            enter: cx.focus_handle().tab_stop(true),
        });
        let focus = sheet.read(cx).cancel.clone();
        let weak = sheet.downgrade();
        let cancel: WindowAction = Rc::new(move |window, cx| {
            // A released sheet has closed already.
            drop(weak.update(cx, |sheet, cx| sheet.close(window, cx)));
        });
        let shown = sheet.clone();
        let close = cancel.clone();
        let face: SheetFace =
            Rc::new(move |covered, _, cx| shown.read(cx).face(&shown, &close, covered, cx));
        let presentation = stack.update(cx, |stack, cx| {
            let request = SheetRequest { face, focus, cancel: Some(cancel), scrim: true };
            stack.open_sheet(request, window, cx)
        });
        sheet.update(cx, |sheet, _| sheet.presentation = Some(presentation));
    }

    /// Show each picture the camera sends, and read the newest one whenever the
    /// last has been read.
    fn read(frames: CameraFrames, window: &mut Window, cx: &mut Context<Self>) -> [Task<()>; 2] {
        let (unread, pictures) = async_channel::bounded(1);
        let showing = cx.spawn_in(window, async move |sheet, cx| loop {
            let state = match frames.recv().await {
                Ok(Ok(frame)) => QrScannerState::Camera(frame),
                Ok(Err(failure)) => QrScannerState::Failed(failure),
                // The camera ended with no word of why.
                Err(_) => QrScannerState::Failed(CameraFailure::Unavailable),
            };
            let frame = match &state {
                QrScannerState::Camera(frame) => Some(frame.clone()),
                QrScannerState::Starting | QrScannerState::Failed(_) => None,
            };
            let shown = sheet.update_in(cx, |sheet, window, cx| {
                let failed = matches!(state, QrScannerState::Failed(_));
                sheet.scanner.update(cx, |scanner, cx| scanner.show(state, window, cx));
                if failed {
                    // The sheet gains Enter code.
                    cx.notify();
                }
            });
            let Some(frame) = frame.filter(|_| shown.is_ok()) else { return };
            if unread.force_send(frame).is_err() {
                return;
            }
        });
        let reading = cx.spawn_in(window, async move |sheet, cx| {
            let mut reported = false;
            while let Ok(frame) = pictures.recv().await {
                let code = cx.background_spawn(async move { qr_payload(&frame) }).await;
                match code {
                    Ok(Some(code)) => {
                        let read = sheet
                            .update_in(cx, |sheet, window, cx| sheet.code_read(code, window, cx));
                        if read.is_err() {
                            return;
                        }
                    }
                    Ok(None) => {}
                    // One report says it for the pictures that follow.
                    Err(error) if !reported => {
                        reported = true;
                        let told =
                            sheet.update(cx, |sheet, cx| sheet.picture_unreadable(error, cx));
                        if told.is_err() {
                            return;
                        }
                    }
                    Err(_) => {}
                }
            }
        });
        [showing, reading]
    }

    fn code_read(&mut self, code: String, window: &mut Window, cx: &mut Context<Self>) {
        let closed = self.reading.is_none();
        if closed || self.rejected.as_ref() == Some(&code) {
            return;
        }
        match (self.accept)(code.clone(), window, cx) {
            Ok(()) => self.close(window, cx),
            Err(error) => {
                self.rejected = Some(code);
                self.say(&error, cx);
            }
        }
    }

    /// The decoder failed on a picture, though each picture either reads or
    /// shows no code.
    fn picture_unreadable(&mut self, error: impl Display, cx: &mut Context<Self>) {
        let detail = error.to_string();
        report_bug(
            self.bug_reporter.as_ref(),
            "Read a camera picture for a code",
            &detail,
            &detail,
        );
        self.say(&BridgeError::internal(detail), cx);
    }

    /// Say under the picture what went wrong.
    fn say(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        self.error_line = error.display_error(strings).map(|error| error.line.into());
        cx.notify();
    }

    /// Stop the camera and close the sheet.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reading = None;
        if let (Some(stack), Some(presentation)) = (self.stack.upgrade(), self.presentation) {
            stack.update(cx, |stack, cx| stack.withdraw(presentation, window, cx));
        }
    }

    fn face(
        &self,
        sheet: &Entity<Self>,
        close: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let close = close.clone();
        let cancel = GpuiButton::default().element(
            Control::new(
                "qr-scanner-cancel",
                text!(strings, Localizable, "Cancel").into_owned(),
                &self.cancel,
            ),
            theme,
            ButtonAction::Press,
            move |window, cx| close(window, cx),
            cx,
        );
        let failed = matches!(self.scanner.read(cx).state(), QrScannerState::Failed(_));
        let enter = failed.then(|| {
            let sheet = sheet.downgrade();
            let enter_code = self.enter_code.clone();
            GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
                Control::new(
                    "qr-scanner-enter-code",
                    text!(strings, Localizable, "Enter code").into_owned(),
                    &self.enter,
                ),
                theme,
                ButtonAction::Default,
                move |window, cx| {
                    let closed = sheet.update(cx, |sheet, cx| sheet.close(window, cx));
                    if closed.is_ok() {
                        enter_code(window, cx);
                    }
                },
                cx,
            )
        });
        GpuiSheet {
            width: px(400.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: text!(strings, Localizable, "Scan a code").into_owned().into(),
                message: None,
            })),
            content: div()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED)
                .child(self.scanner.clone().cached(StyleRefinement::default().w_full().h(HEIGHT)))
                .children(
                    self.error_line
                        .clone()
                        .map(|line| GpuiErrorLine::element("qr-scanner-error", line, theme, cx)),
                )
                .into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: Vec::new(),
                    trailing: std::iter::once(cancel).chain(enter).collect(),
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}
