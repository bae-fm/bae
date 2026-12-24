use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::StorageAccountWords,
    strings::{DesktopTimeZone, LocalePreferences, MessageBugs, Strings},
    BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_views::{PagePoint, PageSegment, PageShape, RestoreCodePage};
use bae_gpui_services::{
    qr_code_decoder::qr_payload,
    restore_code_printing::{
        linux::restore_code_pdf, PrintSystem, RestoreCodePrintAnswer, RestoreCodePrintError,
        RestoreCodePrinting,
    },
    scanner_camera::CameraFrame,
};
use gpui::{AsyncWindowContext, TestAppContext};
use image::{Rgb, RgbImage};

/// A made-up restore code as long as a real one, in groups of four.
fn code() -> String {
    (0..120).map(|group| format!("{:04X}", group * 977)).collect::<Vec<_>>().join(" ")
}

fn location() -> BridgeStorageLocation {
    BridgeStorageLocation::S3 {
        bucket: "made-up-bucket".into(),
        region: "eu-central-1".into(),
        endpoint: None,
        profile: None,
    }
}

fn strings(language: &str) -> Strings {
    let preferences = LocalePreferences {
        languages: vec![language.into()],
        numbers: Some(language.into()),
        time: Some(language.into()),
        ..Default::default()
    };
    Strings::new(preferences.resolve(), MessageBugs::new(|error| panic!("{error}")))
}

/// The left and right edges of a shape's outlines.
fn sides(shape: &PageShape) -> (f32, f32) {
    points(shape)
        .fold((f32::MAX, f32::MIN), |(left, right), point| (left.min(point.x), right.max(point.x)))
}

fn points(shape: &PageShape) -> impl Iterator<Item = PagePoint> + '_ {
    shape.segments.iter().flat_map(|segment| match *segment {
        PageSegment::Move(to) | PageSegment::Line(to) => vec![to],
        PageSegment::Curve(first, second, to) => vec![first, second, to],
        PageSegment::Close => Vec::new(),
    })
}

/// The QR code and the paper around it as a camera sees them.
fn picture(qr: &PageShape) -> CameraFrame {
    const PIXELS: f32 = 2.;
    const PAPER: f32 = 16.;
    let (left, right) = sides(qr);
    let top = points(qr).fold(f32::MAX, |top, point| top.min(point.y));
    let side = ((right - left + 2. * PAPER) * PIXELS) as u32;
    let mut paper = RgbImage::from_pixel(side, side, Rgb([255; 3]));
    let pixel = |at: f32, start: f32| ((at - start + PAPER) * PIXELS).round() as u32;
    // Each module is a move to its top left corner, lines to the others and a close.
    for module in qr.segments.chunks(5) {
        let [PageSegment::Move(from), _, PageSegment::Line(to), ..] = module else {
            panic!("a module is a square");
        };
        for y in pixel(from.y, top)..pixel(to.y, top) {
            for x in pixel(from.x, left)..pixel(to.x, left) {
                paper.put_pixel(x, y, Rgb([0; 3]));
            }
        }
    }
    CameraFrame::new(paper)
}

/// The page of a made-up code in `language`, checked for what every language's page holds: the
/// five parts of its words inside the margins, a QR code of the code, and one sheet.
fn checked_page(language: &str, title: &str) -> RestoreCodePage {
    let code = code();
    // Noon on 3 March 2026.
    let printed = SystemTime::UNIX_EPOCH + Duration::from_secs(1_772_539_200);
    let strings = strings(language);
    let location = location().account_line(&strings).into_owned();
    let page = RestoreCodePage::new(&code, &location, printed, &DesktopTimeZone::UTC, &strings);

    // The words are these five and no others.
    let words: Vec<_> = page.texts.iter().map(|text| text.text.as_str()).collect();
    let [shown_title, shown_location, date, shown_code, advice] = words[..] else {
        panic!("the page's words: {words:?}");
    };
    assert_eq!(shown_title, title);
    assert_eq!(shown_location, location);
    assert!(date.contains("2026"), "{date}");
    assert_eq!(shown_code, code);
    assert!(advice.contains("bae"), "{advice}");
    for point in page.shapes().flat_map(points) {
        assert!((63. ..=549.).contains(&point.x), "{point:?}");
        assert!((55. ..=737.).contains(&point.y), "{point:?}");
    }

    let qr = page.qr.as_ref().expect("the page holds a QR code");
    let scanned = qr_payload(&picture(qr)).expect("the picture can be read");
    assert_eq!(scanned, Some(code.replace(' ', "")));
    let pdf = restore_code_pdf(&page);
    assert!(pdf.windows(8).any(|bytes| bytes == b"/Count 1"));
    page
}

