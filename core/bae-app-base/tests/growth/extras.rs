//! What the library keeps of its releases and people beside the rows that a
//! fixture of records writes: pictures, a CUE sheet, a release with no track,
//! uploads that wait and a save preset.

use crate::library::{person, Holds};
use bae_catalogs::person_fill::{BioSource, FilledBio, FilledText};
use bae_catalogs::remote_image::CoverImageType;
use bae_local_cache::tiles::PictureTiles;
use bae_records::records::{file_writes, image_writes};
use bae_records::test_fixtures::audio::flac_file;
use bae_records::test_fixtures::bulk_library;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::long_release::MANY_CREDITS_RELEASE;
use bae_records::{
    DocumentKind, NewEmbeddedPicture, NewEmbeddedPreview, NewReleaseFile, NewReleasePreview,
    Records, ReleaseFileRole,
};
use bae_store::{DbError, Store};
use bae_util::content_type::ContentType;
use bae_util::test_files::TestFolder;
use bae_util::test_ids::test_uuid;
use std::io::Cursor;

/// The language of the text that the named person keeps.
pub(crate) const LANGUAGE: &str = "en";

/// Another name of the named person.
pub(crate) const OTHER_NAME: &str = "Other Name";

/// The picture whose tiles the library keeps.
pub(crate) const TILED: &str = "a tiled picture";

/// How many bytes of tiles the library keeps: more than those of [`TILED`].
const ROOM_FOR_TILES: u64 = 1024 * 1024;

/// What the library minted for the rows it was given.
pub(crate) struct Minted {
    /// The other picture that the named person keeps.
    pub(crate) person_picture: String,
    pub(crate) preset: String,
}

/// The release that has no track.
pub(crate) fn trackless_release() -> String {
    test_uuid("trackless release")
}

/// The CUE sheet of the named release, which cuts each of its tracks from a
/// file of its own.
pub(crate) fn sheet() -> String {
    test_uuid("sheet")
}

/// The line of [`sheet`] that names the file of track `number`.
pub(crate) fn sheet_line(number: usize) -> String {
    format!("{number}.flac")
}

/// The name of the audio file of the named release that no track plays from.
pub(crate) const UNPLAYED: &str = "unplayed.flac";

/// The audio file of the named release that no track plays from.
pub(crate) fn unplayed_file() -> String {
    test_uuid(UNPLAYED)
}

/// Image `number` of the named release's files.
pub(crate) fn image_file(number: usize) -> String {
    test_uuid(&format!("image {number}"))
}

/// The picture that a tag of the named release's files has.
pub(crate) fn embedded_picture() -> String {
    test_uuid("embedded picture")
}

/// The hash of [`embedded_picture`].
pub(crate) fn embedded_hash() -> String {
    bae_util::fs::hash_bytes(b"embedded picture")
}

/// The text that a catalog gave for the named person.
pub(crate) fn texts() -> Vec<FilledText> {
    let bio = FilledBio { text: "A bio.".to_string(), source: BioSource::Discogs };
    vec![FilledText { language: LANGUAGE.to_string(), bio: Some(bio), links: Vec::new() }]
}

/// Release `number` of the library's albums, for the releases whose files wait
/// to upload: each tenth one.
pub(crate) fn uploading_release(number: usize) -> String {
    bulk_library::release_id(number as u64 * 10 + 5)
}

/// Write the rows to a library that holds `holds`, whose named release has
/// `tracks`.
pub(crate) async fn write(
    store: &Store,
    records: &Records,
    files: &TestFolder,
    holds: Holds,
    tracks: &[String],
) -> Minted {
    let album = test_uuid("trackless album");
    RecordsFixture::new()
        .album(&album, "Trackless Album", None, &[])
        .release(&album, &trackless_release())
        .write(records)
        .await;
    release_files(store, records, files, tracks).await;
    uploads(store, records, files, holds).await;
    pictures(store, records).await;
    let person_picture = records
        .keep_person_picture(&person(), picture(image::ImageFormat::Jpeg), None)
        .await
        .unwrap();
    let preset = bae_preferences::PreferencesRow::new(store.clone())
        .add_new_save_preset(
            std::sync::Arc::new(coven::UuidIds),
            bae_preferences::Numerals::from_zero_digit("0").unwrap(),
        )
        .await
        .unwrap();
    Minted { person_picture, preset }
}

