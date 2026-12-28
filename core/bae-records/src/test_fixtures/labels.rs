//! A library of one release, and how a test writes, adds and reads back the
//! labels that release names.

use crate::records::label_resolution::{pressing_write, write_release_labels_on, LabelRow};
use crate::{DbAlbum, DbRelease, IdentityWriteError, PressingParts, Records};
use bae_store::Store;
use bae_types::pressing::ReleaseLabel;
use bae_util::timestamp::StoredTimestamp as _;

pub const RELEASE: &str = "5d1c2c9e-4f0b-4a43-9a51-0e6c1d3b7a10";

/// A database on `schema` holding one album and its release, `RELEASE`.
pub async fn library(
    schema: &'static bae_store::Schema,
) -> (bae_store::Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = bae_store::test_fixtures::temp_db(schema).await;
    let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
    let release = DbRelease::new_test(&album.id, RELEASE);
    super::test_records(&db)
        .insert_album_with_release_and_tracks(&album, &[], &release, &[], &[], &[])
        .await
        .unwrap();
    (db, tmp)
}

pub fn label(name: Option<&str>, number: Option<&str>) -> ReleaseLabel {
    ReleaseLabel::new(name.map(str::to_string), number.map(str::to_string)).unwrap()
}

pub fn with_ids(
    label: ReleaseLabel,
    musicbrainz: Option<&str>,
    discogs: Option<&str>,
) -> ReleaseLabel {
    label.with_ids(musicbrainz.map(str::to_string), discogs.map(str::to_string))
}

/// Import a release of its own naming the label `name`, with the catalog ids
/// given, as an import makes a label, and return the library label it names.
pub async fn add_label(
    db: &Store,
    name: &str,
    musicbrainz: Option<&str>,
    discogs: Option<&str>,
) -> String {
    let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
    let mut release =
        DbRelease::new_test(&album.id, &coven::IdSource::new_id(&coven::UuidIds).to_string());
    release.pressing.typed.labels = vec![with_ids(label(Some(name), None), musicbrainz, discogs)];
    super::test_records(db)
        .insert_album_with_release_and_tracks(&album, &[], &release, &[], &[], &[])
        .await
        .unwrap();
    let statement = crate::records::label_resolution::LabelOfReleaseParams { release: release.id };
    let placed = db.read_row(statement).await.unwrap();
    placed.label_id.expect("the release's label row names a label")
}

/// Write the label `id`, named `name`, with the Discogs id `discogs`, as another
/// device's write of it arrives, which gives no heed to the labels that hold the
/// id here.
pub async fn plant_label(store: &Store, id: &str, name: &str, discogs: &str) {
    let (id, name, discogs) = (id.to_string(), name.to_string(), discogs.to_string());
    let now = store.now_utc().to_rfc3339();
    store
        .write(move |sql| {
            crate::records::label_resolution::insert_label_for_test(
                &sql, &id, &name, &discogs, &now,
            )
        })
        .await
        .unwrap();
}

/// Write `RELEASE`'s labels as an edit would.
pub async fn write(store: &Store, labels: Vec<ReleaseLabel>) -> Result<(), IdentityWriteError> {
    let pressing = bae_types::pressing::Pressing {
        typed: bae_types::pressing::TypedPressing { labels: labels.clone(), ..Default::default() },
        ..bae_types::pressing::Pressing::blank()
    };
    let parts = PressingParts::new(&coven::UuidIds, store.now_utc(), &pressing);
    store
        .write(move |sql| write_release_labels_on(&sql, RELEASE, &labels, &pressing_write(&parts)))
        .await
}

/// The label each of `RELEASE`'s label rows names, as stored, with its number.
pub async fn placed(db: &Store) -> Vec<(Option<String>, Option<String>)> {
    let statement = crate::records::label_resolution::PlacedLabelsOfReleaseParams {
        release: RELEASE.to_string(),
    };
    let rows = db.read_rows(statement).await.unwrap();
    rows.into_iter().map(|row| (row.label_id, row.catalog_number)).collect()
}

pub async fn stored_label(db: &Store, id: &str) -> LabelRow {
    let id = id.to_string();
    db.read(move |sql| {
        let statement = crate::records::label_resolution::OneLabelParams { label: id };
        Ok(bae_store::statement_row(&sql, &statement)?.held.into_row())
    })
    .await
    .unwrap()
}

/// The labels `RELEASE` reads with, as the library shows them.
pub async fn read_labels(records: &Records) -> Vec<ReleaseLabel> {
    records.find_release_by_id(RELEASE).await.unwrap().unwrap().pressing.typed.labels
}

pub fn ids_of(rows: &[(Option<String>, Option<String>)]) -> Vec<Option<&str>> {
    rows.iter().map(|(id, _)| id.as_deref()).collect()
}
