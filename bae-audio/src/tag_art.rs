//! The pictures an audio file's tags embed.

use bae_util::content_type::ContentType;
use lofty::file::TaggedFile;
use lofty::picture::PictureType;
use lofty::prelude::*;
use lofty::tag::Tag;

/// The tag a file's other tags defer to: its format's own, else the first it
/// carries.
pub fn primary_tag(tagged: &TaggedFile) -> Option<&Tag> {
    tagged.primary_tag().or_else(|| tagged.first_tag())
}

/// One picture a tag embeds, in a format a cover can be made from.
#[derive(Debug, Clone, PartialEq)]
pub struct TagPicture {
    pub data: Vec<u8>,
    pub content_type: ContentType,
    /// What the tag says the picture shows.
    pub picture_type: PictureType,
}

/// Every picture `tag` embeds in a format a cover can be made from, in the
/// tag's order.
pub fn tag_pictures(tag: &Tag) -> Vec<TagPicture> {
    tag.pictures()
        .iter()
        .filter_map(|picture| {
            let content_type = picture.mime_type().and_then(image_content_type)?;
            Some(TagPicture {
                data: picture.data().to_vec(),
                content_type,
                picture_type: picture.pic_type(),
            })
        })
        .collect()
}

/// The content type of a picture a tag names `mime`, when a cover can be made
/// from it.
pub fn image_content_type(mime: &lofty::picture::MimeType) -> Option<ContentType> {
    let content_type = ContentType::from_mime(mime.as_str());
    content_type.is_supported_cover().then_some(content_type)
}

#[cfg(test)]
#[path = "tag_art_tests.rs"]
mod tests;
