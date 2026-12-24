//! Win32's print dialog and the page drawn with GDI on the printer it chose.

use std::mem::size_of;

use bae_gpui_bae_kit_views::{PagePoint, PageSegment, PageShape, RestoreCodePage};
use gpui::AsyncWindowContext;
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{GlobalFree, COLORREF, ERROR_CANCELLED, POINT},
        Graphics::Gdi::{
            BeginPath, CloseFigure, CreateSolidBrush, DeleteDC, DeleteObject, EndPath, FillPath,
            GetDeviceCaps, LineTo, MoveToEx, PolyBezierTo, SelectObject, SetPolyFillMode,
            GET_DEVICE_CAPS_INDEX, HDC, LOGPIXELSX, LOGPIXELSY, PHYSICALHEIGHT, PHYSICALOFFSETX,
            PHYSICALOFFSETY, PHYSICALWIDTH, WINDING,
        },
        Storage::Xps::{AbortDoc, EndDoc, EndPage, StartDocW, StartPage, DOCINFOW},
        UI::Controls::Dialogs::{
            PrintDlgExW, PD_NOCURRENTPAGE, PD_NOPAGENUMS, PD_NOSELECTION, PD_RESULT_PRINT,
            PD_RETURNDC, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGEXW, START_PAGE_GENERAL,
        },
    },
};

use super::{RestoreCodePrintAnswer, RestoreCodePrintError};
use crate::window_owner::{window_owner, Apartment};

/// A printer's drawing surface, which the dialog made.
pub struct Job(HDC);

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: This value alone owns the surface.
        if !unsafe { DeleteDC(self.0) }.as_bool() {
            tracing::warn!("Windows did not delete a printer's surface");
        }
    }
}

pub(super) async fn choose(
    _job_name: &str,
    cx: &mut AsyncWindowContext,
) -> Result<Option<Job>, RestoreCodePrintError> {
    let owner = cx
        .update(|window, _| window_owner(window))
        .map_err(|error| RestoreCodePrintError::Failed(error.to_string()))?
        .map_err(|error| RestoreCodePrintError::Failed(error.to_string()))?;
    // Run on GPUI's STA with no App borrow across the native modal loop.
    let _apartment = Apartment::enter().map_err(failed)?;
    let mut dialog = PRINTDLGEXW {
        lStructSize: size_of::<PRINTDLGEXW>() as u32,
        hwndOwner: owner,
        // The page is one, so the dialog offers no choice of pages.
        Flags: PD_RETURNDC
            | PD_NOPAGENUMS
            | PD_NOSELECTION
            | PD_NOCURRENTPAGE
            | PD_USEDEVMODECOPIESANDCOLLATE,
        nCopies: 1,
        nStartPage: START_PAGE_GENERAL,
        ..Default::default()
    };
    // SAFETY: GPUI provided the live owner HWND on this thread, and the struct lives through the
    // call.
    let shown = unsafe { PrintDlgExW(&mut dialog) };
    let job = (!dialog.hDC.is_invalid()).then(|| Job(dialog.hDC));
    for memory in [dialog.hDevMode, dialog.hDevNames] {
        // SAFETY: The dialog allocated the block and handed it to the caller. GlobalFree
        // returns the block when it cannot free it, which the binding reads as success.
        if !memory.is_invalid() && unsafe { GlobalFree(Some(memory)) }.is_ok() {
            tracing::warn!("Windows did not free a print dialog's settings");
        }
    }
    shown.map_err(failed)?;
    if dialog.dwResultAction != PD_RESULT_PRINT {
        return Ok(None);
    }
    job.map(Some).ok_or_else(|| RestoreCodePrintError::Failed("The printer gave no surface".into()))
}

pub(super) async fn print(
    job: Job,
    job_name: &str,
    page: &RestoreCodePage,
) -> Result<RestoreCodePrintAnswer, RestoreCodePrintError> {
    let name: Vec<u16> = job_name.encode_utf16().chain([0]).collect();
    let document = DOCINFOW {
        cbSize: size_of::<DOCINFOW>() as i32,
        lpszDocName: PCWSTR(name.as_ptr()),
        ..Default::default()
    };
    // SAFETY: The surface is live, and the name lives through the call.
    if unsafe { StartDocW(job.0, &document) } <= 0 {
        let error = windows::core::Error::from_thread();
        // A printer that saves to a file asks where in a dialog of its own, which the person
        // can cancel.
        return if error.code() == ERROR_CANCELLED.to_hresult() {
            Ok(RestoreCodePrintAnswer::Cancelled)
        } else {
            Err(failed(error))
        };
    }
    if let Err(error) = draw_page(job.0, page) {
        // SAFETY: The surface is live and has a document open.
        if unsafe { AbortDoc(job.0) } <= 0 {
            tracing::warn!("Windows did not abort a print job");
        }
        return Err(error);
    }
    // SAFETY: The surface is live and has a document open.
    if unsafe { EndDoc(job.0) } <= 0 {
        return Err(last_error());
    }
    Ok(RestoreCodePrintAnswer::Printed)
}

