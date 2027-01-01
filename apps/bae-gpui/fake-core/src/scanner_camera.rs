use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::strings::DesktopTimeZone;
use bae_gpui_services::{
    network_names::NetworkNames,
    scanner_camera::{CameraFailure, CameraFrame, ScannerCamera},
    this_computer::ThisComputer,
};
use gpui::Task;
use image::{Rgb, RgbImage};
use qrcode::{Color, EcLevel, QrCode};

type Answer = Result<CameraFrame, CameraFailure>;

/// What the fake computer's clock reads.
pub fn fake_now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000)
}

/// A camera that sends what a test hands it, for each time it is opened.
#[derive(Clone, Default)]
pub struct FakeScannerCamera {
    opened: Rc<RefCell<Vec<async_channel::Sender<Answer>>>>,
}

impl FakeScannerCamera {
    pub fn source(&self) -> ScannerCamera {
        let opened = self.opened.clone();
        Rc::new(move || {
            let (sender, frames) = async_channel::bounded(1);
            opened.borrow_mut().push(sender);
            frames
        })
    }

    /// A computer named "Test computer" with this camera, in UTC, whose clock reads [`fake_now`]
    /// and whose `wlan0` and `tailscale0` are named "Wi-Fi" and "Tailscale".
    pub fn computer(&self) -> ThisComputer {
        ThisComputer {
            name: "Test computer".into(),
            scanner_camera: self.source(),
            now: Rc::new(fake_now),
            time_zone: Rc::new(|_| Task::ready(Ok(DesktopTimeZone::UTC))),
            network_names: Rc::new(|_, _| {
                let names = [("wlan0", "Wi-Fi"), ("tailscale0", "Tailscale")];
                let names = names.map(|(interface, name)| (interface.into(), name.into()));
                Task::ready(NetworkNames(names.into()))
            }),
            open_windows_security: Rc::new(|_, _| panic!("this test opens no Windows Security")),
            open_folder: Rc::new(|_, _, _| panic!("this test opens no folder")),
            pick_path: crate::FakeFilePicker::default().pick_path(),
        }
    }

    pub fn openings(&self) -> usize {
        self.opened.borrow().len()
    }

    /// How many opened cameras the scanner has not stopped.
    pub fn running(&self) -> usize {
        self.opened.borrow().iter().filter(|camera| !camera.is_closed()).count()
    }

    /// Send from the camera of the `opening`th opening, counted from 0, which
    /// keeps its newest unread answer. `false` when the scanner stopped it.
    pub fn send(&self, opening: usize, answer: Answer) -> bool {
        self.opened.borrow()[opening].force_send(answer).is_ok()
    }
}

/// A camera's picture of the QR code that holds `payload`: four pixels to a
/// module, inside the code's quiet zone.
pub fn code_picture(payload: &str) -> RgbImage {
    const MODULE: u32 = 4;
    const QUIET_ZONE: u32 = 4;
    let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::L)
        .expect("a QR code holds the payload");
    let modules = code.width() as u32;
    let colors = code.to_colors();
    let side = (modules + 2 * QUIET_ZONE) * MODULE;
    RgbImage::from_fn(side, side, |x, y| {
        let module = |pixel: u32| (pixel / MODULE).checked_sub(QUIET_ZONE).filter(|&m| m < modules);
        let dark = module(x)
            .zip(module(y))
            .is_some_and(|(x, y)| colors[(y * modules + x) as usize] == Color::Dark);
        Rgb([if dark { 0 } else { 255 }; 3])
    })
}
