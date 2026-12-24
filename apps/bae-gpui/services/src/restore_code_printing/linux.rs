//! The desktop's print portal, which shows its dialog and takes the page as a PDF in an
//! anonymous memory file.

use std::{
    fs::File,
    io::{self, Seek, Write},
    os::fd::{FromRawFd, OwnedFd},
};

use ashpd::{
    desktop::{
        print::{PageSetup, PreparePrintOptions, PrintOptions, PrintProxy, Settings},
        ResponseError,
    },
    WindowIdentifier,
};
use bae_gpui_bae_kit_views::{PagePoint, PageSegment, RestoreCodePage};
use gpui::AsyncWindowContext;
use pdf_writer::{Content, Finish, Pdf, Rect, Ref};

use super::{RestoreCodePrintAnswer, RestoreCodePrintError};
use crate::portal_owner::portal_owner;

/// The portal's answer to its dialog.
pub struct Job {
    portal: PrintProxy,
    owner: Option<WindowIdentifier>,
    token: u32,
}

pub(super) async fn choose(
    job_name: &str,
    cx: &mut AsyncWindowContext,
) -> Result<Option<Job>, RestoreCodePrintError> {
    let owner = cx
        .update(|window, _| portal_owner(window))
        .map_err(|error| RestoreCodePrintError::Failed(error.to_string()))?
        .identifier()
        .await;
    let portal = PrintProxy::new().await.map_err(portal_error)?;
    let request = portal
        .prepare_print(
            owner.as_ref(),
            job_name,
            Settings::default(),
            PageSetup::default(),
            PreparePrintOptions::default().set_modal(true),
        )
        .await;
    match request.and_then(|request| request.response()) {
        Ok(prepared) => Ok(Some(Job { portal, owner, token: prepared.token })),
        Err(error) if cancelled(&error) => Ok(None),
        Err(error) => Err(portal_error(error)),
    }
}

pub(super) async fn print(
    job: Job,
    job_name: &str,
    page: &RestoreCodePage,
) -> Result<RestoreCodePrintAnswer, RestoreCodePrintError> {
    let file = memory_file(&restore_code_pdf(page))
        .map_err(|error| RestoreCodePrintError::Failed(error.to_string()))?;
    let request = job
        .portal
        .print(
            job.owner.as_ref(),
            job_name,
            &file,
            PrintOptions::default().set_token(job.token).set_modal(true),
        )
        .await;
    match request.and_then(|request| request.response()) {
        Ok(()) => Ok(RestoreCodePrintAnswer::Printed),
        Err(error) if cancelled(&error) => Ok(RestoreCodePrintAnswer::Cancelled),
        Err(error) => Err(portal_error(error)),
    }
}

fn cancelled(error: &ashpd::Error) -> bool {
    matches!(
        error,
        ashpd::Error::Response(ResponseError::Cancelled)
            | ashpd::Error::Portal(ashpd::PortalError::Cancelled(_))
    )
}

/// The desktop has no print service when the bus or its print portal cannot be reached. A
/// portal that answers with a refusal or a failure is there.
fn portal_error(error: ashpd::Error) -> RestoreCodePrintError {
    let reason = error.to_string();
    match error {
        ashpd::Error::PortalNotFound(_)
        | ashpd::Error::RequiresVersion(..)
        | ashpd::Error::Zbus(_)
        | ashpd::Error::Portal(ashpd::PortalError::ZBus(_)) => {
            RestoreCodePrintError::NoPrintService(reason)
        }
        _ => RestoreCodePrintError::Failed(reason),
    }
}

/// The page as a PDF of one sheet.
pub fn restore_code_pdf(page: &RestoreCodePage) -> Vec<u8> {
    let [catalog, pages, sheet, content] = [1, 2, 3, 4].map(Ref::new);
    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(pages);
    pdf.pages(pages).kids([sheet]).count(1);
    let mut writer = pdf.page(sheet);
    writer
        .media_box(Rect::new(0., 0., RestoreCodePage::WIDTH, RestoreCodePage::HEIGHT))
        .parent(pages)
        .contents(content);
    writer.resources();
    writer.finish();
    // A PDF measures from the bottom of the page.
    let up = |point: PagePoint| (point.x, RestoreCodePage::HEIGHT - point.y);
    let mut drawing = Content::new();
    for shape in page.shapes() {
        drawing.set_fill_gray(shape.gray);
        for segment in &shape.segments {
            match *segment {
                PageSegment::Move(to) => {
                    let (x, y) = up(to);
                    drawing.move_to(x, y);
                }
                PageSegment::Line(to) => {
                    let (x, y) = up(to);
                    drawing.line_to(x, y);
                }
                PageSegment::Curve(first, second, to) => {
                    let ((x1, y1), (x2, y2), (x3, y3)) = (up(first), up(second), up(to));
                    drawing.cubic_to(x1, y1, x2, y2, x3, y3);
                }
                PageSegment::Close => {
                    drawing.close_path();
                }
            }
        }
        drawing.fill_nonzero();
    }
    pdf.stream(content, &drawing.finish());
    pdf.finish()
}

/// A file in memory that holds `bytes`, read from its start, which goes with its last
/// descriptor.
fn memory_file(bytes: &[u8]) -> io::Result<File> {
    // SAFETY: The name is a terminated string.
    let descriptor = unsafe { libc::memfd_create(c"bae-restore-code".as_ptr(), libc::MFD_CLOEXEC) };
    if descriptor < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: memfd_create returned a new descriptor that nothing else owns.
    let mut file = File::from(unsafe { OwnedFd::from_raw_fd(descriptor) });
    file.write_all(bytes)?;
    file.rewind()?;
    Ok(file)
}
