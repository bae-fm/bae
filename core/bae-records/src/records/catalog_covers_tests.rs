//! A catalog's cover, fetched the first time a tile asks for it and kept.

use super::*;
use bae_catalogs::remote_image::RemoteImage;
use bae_util::content_type::ContentType;
use std::sync::atomic::{AtomicUsize, Ordering};

const COVER: &str = "https://img.example.test/cover.png";
/// An address that serves no image.
const NO_COVER: &str = "https://img.example.test/none";

/// An image host that serves a small picture at [`COVER`], and counts what it
/// serves.
#[derive(Default)]
struct CountingImages {
    served: AtomicUsize,
}

#[async_trait::async_trait]
impl PictureImages for CountingImages {
    async fn fetch(&self, url: &str) -> Result<Option<RemoteImage>, CategorizedError> {
        if url == NO_COVER {
            return Ok(None);
        }
        assert_eq!(url, COVER);
        self.served.fetch_add(1, Ordering::SeqCst);
        let image = image::RgbImage::from_pixel(8, 8, image::Rgb([90, 30, 160]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("the picture encodes");
        Ok(Some(RemoteImage { bytes: bytes.into_inner(), content_type: ContentType::Png }))
    }
}

#[tokio::test]
async fn a_cover_is_fetched_once_and_kept() {
    let (db, _folder) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let images = Arc::new(CountingImages::default());
    let covers = CatalogCovers::new(
        crate::test_fixtures::test_records(&db),
        images.clone(),
        Diagnostics::noop(),
    );
    let files = coven::FileBudget::for_test();

    let first = covers.cover(COVER, &files).await.unwrap().expect("a picture");
    assert_eq!(covers.cover(COVER, &files).await.unwrap(), Some(first));
    assert_eq!(images.served.load(Ordering::SeqCst), 1);
    assert_eq!(covers.cover(NO_COVER, &files).await.unwrap(), None);
}
