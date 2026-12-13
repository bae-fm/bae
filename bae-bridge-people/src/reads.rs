//! The person, composer and work pages' reads.

pub mod artist_search;
pub mod composer_page;
pub mod person_albums;
pub mod person_members;
pub mod person_page;
pub mod person_pictures;
pub mod person_text;
pub mod work_page;
pub mod work_rows;

/// A person's image at the version a row read; `None` when the person has
/// none.
fn person_image(
    person_id: String,
    version: Option<String>,
) -> Option<bae_bridge_shared::BridgeImageRef> {
    bae_records::person_image_ref(&person_id, version)
}
