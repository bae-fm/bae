use std::{
    any::Any,
    cell::RefCell,
    fs::File,
    io,
    panic::{catch_unwind, AssertUnwindSafe},
    path::Path,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    assets::GpuiAssets,
    fonts::{load_bundled_fonts, TEXT_FAMILY},
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, SurfaceTone},
};
use bae_gpui_bae_kit_views::{shot_elements::ShotPaint, MotionSettings};
use gpui::{
    point, px, size, AnyWindowHandle, App, Entity, HeadlessAppContext, PlatformHeadlessRenderer,
    QuitMode, Render, Window, WindowAppearance,
};
use gpui_renderer_wgpu::{wgpu, CosmicTextSystem, WgpuContext};
use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder, RgbaImage};

use crate::{elements::Frame, BoardSize, CapturePlan, Scene};

#[derive(Clone, Copy)]
pub struct BaeShotLook {
    pub appearance: WindowAppearance,
    pub scale: f32,
}

impl BaeShotLook {
    pub const COMPONENT: Self = Self { appearance: WindowAppearance::Dark, scale: 2. };
    pub const SCREEN: Self = Self::COMPONENT;

    pub fn theme(self) -> GpuiTheme {
        GpuiTheme::resolve(self.preferences(), self.appearance)
    }

    pub fn preferences(self) -> GpuiAppearance {
        let mode = match self.appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => GpuiAppearanceMode::Dark,
            _ => GpuiAppearanceMode::Light,
        };
        GpuiAppearance { mode, tone: SurfaceTone::Midnight, ..Default::default() }
    }

    pub fn locale(self) -> LocalePreferences {
        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
    }

    pub fn strings(self) -> Strings {
        Strings::new(self.locale().resolve(), MessageBugs::new(|message| panic!("{message}")))
    }
}

pub struct CapturedShot {
    pub pixels: RgbaImage,
    pub json: Vec<u8>,
}

impl CapturedShot {
    #[expect(clippy::disallowed_methods, reason = "Bazel supplies the shot output directory")]
    pub fn write(self, output: &Path, name: &str) -> gpui::Result<()> {
        let png_path = output.join(format!("{name}@gpui.png"));
        let json_path = output.join(format!("{name}@gpui.json"));
        let mut bytes = Vec::new();
        PngEncoder::new(&mut bytes).write_image(
            self.pixels.as_raw(),
            self.pixels.width(),
            self.pixels.height(),
            ExtendedColorType::Rgba8,
        )?;
        let mut png = File::create_new(&png_path)?;
        let result = (|| -> io::Result<()> {
            use io::Write;

            png.write_all(&bytes)?;
            let mut json = File::create_new(&json_path)?;
            json.write_all(&self.json).map_err(|error| remove_partial(&json_path, error))
        })();
        result.map_err(|error| remove_partial(&png_path, error))?;
        Ok(())
    }
}

/// Removes the partly written file at `path` and gives back `error`, which stopped the write,
/// with the error of a removal that failed too.
#[expect(clippy::disallowed_methods, reason = "Bazel supplies the shot output directory")]
fn remove_partial(path: &Path, error: io::Error) -> io::Error {
    match std::fs::remove_file(path) {
        Ok(()) => error,
        Err(removal) => io::Error::new(
            error.kind(),
            format!("{error}. Removing the partly written {path:?} failed too: {removal}"),
        ),
    }
}

pub fn component_settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.simulate_mouse_move(point(px(-1.), px(-1.)), cx);
        window.refresh();
        window.draw(cx).clear(cx);
    })
}

/// Text set in the fonts the app ships, with no system font.
pub fn bundled_text_system() -> gpui::Result<Arc<CosmicTextSystem>> {
    let text = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
    load_bundled_fonts(text.as_ref())?;
    Ok(text)
}

/// A headless app with the shipped assets and reduced motion, which draws through the renderer
/// that `renderer` makes.
pub fn headless_context(
    text: Arc<CosmicTextSystem>,
    renderer: impl Fn() -> gpui::Result<Option<Box<dyn PlatformHeadlessRenderer>>> + 'static,
) -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(GpuiAssets), renderer);
    cx.update(|cx| {
        cx.set_quit_mode(QuitMode::Explicit);
        cx.set_reduce_motion(true);
    });
    cx
}

pub struct ShotRenderer {
    text: Arc<CosmicTextSystem>,
}

impl ShotRenderer {
    pub fn new() -> gpui::Result<Self> {
        check_adapter()?;
        Ok(Self { text: bundled_text_system()? })
    }

    pub fn capture<V: Render>(
        &self,
        name: &str,
        board: BoardSize,
        look: BaeShotLook,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
        settle: impl FnOnce(&mut HeadlessAppContext, AnyWindowHandle) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        let mut cx = self.context();
        let window = cx.open_window(board.viewport(), build)?.into();
        cx.simulate_window_scale_factor_change(window, look.scale);
        settle(&mut cx, window)?;
        Self::capture_settled(&mut cx, window, name, board, look)
    }

