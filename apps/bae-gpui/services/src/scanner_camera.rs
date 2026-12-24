//! The camera the code scanner reads: its pictures, and the system's camera
//! through Media Foundation on Windows, V4L2 on Linux and AVFoundation on the
//! Mac.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgePictureFit, ImageLoader};
use gpui::RenderImage;
use image::{DynamicImage, ImageError, RgbImage};
use nokhwa::{
    pixel_format::RgbFormat,
    utils::{ApiBackend, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType},
    Buffer, Camera, NokhwaError,
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(target_os = "windows")]
use windows as platform;

/// The longer side of the largest picture kept, in pixels: a 1080p camera's.
const LONG_SIDE: u32 = 1920;

/// Opens a camera for one scan without waiting for it.
pub type ScannerCamera = Rc<dyn Fn() -> CameraFrames>;

/// What one opened camera sends: its newest unread picture, or why there are
/// no more. Dropping it stops the camera.
pub type CameraFrames = async_channel::Receiver<Result<CameraFrame, CameraFailure>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraFailure {
    /// The system does not let bae use the camera.
    AccessOff,
    /// No camera opened, or the open one stopped.
    Unavailable,
    /// Windows lacks Media Foundation, which reads the camera: the person adds
    /// it with the Media Feature Pack.
    NoMediaFoundation,
}

/// One picture from a camera.
#[derive(Clone)]
pub struct CameraFrame(Arc<RenderImage>);

impl CameraFrame {
    pub fn new(pixels: RgbImage) -> Self {
        Self(ImageLoader::render(DynamicImage::ImageRgb8(pixels).into_rgba8()))
    }

    /// The picture as GPUI draws it.
    pub fn picture(&self) -> &Arc<RenderImage> {
        &self.0
    }
}

/// The system's camera, opened, read and stopped on a thread of its own.
#[expect(
    clippy::disallowed_methods,
    reason = "a panic drops the thread's sender, which the scanner reads as an unavailable camera, and the panic hook reports it"
)]
pub fn system_camera() -> CameraFrames {
    let (sender, frames) = async_channel::bounded(1);
    let reading = sender.clone();
    let thread = std::thread::Builder::new().name("scanner-camera".into()).spawn(move || {
        if let Err(failure) = read(&reading) {
            // A closed channel means the scanner closed as the camera failed.
            drop(reading.force_send(Err(failure)));
        }
    });
    if let Err(error) = thread {
        tracing::warn!(%error, "could not start the camera's thread");
        drop(sender.force_send(Err(CameraFailure::Unavailable)));
    }
    frames
}

/// Send the camera's pictures until the scanner drops its end.
fn read(
    frames: &async_channel::Sender<Result<CameraFrame, CameraFailure>>,
) -> Result<(), CameraFailure> {
    let mut camera = open()?;
    // The scanner may have closed while the camera opened.
    while !frames.is_closed() {
        let buffer = camera.frame().map_err(|error| {
            tracing::warn!(%error, "could not read a picture from the camera");
            CameraFailure::Unavailable
        })?;
        let frame = picture(&buffer)?;
        if frames.force_send(Ok(frame)).is_err() {
            break;
        }
    }
    Ok(())
}

fn open() -> Result<Camera, CameraFailure> {
    // Before the first call into nokhwa, which on Windows calls Media Foundation.
    #[cfg(target_os = "windows")]
    platform::load_media_foundation()?;
    platform::request_access()?;
    let devices = nokhwa::query(ApiBackend::Auto).map_err(|error| {
        tracing::warn!(%error, "could not list the cameras");
        CameraFailure::Unavailable
    })?;
    for device in &devices {
        match open_device(device.index()) {
            Ok(camera) => return Ok(camera),
            Err(error) => {
                tracing::warn!(%error, camera = device.human_name(), "could not open a camera");
            }
        }
    }
    Err(if platform::access_off(&devices) {
        CameraFailure::AccessOff
    } else {
        CameraFailure::Unavailable
    })
}

/// Open a camera at the format nearest 1920x1080 at 30 frames a second: a
/// phone's code reads from 20 to 25 cm in such pictures.
fn open_device(index: &CameraIndex) -> Result<Camera, NokhwaError> {
    let mut camera =
        Camera::new(index.clone(), RequestedFormat::new::<RgbFormat>(RequestedFormatType::None))?;
    let nearest = camera.compatible_camera_formats()?.into_iter().min_by_key(|format| {
        let size = format.resolution();
        (
            size.width().abs_diff(1920) + size.height().abs_diff(1080),
            format.frame_rate().abs_diff(30),
        )
    });
    if let Some(format) = nearest {
        camera.set_camera_requset(RequestedFormat::new::<RgbFormat>(
            RequestedFormatType::Exact(format),
        ))?;
    }
    camera.open_stream()?;
    Ok(camera)
}

fn picture(buffer: &Buffer) -> Result<CameraFrame, CameraFailure> {
    let unreadable = |error: &dyn std::fmt::Display| {
        tracing::warn!(%error, "could not decode a picture from the camera");
        CameraFailure::Unavailable
    };
    if buffer.source_frame_format() == FrameFormat::MJPEG {
        ImageLoader::decode(buffer.buffer(), LONG_SIDE, BridgePictureFit::Contain)
            .map(CameraFrame)
            .map_err(|error: ImageError| unreadable(&error))
    } else {
        buffer.decode_image::<RgbFormat>().map(CameraFrame::new).map_err(|error| unreadable(&error))
    }
}
