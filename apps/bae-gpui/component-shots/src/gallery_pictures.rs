//! The pictures the lightbox's and its strip's previews list, and the library that has them.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType, BridgePictureFit,
    BridgePictureTurn, BridgeRemoteImageSet,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeImages, OwedAnswers, SettleStep};
use bae_gpui_services::lightbox_place::{LightboxGroup, LightboxItem};
use gpui::{BackgroundExecutor, HeadlessAppContext};

use crate::scenes::board_picture_bytes;

/// The preview's sample release.
const ALBUM: &str = "Low Tide Hours";

/// Which pictures one state of a preview lists. A picture is named `Source:name`.
#[derive(Clone, Copy)]
pub(super) struct Shown {
    pub(super) selected: &'static str,
    pub(super) cover: &'static str,
    /// Sources whose pictures are still downloading.
    pub(super) loading: &'static [&'static str],
    /// Sources whose picture list this device has not stored.
    pub(super) unknown: &'static [&'static str],
}

#[derive(Clone)]
pub(super) struct Gallery {
    pub(super) line: OwedAnswers,
    pub(super) fake: Arc<FakeImages>,
    images: ImageStore<FakeImages>,
    pub(super) groups: Vec<LightboxGroup<LightboxItem>>,
    /// The pictures the library has, which a capture waits for as thumbnails.
    stored: Vec<ImageContent>,
    /// The width each thumbnail is asked at.
    thumbnail_pixels: u32,
}

pub(super) fn gallery(
    sources: &[(&str, &[&str])],
    shown: Shown,
    scale: f32,
    executor: BackgroundExecutor,
) -> Gallery {
    let line = OwedAnswers::default();
    // A picture still downloading is never answered.
    line.hold("fetch_remote_image_bytes");
    let fake = Arc::new(FakeImages::new(line.clone()));
    // The strip asks for each picture at twice its height.
    let thumbnail_pixels = ImageStore::<FakeImages>::pixel_width(112., scale);
    let mut stored_pictures = Vec::new();
    let groups = sources
        .iter()
        .map(|(title, names)| {
            let unknown = shown.unknown.contains(title);
            let items = names
                .iter()
                .map(|name| (format!("{title}:{name}"), *name))
                .filter(|(id, _)| !unknown || id == shown.selected)
                .map(|(id, name)| {
                    let image = if shown.loading.contains(title) && id != shown.selected {
                        downloading(&id)
                    } else {
                        let image = stored(&id);
                        let bytes = picture_bytes(shown, &id, name);
                        fake.answer_image(
                            &image,
                            thumbnail_pixels,
                            BridgePictureFit::Contain,
                            Ok(Some(bytes)),
                        );
                        stored_pictures.push(image.clone());
                        image
                    };
                    LightboxItem { id, label: name.to_owned(), image }
                })
                .collect();
            LightboxGroup { title: (*title).to_owned(), items, waiting: unknown }
        })
        .collect();
    let images = ImageStore::new(fake.clone(), executor);
    Gallery { line, fake, images, groups, stored: stored_pictures, thumbnail_pixels }
}

impl Gallery {
    /// The picture store over the gallery's library, for the component a scene draws.
    pub(super) fn images(&self) -> ImageStore<FakeImages> {
        self.images.clone()
    }

    /// Give the library's thumbnails their pictures and wait for them to decode.
    pub(super) fn deliver_thumbnails(&self, cx: &mut HeadlessAppContext) -> gpui::Result<()> {
        let requests: Vec<_> = self
            .stored
            .iter()
            .map(|picture| {
                let picture = picture.clone();
                let (pixels, fit) = (self.thumbnail_pixels, BridgePictureFit::Contain);
                self.images.request(picture, pixels, fit, BridgePictureTurn::Visible)
            })
            .collect();
        self.deliver(cx)?;
        for request in requests {
            cx.foreground_executor()
                .block_on(request.result())
                .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
        }
        Ok(())
    }

    /// Hand on every answer the library owes and does not hold.
    pub(super) fn deliver(&self, cx: &mut HeadlessAppContext) -> gpui::Result<()> {
        // A request's task asks the library once it runs.
        cx.run_until_parked();
        while self.line.settle_step(false, 0).map_err(std::io::Error::other)?
            == SettleStep::Delivered
        {
            cx.run_until_parked();
        }
        // The pictures decode on worker threads, which the app's executor waits for.
        cx.allow_parking();
        Ok(())
    }
}

/// The board picture that the picture `id` named `name` shows.
pub(super) fn picture_bytes(shown: Shown, id: &str, name: &str) -> Vec<u8> {
    let asset = if id == shown.cover { ALBUM.to_owned() } else { scan(name) };
    board_picture_bytes(&asset)
}

/// The board picture that stands for a scan or a catalog's image named `name`.
fn scan(name: &str) -> String {
    let name = name.to_lowercase();
    let kind = ["booklet", "disc", "back"].into_iter().find(|kind| name.contains(kind));
    kind.map_or_else(|| ALBUM.to_owned(), |kind| format!("{ALBUM} {kind}"))
}

fn stored(id: &str) -> ImageContent {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: id.to_owned(),
            version: "1".to_owned(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
    .into()
}

fn downloading(id: &str) -> ImageContent {
    BridgeCoverImageSource::Remote {
        image: BridgeRemoteImageSet {
            url: format!("https://example.invalid/{id}"),
            downscaled: Vec::new(),
        },
    }
    .into()
}
