//! What a window paints, its glyphs and icons included. `Window` shows a test its quads and
//! underlines alone, so this gives the window a renderer that keeps the scene it is asked to
//! draw.

use std::{
    io,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    assets::GpuiAssets,
    fonts::{load_bundled_fonts, TEXT_FAMILY},
};
use gpui::{
    px, size, AnyWindowHandle, App, Background, Bounds, DevicePixels, Entity, HeadlessAppContext,
    HeadlessAtlas, Hsla, PlatformAtlas, PlatformHeadlessRenderer, QuitMode, Render, ScaledPixels,
    Scene, Size, SpriteAnimationId, Window,
};
use gpui_renderer_wgpu::CosmicTextSystem;
use image::RgbaImage;

/// The pixels the window has for each point.
pub(crate) const SCALE: f32 = 2.;

#[derive(Debug, PartialEq)]
pub(crate) struct PaintedQuad {
    pub(crate) bounds: Bounds<ScaledPixels>,
    pub(crate) background: Background,
    pub(crate) border_color: Hsla,
}

/// A glyph or an icon.
#[derive(Debug, PartialEq)]
pub(crate) struct PaintedSprite {
    pub(crate) bounds: Bounds<ScaledPixels>,
    pub(crate) color: Hsla,
    pub(crate) animation: SpriteAnimationId,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Painted {
    pub(crate) quads: Vec<PaintedQuad>,
    pub(crate) sprites: Vec<PaintedSprite>,
}

struct Renderer {
    atlas: Arc<HeadlessAtlas>,
    painted: Arc<Mutex<Painted>>,
}

impl PlatformHeadlessRenderer for Renderer {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        _: Size<DevicePixels>,
    ) -> gpui::Result<RgbaImage> {
        let quads = scene.quads.iter().map(|quad| PaintedQuad {
            bounds: quad.bounds,
            background: quad.background,
            border_color: quad.border_color,
        });
        let icons = scene.monochrome_sprites.iter().map(|sprite| PaintedSprite {
            bounds: sprite.bounds,
            color: sprite.color,
            animation: sprite.animation,
        });
        let subpixel = scene.subpixel_sprites.iter().map(|sprite| PaintedSprite {
            bounds: sprite.bounds,
            color: sprite.color,
            animation: SpriteAnimationId::NONE,
        });
        *self.painted.lock().map_err(|error| io::Error::other(error.to_string()))? =
            Painted { quads: quads.collect(), sprites: icons.chain(subpixel).collect() };
        Ok(RgbaImage::new(1, 1))
    }

    fn render_scene(&mut self, _: &Scene, _: Size<DevicePixels>) -> gpui::Result<()> {
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }
}

/// Opens one window at a time and reads what it painted.
pub(crate) struct Painter {
    pub(crate) cx: HeadlessAppContext,
    painted: Arc<Mutex<Painted>>,
}

impl Painter {
    pub(crate) fn new() -> Self {
        let text = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
        load_bundled_fonts(text.as_ref()).expect("the test uses the shipped fonts");
        let painted = Arc::new(Mutex::new(Painted::default()));
        let mut cx = HeadlessAppContext::with_platform(text, Arc::new(GpuiAssets), {
            let painted = painted.clone();
            move || {
                Ok(Some(Box::new(Renderer { atlas: Default::default(), painted: painted.clone() })))
            }
        });
        cx.update(|cx| {
            cx.set_quit_mode(QuitMode::Explicit);
            cx.set_reduce_motion(true);
        });
        Self { cx, painted }
    }

    pub(crate) fn paint<V: Render>(
        &mut self,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Painted {
        let window: AnyWindowHandle =
            self.cx.open_window(size(px(400.), px(300.)), build).expect("the window opens").into();
        self.cx.simulate_window_scale_factor_change(window, SCALE);
        self.cx.run_until_parked();
        self.cx
            .update_window(window, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .expect("the window draws");
        self.cx.capture_screenshot(window).expect("the renderer keeps the scene");
        let painted = std::mem::take(&mut *self.painted.lock().expect("no renderer call panicked"));
        self.cx
            .update_window(window, |_, window, _| window.remove_window())
            .expect("the window closes");
        self.cx.run_until_parked();
        painted
    }
}