    pub fn context(&self) -> HeadlessAppContext {
        let mut cx = headless_context(self.text.clone(), gpui_platform::current_headless_renderer);
        cx.update(|cx| {
            let motion = MotionSettings::default();
            motion.set_fixed(true, cx);
            cx.set_global(motion);
        });
        cx
    }

    pub fn capture_settled(
        cx: &mut HeadlessAppContext,
        window: AnyWindowHandle,
        name: &str,
        board: BoardSize,
        look: BaeShotLook,
    ) -> gpui::Result<CapturedShot> {
        let size = board.viewport();
        let frame = Rc::new(RefCell::new(Frame::default()));
        let collected = frame.clone();
        let rem_size = cx.update_window(window, |_, window, cx| {
            if window.viewport_size() != size || window.scale_factor() != look.scale {
                return Err(io::Error::other(format!(
                    "{name} opened at {:?} × {}, expected {size:?} × {}",
                    window.viewport_size(),
                    window.scale_factor(),
                    look.scale,
                )));
            }
            cx.set_global(ShotPaint::new(move |paint| collected.borrow_mut().observe(paint)));
            window.refresh();
            window.draw(cx).clear(cx);
            Ok(window.rem_size())
        })??;

        require_single_paint(name, &frame.borrow())?;
        let json = frame.borrow().encode(name, board, look.scale, rem_size)?;
        let pixels = cx.capture_screenshot(window)?;
        cx.update(|cx| cx.remove_global::<ShotPaint>());
        require_single_paint(name, &frame.borrow())?;
        let expected =
            ((board.width * look.scale).round() as u32, (board.height * look.scale).round() as u32);
        if pixels.dimensions() != expected {
            return Err(io::Error::other(format!(
                "{name} produced {:?} pixels, expected {expected:?}",
                pixels.dimensions(),
            ))
            .into());
        }
        Ok(CapturedShot { pixels, json })
    }
}

impl<C: Copy> CapturePlan<C> {
    /// Draws each planned scene and writes its shot into `output`. A scene whose draw or write
    /// fails or panics gets `<name>@gpui.failed` with the reason, and the later scenes are still
    /// taken. The error then names each failed scene with its reason.
    pub fn take_shots(
        self,
        output: &Path,
        mut draw: impl FnMut(Scene<C>, BoardSize) -> gpui::Result<CapturedShot>,
    ) -> gpui::Result<()> {
        let mut failures = Vec::new();
        for (scene, size) in self.scenes() {
            let name = scene.name;
            // Each scene draws in an app and a window of its own, so a panic leaves the
            // later scenes nothing half changed.
            let taken = catch_unwind(AssertUnwindSafe(|| {
                draw(scene, size).and_then(|shot| shot.write(output, name))
            }));
            let reason = match taken {
                Ok(Ok(())) => continue,
                Ok(Err(error)) => format!("{error:#}"),
                Err(panic) => format!("panicked: {}", panic_message(panic.as_ref())),
            };
            failures.push(format!("{name}: {reason}"));
            if let Err(error) = write_failure(output, name, &reason) {
                failures.push(format!("{name}: writing its .failed file: {error}"));
            }
        }
        if failures.is_empty() {
            return Ok(());
        }
        Err(io::Error::other(format!("scene capture failed:\n{}", failures.join("\n"))).into())
    }
}

#[expect(clippy::disallowed_methods, reason = "Bazel supplies the shot output directory")]
fn write_failure(output: &Path, name: &str, reason: &str) -> io::Result<()> {
    std::fs::write(output.join(format!("{name}@gpui.failed")), reason)
}

fn panic_message(panic: &(dyn Any + Send)) -> &str {
    if let Some(message) = panic.downcast_ref::<&str>() {
        message
    } else if let Some(message) = panic.downcast_ref::<String>() {
        message
    } else {
        "with a value that is no text"
    }
}

impl BoardSize {
    pub fn viewport(self) -> gpui::Size<gpui::Pixels> {
        size(px(self.width), px(self.height))
    }
}

fn check_adapter() -> gpui::Result<()> {
    // The headless renderer selects from this instance's adapters and exposes no
    // adapter details of its own. The test launcher leaves one driver available.
    let instance = WgpuContext::instance(None);
    let adapters = gpui::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let devices: Vec<_> = adapters.iter().map(wgpu::Adapter::get_info).collect();
    if matches!(devices.as_slice(), [device]
        if device.backend == wgpu::Backend::Vulkan
            && device.device_type == wgpu::DeviceType::Cpu
            && device.name.starts_with("llvmpipe"))
    {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "Expected the lavapipe adapter for GPUI shots, found {devices:?}"
    ))
    .into())
}

fn require_single_paint(name: &str, frame: &Frame) -> io::Result<()> {
    if frame.paints != 1 {
        return Err(io::Error::other(format!(
            "{name} painted {} shot frames, expected one",
            frame.paints,
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
