//! Mac import's reads: the SQL of its screens over the import domain's
//! fragments, with the record each read generates for the app.

pub mod cover_gallery;
pub mod first_identifying;
pub mod folder_images;
pub mod folder_scans;
pub mod identify_state;
pub mod invalid_folder;
pub mod key_at;
pub mod list_status;
pub mod pane;
pub mod release_beside;
pub mod reveal;
pub mod selected_rows;
pub mod shown_releases;
pub mod typed_search;
pub mod view_change;

#[cfg(test)]
mod test_support;
