use super::*;
use lofty::picture::{MimeType, Picture};

#[test]
fn image_content_type_maps_known_and_rejects_non_images() {
    use lofty::picture::MimeType;
    assert_eq!(image_content_type(&MimeType::Jpeg), Some(ContentType::Jpeg));
    assert_eq!(image_content_type(&MimeType::Png), Some(ContentType::Png));
    assert_eq!(image_content_type(&MimeType::Gif), Some(ContentType::Gif));
    assert_eq!(image_content_type(&MimeType::Bmp), None);
    // WebP reaches us only as Unknown — lofty has no WebP variant.
    assert_eq!(
        image_content_type(&MimeType::Unknown("image/webp".to_string())),
        Some(ContentType::Webp)
    );
    // A non-image Unknown mime is rejected.
    assert_eq!(
        image_content_type(&MimeType::Unknown("application/octet-stream".to_string())),
        None
    );
    // A non-image known variant is rejected too.
    assert_eq!(image_content_type(&MimeType::Tiff), None);
}

fn picture(picture_type: PictureType, mime: MimeType, data: &[u8]) -> Picture {
    Picture::unchecked(data.to_vec()).pic_type(picture_type).mime_type(mime).build()
}

#[test]
fn tag_pictures_returns_the_supported_pictures_in_tag_order_with_their_types() {
    let mut tag = Tag::new(lofty::tag::TagType::Id3v2);
    tag.push_picture(picture(PictureType::CoverBack, MimeType::Png, b"back"));
    tag.push_picture(picture(PictureType::CoverFront, MimeType::Jpeg, b"front"));
    tag.push_picture(picture(PictureType::Other, MimeType::Bmp, b"bmp"));

    assert_eq!(
        tag_pictures(&tag),
        vec![
            TagPicture {
                data: b"back".to_vec(),
                content_type: ContentType::Png,
                picture_type: PictureType::CoverBack,
            },
            TagPicture {
                data: b"front".to_vec(),
                content_type: ContentType::Jpeg,
                picture_type: PictureType::CoverFront,
            },
        ]
    );
}
