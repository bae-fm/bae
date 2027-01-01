use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::StorageAccountWords,
    diagnostics::BugReports,
    strings::{DesktopTimeZone, Strings},
    BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_views::{PagePoint, PageSegment, PageShape, PageWords, RestoreCodePage};
use bae_gpui_services::{
    qr_code_decoder::qr_payload,
    restore_code_printing::{
        linux::restore_code_pdf, PrintSystem, RestoreCodePrintAnswer, RestoreCodePrintError,
        RestoreCodePrinting,
    },
    scanner_camera::CameraFrame,
};
use bae_gpui_test_support::test_strings::strings_in;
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

/// The words of a made-up code's page, printed at noon on 3 March 2026.
fn words(strings: &Strings, zone: Option<&DesktopTimeZone>) -> PageWords {
    let printed = SystemTime::UNIX_EPOCH + Duration::from_secs(1_772_539_200);
    PageWords::new(&code(), &location(), printed, zone, strings)
}

/// The page of a made-up code in `language`, checked for what every language's page holds: the
/// five parts of its words inside the margins, a QR code of the code, and one sheet.
fn checked_page(language: &str, title: &str) -> (PageWords, RestoreCodePage) {
    let strings = strings_in(language);
    let words = words(&strings, Some(&DesktopTimeZone::UTC));
    assert_eq!(words.title, title);
    assert_eq!(words.location, location().account_line(&strings));
    assert_eq!(words.code, code());
    assert!(words.advice.contains("bae"), "{}", words.advice);

    let page = RestoreCodePage::new(&words, &strings).expect("every glyph has an outline");
    assert_eq!(page.texts.len(), 5);
    for point in page.shapes().flat_map(points) {
        assert!((63. ..=549.).contains(&point.x), "{point:?}");
        assert!((55. ..=737.).contains(&point.y), "{point:?}");
    }

    let qr = page.qr.as_ref().expect("the page holds a QR code");
    let scanned = qr_payload(&picture(qr)).expect("the picture can be read");
    // The groups run together, with the dash after the prefix.
    assert_eq!(scanned, Some(code().replacen(' ', "-", 1).replace(' ', "")));
    let pdf = restore_code_pdf(&page);
    assert!(pdf.windows(8).any(|bytes| bytes == b"/Count 1"));
    (words, page)
}

#[test]
fn restore_page_omits_library_and_keys() {
    let (words, page) = checked_page("de", "bae-Wiederherstellungscode");

    let date = words.date.expect("the page has a date");
    assert!(date.contains("3. März 2026"), "{date}");
    let (left, _) = sides(&page.texts[0]);
    assert!(left < 68., "{left}");
}

#[test]
fn restore_page_reads_right_to_left() {
    let (_, page) = checked_page("ar", "رمز استعادة bae");

    let (left, right) = sides(&page.texts[0]);
    assert!(left > 300. && right > 544., "{left} {right}");
}

#[test]
fn restore_page_without_a_time_zone_has_no_date() {
    assert_eq!(words(&strings_in("en-US"), None).date, None);
}

/// The page names the computer that keeps the library, and says that the code is no way back once
/// that computer is lost.
#[test]
fn restore_page_of_a_kept_library_says_what_the_code_cannot_do() {
    let strings = strings_in("en-US");
    let location = BridgeStorageLocation::OwnComputer { computer: Some("Ana’s Mac".into()) };
    let words = PageWords::new(&code(), &location, SystemTime::UNIX_EPOCH, None, &strings);

    assert_eq!(words.location, "Ana’s Mac");
    let limit = "It cannot bring the library back if you lose that computer.";
    assert!(words.advice.contains(limit), "{}", words.advice);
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
    let strings = strings_in("en-US");
    let jobs = Rc::new(Cell::new(0));
    let printing = RestoreCodePrinting::new(
        FakePrintSystem { dialog, jobs: jobs.clone() },
        BugReports::new(Arc::new(RecordingBugReporter::default())),
    );
    let window = cx.add_empty_window();
    let zone = Some(&DesktopTimeZone::UTC);
    let request = window
        .update(|window, cx| printing.print(&code(), &location(), zone, &strings, window, cx));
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
