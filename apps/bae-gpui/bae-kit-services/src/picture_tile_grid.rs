use bae_gpui_bae_kit::BridgePictureTiles;
use gpui::{point, size, Bounds, Pixels, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PictureTileKey {
    pub level: u32,
    pub x: u32,
    pub y: u32,
}

/// Tile coordinates in the picture's fitted bounds before zoom and pan.
pub struct PictureTileGrid<'a> {
    pub tiles: &'a BridgePictureTiles,
    pub size: Size<Pixels>,
    pub copy_pixels: u32,
}

impl PictureTileGrid<'_> {
    pub fn level(&self, scale: f32) -> u32 {
        let needed = f32::from(self.size.width) * scale;
        self.tiles
            .levels
            .iter()
            .rposition(|level| level.width as f32 >= needed.floor())
            .map_or(0, |level| level as u32)
    }

    pub fn drawn_levels(&self) -> impl Iterator<Item = u32> + '_ {
        self.tiles.levels.iter().enumerate().rev().filter_map(|(index, level)| {
            (level.width.max(level.height) > self.copy_pixels).then_some(index as u32)
        })
    }

    pub fn rect(&self, key: PictureTileKey) -> Bounds<Pixels> {
        let level = self.tiles.levels[key.level as usize];
        let edge = self.tiles.tile_edge;
        let left = key.x * edge;
        let top = key.y * edge;
        let width = edge.min(level.width - left);
        let height = edge.min(level.height - top);
        let across = self.size.width / level.width as f32;
        let down = self.size.height / level.height as f32;
        Bounds::new(
            point(across * left as f32, down * top as f32),
            size(across * width as f32, down * height as f32),
        )
    }

    pub fn keys(&self, index: u32, area: Bounds<Pixels>) -> Vec<PictureTileKey> {
        let level = self.tiles.levels[index as usize];
        let edge = self.tiles.tile_edge as f32;
        let across = level.width as f32 / f32::from(self.size.width) / edge;
        let down = level.height as f32 / f32::from(self.size.height) / edge;
        let left = f32::from(area.origin.x).max(0.0);
        let top = f32::from(area.origin.y).max(0.0);
        let right = f32::from(area.origin.x + area.size.width).min(f32::from(self.size.width));
        let bottom = f32::from(area.origin.y + area.size.height).min(f32::from(self.size.height));
        if right <= left || bottom <= top {
            return Vec::new();
        }
        let first_x = ((left * across).floor() as u32).min(level.columns - 1);
        let first_y = ((top * down).floor() as u32).min(level.rows - 1);
        let end_x = ((right * across).ceil() as u32).min(level.columns);
        let end_y = ((bottom * down).ceil() as u32).min(level.rows);
        (first_y..end_y)
            .flat_map(|y| (first_x..end_x).map(move |x| PictureTileKey { level: index, x, y }))
            .collect()
    }
}
