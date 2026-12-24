//! The open album's library where its release has the pictures that the lightbox boards show.

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCoverKey, BridgeError, BridgeErrorCategory, BridgePictureFit,
    BridgeReleaseGallery, BridgeRemoteImageSet,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::{FakeBridgeHost, FakeImages, FakeLibrary};
use bae_gpui_shots_harness::BaeShotLook;

use super::{answer_gallery, library_showing, page};
use crate::{
    board_picture_bytes,
    main_window::RELEASE_ID,
    release_gallery::{
        release_file, release_gallery, show, GallerySample, SampleCatalogs, SampleCover, ALBUM,
    },
};

/// The catalogs' front pictures, by their addresses in the sample gallery.
const ARCHIVE_FRONT: &str = "https://example.invalid/Cover Art Archive/0";
const DISCOGS_FRONT: &str = "https://example.invalid/Discogs/0";

/// The open album's library, whose release's cover is its first file.
pub fn library() -> FakeBridgeHost {
    let (library, _) = with_pictures(GallerySample::default());
    FakeBridgeHost::with_library(library)
}

/// [`library`] where the Discogs front, once the person picks it, has no image to show.
pub fn failed() -> FakeBridgeHost {
    let (mut library, mut gallery) = with_pictures(GallerySample::default());
    let image = BridgeRemoteImageSet { url: DISCOGS_FRONT.into(), downscaled: Vec::new() };
    thumbnail_alone(&library, &BridgeCoverImageSource::Remote { image }, Ok(None));
    let key = BridgeCoverKey::Remote { url: DISCOGS_FRONT.into() };
    show(&mut gallery, &key);
    answer_gallery(&mut library, RELEASE_ID, Some(key), gallery);
    FakeBridgeHost::with_library(library)
}

/// [`library`] where core cannot read the cover at the lightbox's size.
pub fn zoom_failed() -> FakeBridgeHost {
    let (library, _) = with_pictures(GallerySample::default());
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "dns error");
    thumbnail_alone(&library, &release_file("front.jpg"), Err(failure));
    FakeBridgeHost::with_library(library)
}

/// The library whose release's cover is the Cover Art Archive's front, while the catalogs'
/// other pictures have yet to arrive.
pub fn catalogs_loading() -> FakeBridgeHost {
    let sample = GallerySample { cover: SampleCover::Archive, ..GallerySample::default() };
    let (library, gallery) = with_pictures(sample);
    let pictures = gallery.groups.iter().flat_map(|group| &group.pictures);
    for picture in pictures {
        if let BridgeCoverImageSource::Remote { image } = &picture.image {
            if image.url != ARCHIVE_FRONT {
                library.images.never_answer_remote_picture(image);
            }
        }
    }
    FakeBridgeHost::with_library(library)
}

/// The library whose release's cover is the Cover Art Archive's front, on a computer with no
/// stored list of the catalogs' pictures.
pub fn no_stored_list() -> FakeBridgeHost {
    let sample = GallerySample {
        cover: SampleCover::Archive,
        catalogs: SampleCatalogs::Unstored,
        ..GallerySample::default()
    };
    let (library, _) = with_pictures(sample);
    FakeBridgeHost::with_library(library)
}

/// The open album's library where the release has `sample`'s pictures, and the gallery that
/// opening them reads.
fn with_pictures(sample: GallerySample) -> (FakeLibrary, BridgeReleaseGallery) {
    let mut library = library_showing(page());
    let (gallery, art) = release_gallery(sample);
    for (source, name) in art {
        let picture = Ok(Some(board_picture_bytes(name)));
        library.images.answer_picture_at_every_size(&source, picture);
    }
    answer_gallery(&mut library, RELEASE_ID, None, gallery.clone());
    (library, gallery)
}

/// Has the picture `source` of `library` read at the strip's size alone, and answer `large`
/// at the lightbox's.
fn thumbnail_alone(
    library: &FakeLibrary,
    source: &BridgeCoverImageSource,
    large: Result<Option<Vec<u8>>, BridgeError>,
) {
    // The strip asks for each picture at twice its height.
    let pixels = ImageStore::<FakeImages>::pixel_width(112., BaeShotLook::SCREEN.scale);
    let picture = board_picture_bytes(ALBUM);
    library.images.answer_picture(source.clone(), pixels, BridgePictureFit::Contain, Ok(picture));
    library.images.answer_picture_at_every_size(source, large);
}