/// The bytes of a picture in `format`.
pub(crate) fn picture(format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(64, 64).write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

/// The files of the named release beside those that its `tracks` play from: a
/// CUE sheet that cuts each track, an image for each track, and an audio file
/// and a text that no track plays from.
async fn release_files(store: &Store, records: &Records, files: &TestFolder, tracks: &[String]) {
    let original = files.write("release file", "a file");
    let file = |id: String, name: &str, content_type, role| {
        let now = store.now_utc();
        let row = NewReleaseFile::new(MANY_CREDITS_RELEASE, name, content_type, role, id, now);
        (row, original.clone())
    };
    let mut kept = vec![
        file(sheet(), "sheet.cue", ContentType::PlainText, ReleaseFileRole::TrackSheet),
        file(
            test_uuid("notes"),
            "notes.txt",
            ContentType::PlainText,
            ReleaseFileRole::Document(DocumentKind::Text),
        ),
        (flac_file(MANY_CREDITS_RELEASE, UNPLAYED, None, store.now_utc()), original.clone()),
    ];
    kept.extend((0..tracks.len()).map(|number| {
        let name = format!("image {number}.jpg");
        file(image_file(number), &name, ContentType::Jpeg, ReleaseFileRole::Artwork)
    }));
    records.insert_files_for_test(kept).await.unwrap();
    let tracks = tracks.to_vec();
    store
        .write(move |sql| {
            for (number, track) in tracks.iter().enumerate() {
                file_writes::insert_carved_track_row(&sql, track, &sheet(), &sheet_line(number))?;
            }
            Ok::<_, DbError>(())
        })
        .await
        .unwrap();
}

/// Each [`uploading_release`] of the library, waiting to upload its one file.
async fn uploads(store: &Store, records: &Records, files: &TestFolder, holds: Holds) {
    let original = files.write("upload", "a file");
    let releases: Vec<String> = (0..holds.albums / 10).map(uploading_release).collect();
    let file = |release: &String| {
        let row = NewReleaseFile::new(
            release,
            "upload",
            ContentType::OctetStream,
            ReleaseFileRole::Other,
            test_uuid(&format!("upload {release}")),
            store.now_utc(),
        );
        (row, original.clone())
    };
    records.insert_files_for_test(releases.iter().map(file).collect()).await.unwrap();
    for release in releases {
        bae_transfers::storage_moves::move_release_to_cloud(store, release).await.unwrap();
    }
}

/// The preview of an image of the named release, the picture that a tag of its
/// files has, and the tiles of a picture that the viewer showed.
async fn pictures(store: &Store, records: &Records) {
    preview(store, image_file(0)).await;
    let tagged = embedded(embedded_picture(), MANY_CREDITS_RELEASE, Vec::new());
    records.write_embedded_picture_for_test(tagged).await.unwrap();
    keep_tiles(&tile_cache(store, ROOM_FOR_TILES), TILED).await;
}

/// Store the preview of the release file `file`.
pub(crate) async fn preview(store: &Store, file: String) {
    let preview = NewReleasePreview {
        release_file_id: file,
        bytes: b"a preview".to_vec(),
        content_type: ContentType::Jpeg,
    };
    let staged = preview.clone();
    store
        .write_staged(
            move |batch| Ok::<_, DbError>(image_writes::stage_preview(batch, &staged)),
            move |sql, file| image_writes::insert_preview_row(&sql, &preview, &file),
        )
        .await
        .unwrap();
}

/// The picture `id` in the tags of the audio files `files` of `release`.
pub(crate) fn embedded(id: String, release: &str, files: Vec<String>) -> NewEmbeddedPicture {
    NewEmbeddedPicture {
        id,
        release_id: release.to_string(),
        hash: embedded_hash(),
        position: 0,
        picture_type: CoverImageType::Front,
        original: b"embedded picture".to_vec(),
        original_content_type: ContentType::Jpeg,
        preview: NewEmbeddedPreview::Original,
        release_file_ids: files,
    }
}

/// The cache of tiles of the library in `store`, which keeps at most `budget`
/// bytes.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub(crate) fn tile_cache(store: &Store, budget: u64) -> PictureTiles {
    PictureTiles::for_test_within(
        budget,
        store.clone(),
        bae_diagnostics::Diagnostics::noop(),
        tokio::runtime::Handle::current(),
    )
}

/// Keep the tiles of the picture `identity` in `tiles`, which cuts them unless
/// it has them.
pub(crate) async fn keep_tiles(tiles: &PictureTiles, identity: &str) {
    let opened = Cursor::new(picture(image::ImageFormat::Png));
    tiles.pyramid(identity, move || async move { Ok(Box::new(opened) as _) }).await.unwrap();
}
