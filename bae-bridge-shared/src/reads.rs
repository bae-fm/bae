//! Fragments that more than one area reads.

pub mod album_card;
pub mod person_rows;
pub mod work_rows;

/// A person's image at the version a row read, or `None` when the person has no image.
pub fn person_image(person_id: String, version: Option<String>) -> Option<crate::BridgeImageRef> {
    bae_records::person_image_ref(&person_id, version)
}
