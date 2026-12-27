use std::{
    collections::{BTreeMap, HashSet, VecDeque},
    sync::Arc,
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgeCoverImageSource, BridgePictureTiles, ImageLoader};
use gpui::{Bounds, Context, Pixels, RenderImage, Size, Task};

use crate::{
    ImageCore, ImageFailure, ImageStore, LightboxFailure, PictureTileGrid, PictureTileKey,
};

const OFFSCREEN_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy)]
struct Viewport {
    fitted: Size<Pixels>,
    copy_pixels: u32,
    pixels_per_point: f32,
    area: Bounds<Pixels>,
}

struct Read {
    id: u64,
    _task: Task<()>,
}

/// One lightbox picture's levels and decoded tiles. The caller draws the
/// fitted copy beneath the tiles and creates a new source when retrying.
pub struct PictureTileSource<H> {
    picture: BridgeCoverImageSource,
    images: ImageStore<H>,
    viewport: Option<Viewport>,
    levels: Option<BridgePictureTiles>,
    levels_read: Option<Task<()>>,
    reads: BTreeMap<PictureTileKey, Read>,
    next_read: u64,
    visible: BTreeMap<PictureTileKey, Arc<RenderImage>>,
    offscreen: VecDeque<(PictureTileKey, Arc<RenderImage>, usize)>,
    offscreen_bytes: usize,
    failure: Option<LightboxFailure>,
}

impl<H: ImageCore> PictureTileSource<H> {
    pub fn new(picture: BridgeCoverImageSource, images: ImageStore<H>) -> Self {
        Self {
            picture,
            images,
            viewport: None,
            levels: None,
            levels_read: None,
            reads: BTreeMap::new(),
            next_read: 0,
            visible: BTreeMap::new(),
            offscreen: VecDeque::new(),
            offscreen_bytes: 0,
            failure: None,
        }
    }

    pub fn failure(&self) -> Option<&LightboxFailure> {
        self.failure.as_ref()
    }

    /// The picture's levels, once core answered with them.
    pub fn levels(&self) -> Option<&BridgePictureTiles> {
        self.levels.as_ref()
    }

    /// Whether the library still owes the levels or a tile of what is shown.
    pub fn reading(&self) -> bool {
        self.levels_read.is_some() || !self.reads.is_empty()
    }

    /// Visible tiles from coarsest to finest. The caller draws the fit copy first.
    pub fn tiles(&self) -> impl Iterator<Item = (Bounds<Pixels>, &Arc<RenderImage>)> {
        self.grid().into_iter().flat_map(|grid| {
            self.visible.iter().rev().map(move |(&key, image)| (grid.rect(key), image))
        })
    }

    /// `area` is the visible part of the picture in its fitted coordinates.
    pub fn show(
        &mut self,
        fitted: Size<Pixels>,
        copy_pixels: u32,
        pixels_per_point: f32,
        area: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.viewport = Some(Viewport { fitted, copy_pixels, pixels_per_point, area });
        if self.failure.is_some() {
            return;
        }
        let beyond_copy = f32::from(fitted.width).max(f32::from(fitted.height)) * pixels_per_point
            > copy_pixels as f32;
        if !beyond_copy {
            self.levels_read = None;
            self.reads.clear();
            for (key, image) in std::mem::take(&mut self.visible) {
                self.keep_offscreen(key, image);
            }
        } else if self.levels.is_some() {
            self.update_reads(cx);
        } else if self.levels_read.is_none() {
            self.read_levels(cx);
        }
    }

    pub fn release_offscreen(&mut self) {
        self.offscreen.clear();
        self.offscreen_bytes = 0;
    }