#[test]
fn restore_page_omits_library_and_keys() {
    let page = checked_page("de", "bae-Wiederherstellungscode");

    let date = &page.texts[2].text;
    assert!(date.contains("3. März 2026"), "{date}");
    let (left, _) = sides(&page.texts[0].shape);
    assert!(left < 68., "{left}");
}

#[test]
fn restore_page_reads_right_to_left() {
    let page = checked_page("ar", "رمز استعادة bae");

    let (left, right) = sides(&page.texts[0].shape);
    assert!(left > 300. && right > 544., "{left} {right}");
}

/// What the person or the portal does with the dialog.
#[derive(Clone, Copy)]
enum Dialog {
    Print,
    Cancel,
    Fail,
    CloseWindow,
}

struct FakePrintSystem {
    dialog: Dialog,
    jobs: Rc<Cell<usize>>,
}

impl PrintSystem for FakePrintSystem {
    type Job = ();

    async fn choose(
        &self,
        _job_name: &str,
        cx: &mut AsyncWindowContext,
    ) -> Result<Option<()>, RestoreCodePrintError> {
        match self.dialog {
            Dialog::Print => Ok(Some(())),
            Dialog::Cancel => Ok(None),
            Dialog::Fail => Err(RestoreCodePrintError::NoPrintService("no portal".into())),
            Dialog::CloseWindow => {
                cx.update(|window, _| window.remove_window()).expect("the window is open");
                Ok(Some(()))
            }
        }
    }

    async fn print(
        &self,
        (): (),
        _job_name: &str,
        _page: &RestoreCodePage,
    ) -> Result<RestoreCodePrintAnswer, RestoreCodePrintError> {
        self.jobs.set(self.jobs.get() + 1);
        Ok(RestoreCodePrintAnswer::Printed)
    }
}

/// Asks to print with a dialog that does `dialog`, and returns the answer and the number of jobs
/// that reached the printer.
async fn request(
    dialog: Dialog,
    cx: &mut TestAppContext,
) -> (Result<RestoreCodePrintAnswer, RestoreCodePrintError>, usize) {
    let strings = strings("en-US");
    let jobs = Rc::new(Cell::new(0));
    let printing = RestoreCodePrinting::new(
        FakePrintSystem { dialog, jobs: jobs.clone() },
        Arc::new(RecordingBugReporter::default()),
    );
    let window = cx.add_empty_window();
    let request =
        window.update(|window, cx| printing.print(&code(), &location(), &strings, window, cx));
    (request.await, jobs.get())
}

#[gpui::test]
async fn restore_page_prints_one_job(cx: &mut TestAppContext) {
    assert_eq!(request(Dialog::Print, cx).await, (Ok(RestoreCodePrintAnswer::Printed), 1));
}

#[gpui::test]
async fn restore_page_cancelled_dialog_submits_no_job(cx: &mut TestAppContext) {
    assert_eq!(request(Dialog::Cancel, cx).await, (Ok(RestoreCodePrintAnswer::Cancelled), 0));
}

#[gpui::test]
async fn restore_page_failed_portal_submits_no_job(cx: &mut TestAppContext) {
    let failed = RestoreCodePrintError::NoPrintService("no portal".into());

    assert_eq!(request(Dialog::Fail, cx).await, (Err(failed), 0));
}

#[gpui::test]
async fn restore_page_closed_window_submits_no_job(cx: &mut TestAppContext) {
    assert_eq!(request(Dialog::CloseWindow, cx).await, (Ok(RestoreCodePrintAnswer::Cancelled), 0));
}
