//! The pictures a person's editor and pictures sheet draw on the boards: the person's board
//! picture, and filtered copies of it for their other pictures.

use std::io::Cursor;

use image::{imageops, DynamicImage, ImageFormat, RgbaImage};

use crate::board_picture_bytes;

/// The board picture of `name` as the design system filters it for the picture at `place`
/// (from 1) of section `section`, which is 0 for the kept pictures.
pub(crate) fn board_portrait(name: &str, section: usize, place: usize) -> Vec<u8> {
    const VARIANTS: [u8; 9] = [2, 2, 9, 4, 5, 6, 7, 3, 8];
    let variant = if section == 0 && place == 1 {
        None
    } else {
        Some(VARIANTS[(section * 3 + place - 1) % VARIANTS.len()])
    };
    let original = image::load_from_memory(&board_picture_bytes(name))
        .expect("the board picture decodes")
        .resize(600, 600, imageops::FilterType::Triangle)
        .into_rgba8();
    let picture = match variant {
        None => original,
        Some(variant) => filtered(original, variant),
    };
    let mut bytes = Vec::new();
    DynamicImage::ImageRgba8(picture)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG writes to memory");
    bytes
}

/// The CSS filter the design system's picture variant `variant` draws with.
fn filtered(mut picture: RgbaImage, variant: u8) -> RgbaImage {
    if matches!(variant, 4 | 8) {
        imageops::flip_horizontal_in_place(&mut picture);
    }
    for pixel in picture.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0;
        let mut color = [red, green, blue].map(|channel| f32::from(channel) / 255.);
        color = match variant {
            2 => contrast(grayscale(color, 1.), 1.1),
            3 => sepia(color, 0.35),
            4 => color.map(|channel| channel * 0.85),
            5 => contrast(grayscale(color, 1.).map(|channel| channel * 0.8), 1.3),
            6 => saturate(color, 1.4),
            7 => contrast(sepia(color, 0.7), 0.9),
            8 => grayscale(color, 0.6),
            _ => saturate(hue_rotate(color, -20.), 1.2).map(|channel| channel * 1.05),
        };
        let [red, green, blue] = color.map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8);
        pixel.0 = [red, green, blue, alpha];
    }
    picture
}

fn mixed(color: [f32; 3], rows: [[f32; 3]; 3]) -> [f32; 3] {
    rows.map(|row| (row[0] * color[0] + row[1] * color[1] + row[2] * color[2]).clamp(0., 1.))
}

fn saturate(color: [f32; 3], by: f32) -> [f32; 3] {
    let (red, green, blue) = (0.213 * (1. - by), 0.715 * (1. - by), 0.072 * (1. - by));
    mixed(color, [[red + by, green, blue], [red, green + by, blue], [red, green, blue + by]])
}

fn grayscale(color: [f32; 3], amount: f32) -> [f32; 3] {
    saturate(color, 1. - amount)
}

/// CSS's `sepia` is one matrix, part way from the identity to the full tone, so a bright colour
/// clips only after the blend.
fn sepia(color: [f32; 3], amount: f32) -> [f32; 3] {
    let full = [[0.393, 0.769, 0.189], [0.349, 0.686, 0.168], [0.272, 0.534, 0.131]];
    let rows = std::array::from_fn(|row| {
        std::array::from_fn(|channel| {
            let kept = if row == channel { 1. } else { 0. };
            kept + (full[row][channel] - kept) * amount
        })
    });
    mixed(color, rows)
}

fn contrast(color: [f32; 3], by: f32) -> [f32; 3] {
    color.map(|channel| ((channel - 0.5) * by + 0.5).clamp(0., 1.))
}

fn hue_rotate(color: [f32; 3], degrees: f32) -> [f32; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    mixed(
        color,
        [
            [
                0.213 + cos * 0.787 - sin * 0.213,
                0.715 - cos * 0.715 - sin * 0.715,
                0.072 - cos * 0.072 + sin * 0.928,
            ],
            [
                0.213 - cos * 0.213 + sin * 0.143,
                0.715 + cos * 0.285 + sin * 0.140,
                0.072 - cos * 0.072 - sin * 0.283,
            ],
            [
                0.213 - cos * 0.213 - sin * 0.787,
                0.715 - cos * 0.715 + sin * 0.715,
                0.072 + cos * 0.928 + sin * 0.072,
            ],
        ],
    )
}
