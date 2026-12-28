//! The folders to import of the library: one that the reads name, among
//! others at each point that a folder to import reaches.

use crate::library::{folder_file, Holds, FOLDER};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::records::MetadataRef;
use bae_import::folder_scanner::{CandidateFile, FileRole, ScanItem, ScannedFile};
use bae_import::ReleaseLink;
use bae_import_tables::test_library as import;
use bae_store::Store;

/// The catalog's id of the album that the named folder is linked to, and of
/// the release that its identification found.
pub(crate) const LINKED: &str = "mb-linked";

/// The watched folder's scans: as many folders as the library has albums, ten
/// to an artist's folder, and the named one, with the hash of its files.
pub(crate) async fn folders(store: &Store, holds: Holds) -> (import::Library, String) {
    let library = import::Library::on(store.clone()).await;
    library
        .write(library.scan_batch((0..holds.albums).map(|number| (other_folder(number), None))))
        .await;
    for artist in 0..holds.albums / 10 {
        let of_artist = |number: usize| other_folder(artist * 10 + number);
        library.write(states(&library, artist, of_artist)).await;
    }

    let mut named = library.candidate(FOLDER);
    named.files.files = (0..holds.tracks)
        .map(|number| CandidateFile {
            file: ScannedFile::new(
                named.path.join(folder_file(number)),
                folder_file(number),
                1_000,
                1,
            )
            .with_test_flac_audio(),
            role: FileRole::Audio,
        })
        .collect();
    let content_hash = named.files.content_hash();
    library.write(library.store(ScanItem::Valid(named.clone()), None)).await;
    import::store_verdict(store, &named, import::verdict(LINKED, None)).await;
    let album = MetadataRef::new(Catalog::MusicBrainz, LINKED.to_string()).unwrap();
    let link = ReleaseLink::Album(bae_identify::AlbumLink::new([album]).unwrap());
    library.tables().replace_link(&content_hash, Some(&link), &[]).await.unwrap();
    (library, content_hash)
}

/// Folder `number` of the others.
pub(crate) fn other_folder(number: usize) -> String {
    format!("Artist {:03}/Album {number:04}", number / 10)
}

/// Which of an artist's ten folders is combined with the next one.
pub(crate) const COMBINED: usize = 1;
/// Which of them is being identified.
pub(crate) const IDENTIFYING: usize = 3;
/// Which of them failed to import.
pub(crate) const FAILED_IMPORT: usize = 6;
/// Which of them failed validation.
pub(crate) const INVALID: usize = 8;

/// The grouping that combines the folders of artist `artist`.
pub(crate) fn grouping(artist: usize) -> String {
    format!("{artist}")
}

/// What an artist's ten folders, which `folder` names, reach: each point of an
/// import that the list shows, with two folders that wait.
fn states(
    library: &import::Library,
    artist: usize,
    folder: impl Fn(usize) -> String,
) -> import::Write {
    library.identifying(&folder(IDENTIFYING), "running")
        + library.found(&folder(4), 1, import::FITS)
        + library.linked(&folder(4))
        + library.importing(&folder(5), "reading_files")
        + library.import_failed(&folder(FAILED_IMPORT))
        + library.skip(&folder(7))
        + library.scan_invalid(&folder(INVALID), None)
        + library.combine(&[&folder(COMBINED), &folder(COMBINED + 1)], &grouping(artist))
}
