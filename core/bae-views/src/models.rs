//! The count lines under an artist's and a composer's name.

/// The line under an artist's name in a list, a detail or a search result: how
/// many albums credit the artist.
pub fn album_count_line(count: u64) -> bae_types::count_label::CountLabel {
    bae_types::count_label::CountLabel { key: "core.library.album_count".to_string(), count }
}

/// The line under a composer's name: how many works the composer is credited
/// on.
pub fn work_count_line(count: u64) -> bae_types::count_label::CountLabel {
    bae_types::count_label::CountLabel { key: "core.library.work_count".to_string(), count }
}
