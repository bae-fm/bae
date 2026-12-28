//! What a window paints, its glyphs, icons and paths included. `Window` shows a test its quads
//! and underlines alone, so this gives the window a renderer that keeps the scene it is asked to
//! draw.

use std::{
    io,
    sync::{Arc, LazyLock, Mutex},
};

use bae_gpui_shots_harness::{bundled_text_system, component_settle, headless_context};
use gpui::{
    px, size, AnyWindowHandle, App, Background, Bounds, DevicePixels, Edges, Entity,
    HeadlessAppContext, HeadlessAtlas, Hsla, Pixels, PlatformAtlas, PlatformHeadlessRenderer,
    Point, Render, ScaledPixels, Scene, Size, SpriteAnimationId, Window,
};
use gpui_renderer_wgpu::CosmicTextSystem;
use image::RgbaImage;

/// The text system the tests' painters share, so the shipped fonts load once.
static TEXT: LazyLock<Arc<CosmicTextSystem>> =
    LazyLock::new(|| bundled_text_system().expect("the test uses the shipped fonts"));

/// The pixels the window has for each point, unless [`Painter::at_scale`] gives it others.
pub const SCALE: f32 = 2.;

#[derive(Debug, PartialEq)]
pub struct PaintedQuad {
    pub bounds: Bounds<ScaledPixels>,
    pub background: Background,
    pub border_color: Hsla,
    pub border_widths: Edges<ScaledPixels>,
}

/// A glyph or an icon.
#[derive(Debug, PartialEq)]
pub struct PaintedSprite {
    pub bounds: Bounds<ScaledPixels>,
    pub color: Hsla,
    pub animation: SpriteAnimationId,
    /// How far the sprite is drawn from its bounds, in device pixels.
    pub translation: [f32; 2],
}

/// A filled or stroked shape that curves outline.
#[derive(Debug, PartialEq)]
pub struct PaintedPath {
    pub bounds: Bounds<ScaledPixels>,
    pub color: Background,
    /// The end points of the curves around the shape, in device pixels. A curve that crosses
    /// several of the renderer's tiles gives its end points once for each.
    pub curve_ends: Vec<Point<f32>>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Painted {
    pub quads: Vec<PaintedQuad>,
    pub sprites: Vec<PaintedSprite>,
    pub paths: Vec<PaintedPath>,
}

impl Painted {
    /// Whether any painted picture moves on its own.
    pub fn moves(&self) -> bool {
        self.sprites.iter().any(|sprite| sprite.animation != SpriteAnimationId::NONE)
    }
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
            border_widths: quad.border_widths,
        });
        let icons = scene.monochrome_sprites.iter().map(|sprite| PaintedSprite {
            bounds: sprite.bounds,
            color: sprite.color,
            animation: sprite.animation,
            translation: sprite.transformation.translation,
        });
        let subpixel = scene.subpixel_sprites.iter().map(|sprite| PaintedSprite {
            bounds: sprite.bounds,
            color: sprite.color,
            animation: SpriteAnimationId::NONE,
            translation: sprite.transformation.translation,
        });
        let paths = scene.paths.iter().map(|path| {
            let (mut paints, mut curves) = (Vec::new(), Vec::new());
            path.append_to(&mut paints, &mut curves, &mut Vec::new());
            let paint = paints.pop().expect("a path appends its paint");
            PaintedPath {
                bounds: paint.bounds,
                color: paint.color,
                curve_ends: curves.iter().flat_map(|curve| [curve.p0, curve.p1]).collect(),
            }
        });
        *self.painted.lock().map_err(|error| io::Error::other(error.to_string()))? = Painted {
            quads: quads.collect(),
            sprites: icons.chain(subpixel).collect(),
            paths: paths.collect(),
        };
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
pub struct Painter {
    pub cx: HeadlessAppContext,
    painted: Arc<Mutex<Painted>>,
    scale: f32,
}

impl Painter {
    pub fn new() -> Self {
        Self::at_scale(SCALE)
    }

    /// A painter whose windows have `scale` pixels for each point.
    pub fn at_scale(scale: f32) -> Self {
        let painted = Arc::new(Mutex::new(Painted::default()));
        let cx = headless_context(TEXT.clone(), {
            let painted = painted.clone();
            move || {
                Ok(Some(Box::new(Renderer { atlas: Default::default(), painted: painted.clone() })))
            }
        });
        Self { cx, painted, scale }
    }

    /// A window of `window_size` that has drawn and settled, for a test that reads what it
    /// paints between the steps it takes.
    pub fn open<V: Render>(
        &mut self,
        window_size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> AnyWindowHandle {
        let window: AnyWindowHandle =
            self.cx.open_window(window_size, build).expect("the window opens").into();
        self.cx.simulate_window_scale_factor_change(window, self.scale);
        component_settle(&mut self.cx, window).expect("the window draws");
        window
    }

    /// What `window` paints once it has settled.
    pub fn capture(&mut self, window: AnyWindowHandle) -> Painted {
        component_settle(&mut self.cx, window).expect("the window draws");
        self.cx.capture_screenshot(window).expect("the renderer keeps the scene");
        std::mem::take(&mut *self.painted.lock().expect("no renderer call panicked"))
    }

    pub fn paint<V: Render>(
        &mut self,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Painted {
        self.paint_sized(size(px(400.), px(300.)), build)
    }

    /// [`Painter::paint`] in a window of `window_size`.
    pub fn paint_sized<V: Render>(
        &mut self,
        window_size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Painted {
        self.paint_after(window_size, build, |_| ())
    }

    /// What a window of `window_size` paints once `change` has run and it has settled again.
    pub fn paint_after<V: Render>(
        &mut self,
        window_size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
        change: impl FnOnce(&mut App),
    ) -> Painted {
        let window = self.open(window_size, build);
        self.cx.update(change);
        let painted = self.capture(window);
        self.cx
            .update_window(window, |_, window, _| window.remove_window())
            .expect("the window closes");
        self.cx.run_until_parked();
        painted
    }
}
