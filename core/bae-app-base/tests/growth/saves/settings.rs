//! The saves of this device's settings, and of the pictures that bae keeps in
//! its cache.

use crate::extras::{keep_tiles, tile_cache, TILED};
use crate::library::GrownLibrary;
use bae_preferences::{
    NamePattern, NamePiece, Numerals, PreferencesRow, SaveFilenameValue, SaveFolderValue,
};

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    preferences(library).await;
    cached(library).await;
}

/// The person changing a setting, the patterns of the names of the files that
/// they save, and the formats.
async fn preferences(library: &GrownLibrary) {
    let row = PreferencesRow::new(library.store.clone());
    row.set_save_embed_cover(false).await.unwrap();
    let text = || " - ".to_string();
    let filename = [NamePiece::Text(text()), NamePiece::Value(SaveFilenameValue::Title)];
    row.set_save_filename_pattern(NamePattern::new(filename.into())).await.unwrap();
    let folder = [NamePiece::Value(SaveFolderValue::Album), NamePiece::Text(text())];
    row.set_save_folder_pattern(NamePattern::new(folder.into())).await.unwrap();
    let numerals = Numerals::from_zero_digit("0").unwrap();
    let ids = std::sync::Arc::new(coven::UuidIds);
    let added = row.add_new_save_preset(ids, numerals).await.unwrap();
    let settings = bae_preferences::save_settings(&library.store).await.unwrap();
    let preset = settings.presets.into_iter().find(|preset| preset.id == added).unwrap();
    row.set_last_save_preset(preset).await.unwrap();
}

/// The viewer showing a picture again, and another whose tiles leave no room for
/// the first one's; a catalog's image fetched again; and the person clearing the
/// cache.
async fn cached(library: &GrownLibrary) {
    let store = &library.store;
    let tiles = tile_cache(store, 1);
    for picture in [TILED, "another tiled picture", "another tiled picture"] {
        keep_tiles(&tiles, picture).await;
    }
    let images = bae_local_cache::images::RemoteImageCache::for_test(
        bae_util::http::Http::for_test(),
        store.clone(),
        bae_diagnostics::Diagnostics::noop(),
    );
    for _ in 0..2 {
        images.put_for_test("https://covers.test/kept", b"an image").await;
    }
    tiles.clear().await.unwrap();
}