    fn grid(&self) -> Option<PictureTileGrid<'_>> {
        let viewport = self.viewport?;
        Some(PictureTileGrid {
            tiles: self.levels.as_ref()?,
            size: viewport.fitted,
            copy_pixels: viewport.copy_pixels,
        })
    }

    fn read_levels(&mut self, cx: &Context<Self>) {
        let read = self.images.read_levels(self.picture.clone());
        self.levels_read = Some(cx.spawn(async move |source, cx| {
            let result = read.await;
            source.update_unless_released(cx, |source, cx| {
                source.levels_read = None;
                match result {
                    Ok(levels) => {
                        source.levels = Some(levels);
                        source.update_reads(cx);
                        // A zoom that reaches for the picture's own pixels now knows them.
                        cx.notify();
                    }
                    Err(error) => source.fail(error.into(), cx),
                }
            });
        }));
    }

    fn update_reads(&mut self, cx: &Context<Self>) {
        let viewport = self.viewport.expect("tile viewport");
        let grid = self.grid().expect("tile levels");
        let level = grid.level(viewport.pixels_per_point);
        let drawn_levels: HashSet<_> = grid.drawn_levels().collect();
        let wanted = if drawn_levels.contains(&level) {
            grid.keys(level, viewport.area)
        } else {
            Vec::new()
        };
        let wanted_keys: HashSet<_> = wanted.iter().copied().collect();
        let on_screen = |key: PictureTileKey| {
            drawn_levels.contains(&key.level) && grid.rect(key).intersects(&viewport.area)
        };
        let to_show: HashSet<_> = self
            .offscreen
            .iter()
            .filter_map(|(key, _, _)| on_screen(*key).then_some(*key))
            .collect();
        let to_hide: HashSet<_> =
            self.visible.keys().copied().filter(|key| !on_screen(*key)).collect();
        self.reads.retain(|key, _| wanted_keys.contains(key));

        self.offscreen.retain(|(key, image, cost)| {
            if to_show.contains(key) {
                self.offscreen_bytes -= cost;
                self.visible.insert(*key, image.clone());
                false
            } else {
                true
            }
        });
        let moved = self.visible.extract_if(.., |key, _| to_hide.contains(key)).collect::<Vec<_>>();
        for (key, image) in moved {
            self.keep_offscreen(key, image);
        }

        for key in wanted {
            if !self.visible.contains_key(&key) && !self.reads.contains_key(&key) {
                self.read_tile(key, cx);
            }
        }
    }

    fn keep_offscreen(&mut self, key: PictureTileKey, image: Arc<RenderImage>) {
        // Core cuts a picture into tiles of at most 512 pixels a side.
        let cost = ImageLoader::decoded_byte_cost(&image)
            .filter(|cost| *cost <= OFFSCREEN_BYTES)
            .expect("a tile fits the offscreen budget");
        while self.offscreen_bytes > OFFSCREEN_BYTES - cost {
            let (_, _, evicted_cost) =
                self.offscreen.pop_front().expect("offscreen bytes exceed budget");
            self.offscreen_bytes -= evicted_cost;
        }
        self.offscreen.push_back((key, image, cost));
        self.offscreen_bytes += cost;
    }

    fn read_tile(&mut self, key: PictureTileKey, cx: &Context<Self>) {
        let read = self.images.read_tile(self.picture.clone(), key);
        let id = self.next_read;
        self.next_read += 1;
        let task = cx.spawn(async move |source, cx| {
            let result = read.await;
            source.update_unless_released(cx, |source, cx| {
                if !source.reads.get(&key).is_some_and(|read| read.id == id) {
                    return;
                }
                source.reads.remove(&key);
                match result {
                    Ok(image) => {
                        source.visible.insert(key, image);
                        cx.notify();
                    }
                    Err(error) => source.fail(error, cx),
                }
            });
        });
        self.reads.insert(key, Read { id, _task: task });
    }

    fn fail(&mut self, error: ImageFailure, cx: &mut Context<Self>) {
        if let Some(failure) = LightboxFailure::from_image(error) {
            tracing::warn!(?failure, picture = ?self.picture, "Picture tiles failed");
            self.failure = Some(failure);
            self.reads.clear();
            cx.notify();
        }
    }
}
