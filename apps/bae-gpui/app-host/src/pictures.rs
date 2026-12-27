//! The pictures the app's tests give the fake core, and a library that shows one.

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType, BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeImages, FakeLibrary};
use bae_gpui_fixtures::settings::people;
use gpui::{BackgroundExecutor, Pixels};

/// The cover of the library's picture `id` at `version`.
pub fn cover(id: &str, version: &str) -> ImageContent {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: id.into(),
            version: version.into(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
    .into()
}

/// The cover numbered `number`, whose picture [`answer_numbered_cover`] gives.
pub fn numbered_cover(number: u32) -> BridgeImageRef {
    BridgeImageRef {
        id: format!("cover-{number}"),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// Have `images` answer the picture of cover `number` at every size with a blank
/// square as many pixels across as `number`, so a painted picture tells whose it
/// is.
pub fn answer_numbered_cover(images: &FakeImages, number: u32) -> BridgeCoverImageSource {
    let cover = BridgeCoverImageSource::Library { image: numbered_cover(number) };
    images.answer_picture_at_every_size(&cover, Ok(Some(blank_png(number, number))));
    cover
}

/// Decode each of `covers` for a box `side` wide at `scale`, which `settle`
/// waits for. A cover decodes on a worker thread, which a motion's frames do not
/// wait for, so a row or a card that a motion brings into view paints its
/// picture on its first frame only when the store already has it decoded.
pub fn decode_covers(
    images: &ImageStore<FakeImages>,
    covers: impl IntoIterator<Item = BridgeCoverImageSource>,
    side: Pixels,
    scale: f32,
    executor: &BackgroundExecutor,
    settle: impl FnOnce(),
) {
    let pixels = ImageStore::<FakeImages>::pixel_width(side.into(), scale);
    let decoding: Vec<_> = covers
        .into_iter()
        .map(|cover| executor.spawn(images.warm(cover.into(), pixels, BridgePictureFit::Cover)))
        .collect();
    settle();
    // Dropping a task ends its decode, so each is kept until the pictures have arrived.
    drop(decoding);
}

/// A blank PNG, `width` by `height`.
pub fn blank_png(width: u32, height: u32) -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(width, height).write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

pub fn png() -> Vec<u8> {
    // A 1 × 1 opaque red RGBA image.
    vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240,
        31, 0, 5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ]
}

/// The household's library, where Ana has a picture.
pub fn library_with_picture() -> FakeLibrary {
    let mut view = people::household();
    let profile = view.own.as_mut().and_then(|own| own.profile.as_mut());
    profile.expect("Ana has a profile").avatar_version = Some("picture-1".into());
    let library = people::library();
    library.set_members(Ok(view));
    let picture = ImageContent::Avatar { member: "member-1".into(), version: "picture-1".into() };
    library.images.answer_image(&picture, 28, BridgePictureFit::Cover, Ok(Some(png())));
    library
}
