//! The fragments that more than one area reads, and how more than one area's
//! read answers from its rows.

pub mod album_card;
pub mod current_track;
pub mod name_order;
pub mod person_rows;
pub(crate) mod playlist_order;
pub mod work_rows;

/// A person's image at the version a row read, or `None` when the person has no image.
pub fn person_image(person_id: String, version: Option<String>) -> Option<crate::BridgeImageRef> {
    bae_records::person_image_ref(&person_id, version)
}

/// What one item of the library lists, from the `rows` of an outer join from the
/// item, each converted: `None` when there are no rows, as the library holds no
/// such item. An item that lists nothing gives one row with no value.
pub fn listed_under_item<T, U, E>(
    rows: impl IntoIterator<Item = Option<T>>,
    convert: impl FnMut(T) -> Result<U, E>,
) -> Result<Option<Vec<U>>, E> {
    let mut rows = rows.into_iter().peekable();
    if rows.peek().is_none() {
        return Ok(None);
    }
    rows.flatten().map(convert).collect::<Result<_, E>>().map(Some)
}