/// Draws the page on one sheet, scaled down when the paper is smaller than the page, and
/// centered across it.
fn draw_page(surface: HDC, page: &RestoreCodePage) -> Result<(), RestoreCodePrintError> {
    // SAFETY: The surface is live.
    let measure = |index: GET_DEVICE_CAPS_INDEX| unsafe { GetDeviceCaps(Some(surface), index) };
    let (across, down) = (measure(LOGPIXELSX) as f32 / 72., measure(LOGPIXELSY) as f32 / 72.);
    let paper_width = measure(PHYSICALWIDTH) as f32 / across;
    let paper_height = measure(PHYSICALHEIGHT) as f32 / down;
    let scale =
        1f32.min(paper_width / RestoreCodePage::WIDTH).min(paper_height / RestoreCodePage::HEIGHT);
    let left = (paper_width - RestoreCodePage::WIDTH * scale) / 2.;
    // GDI measures from the corner of the area the printer can reach.
    let (offset_x, offset_y) = (measure(PHYSICALOFFSETX), measure(PHYSICALOFFSETY));
    let device = |point: PagePoint| POINT {
        x: ((left + point.x * scale) * across).round() as i32 - offset_x,
        y: (point.y * scale * down).round() as i32 - offset_y,
    };
    // SAFETY: The surface is live and has a document open.
    if unsafe { StartPage(surface) } <= 0 {
        return Err(last_error());
    }
    // SAFETY: The surface is live.
    if unsafe { SetPolyFillMode(surface, WINDING) } == 0 {
        return Err(last_error());
    }
    for shape in page.shapes() {
        // A line of spaces has no outline, and GDI fills no empty path.
        if !shape.segments.is_empty() {
            fill(surface, shape, &device)?;
        }
    }
    // SAFETY: The surface is live and has a page open.
    if unsafe { EndPage(surface) } <= 0 {
        return Err(last_error());
    }
    Ok(())
}

fn fill(
    surface: HDC,
    shape: &PageShape,
    device: &impl Fn(PagePoint) -> POINT,
) -> Result<(), RestoreCodePrintError> {
    let check = |done: windows::core::BOOL| if done.as_bool() { Ok(()) } else { Err(last_error()) };
    // SAFETY: The surface is live, and each path is closed before it is filled.
    unsafe {
        check(BeginPath(surface))?;
        for segment in &shape.segments {
            check(match *segment {
                PageSegment::Move(to) => {
                    let to = device(to);
                    MoveToEx(surface, to.x, to.y, None)
                }
                PageSegment::Line(to) => {
                    let to = device(to);
                    LineTo(surface, to.x, to.y)
                }
                PageSegment::Curve(first, second, to) => {
                    PolyBezierTo(surface, &[device(first), device(second), device(to)])
                }
                PageSegment::Close => CloseFigure(surface),
            })?;
        }
        check(EndPath(surface))?;
        let level = (shape.gray * 255.).round() as u32;
        let brush = CreateSolidBrush(COLORREF(level | level << 8 | level << 16));
        if brush.is_invalid() {
            return Err(last_error());
        }
        let previous = SelectObject(surface, brush.into());
        // Without the brush the fill takes the surface's white one and prints nothing to see.
        let filled = if previous.is_invalid() {
            Err(last_error())
        } else {
            let filled = check(FillPath(surface));
            SelectObject(surface, previous);
            filled
        };
        if !DeleteObject(brush.into()).as_bool() {
            tracing::warn!("Windows did not delete a print brush");
        }
        filled
    }
}

fn failed(error: windows::core::Error) -> RestoreCodePrintError {
    RestoreCodePrintError::Failed(error.to_string())
}

fn last_error() -> RestoreCodePrintError {
    failed(windows::core::Error::from_thread())
}
