//! Writes whose files are staged just before this computer comes to keep the
//! library.

use crate::{DbError, Originals, Schema, SchemaPart, Store};
use bae_util::test_files::TestFolder;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::io::DuplexStream;

/// A table whose rows each name a picture that the app made and the original
/// it came from.
const SCANS: SchemaPart = crate::SCANS_TABLE.synced(
    || {
        vec![coven::SyncedTable::new("scans", coven::RowIdentity::IndependentUuid)
            .file_column(coven::FileColumn::new("picture"))
            .file_column(coven::FileColumn::new("original"))]
    },
    || {
        vec![
            coven::Namespace::new("pictures", coven::Provenance::AppProvided, 1024 * 1024),
            coven::Namespace::new("originals", coven::Provenance::UserProvided, 1024 * 1024),
        ]
    },
);

/// The one scan that a test writes.
const SCAN: &str = "00000000-0000-4000-8000-000000000001";

static LIBRARY: Schema = Schema::new(&[&[SCANS]]);

/// The bytes of a picture whose first staging waits, after it began, until
/// this computer keeps the library.
struct HeldPicture {
    /// The first staging's source.
    held: std::sync::Mutex<Option<DuplexStream>>,
    stagings: AtomicUsize,
}

impl HeldPicture {
    /// The picture, and the other end of its first source: bytes go in there,
    /// and dropping it ends the source.
    fn new() -> (Arc<Self>, DuplexStream) {
        let (source, rest) = tokio::io::duplex(64);
        let held = std::sync::Mutex::new(Some(source));
        (Arc::new(Self { held, stagings: AtomicUsize::new(0) }), rest)
    }

    fn stage(&self, batch: &mut coven::WriteBatch<'_>) -> coven::FileId {
        self.stagings.fetch_add(1, Ordering::Relaxed);
        let bytes = match self.held.lock().unwrap().take() {
            Some(held) => coven::FileSource::Stream(Box::pin(held)),
            None => coven::FileSource::Bytes(b"a picture".to_vec()),
        };
        batch.put_file("pictures", bytes, coven::Place::Cloud)
    }
}

fn insert_scan(
    write: &crate::WriteContext<'_>,
    picture: coven::FileId,
    original: Option<coven::FileId>,
) -> Result<(), DbError> {
    write.sql.execute(
        "INSERT INTO scans (id, picture, original) VALUES (?1, ?2, ?3)",
        (SCAN, picture, original),
    )?;
    Ok(())
}

/// Have this computer keep the library, then let the staging of the picture
/// that waits for `rest` go on.
async fn keep_then_go_on(store: &Store, rest: DuplexStream) {
    store.setup_own_computer_storage(&|_| ()).await.expect("this computer keeps the library");
    drop(rest);
}

async fn scans(store: &Store) -> (i64, i64) {
    store
        .read(|read| {
            Ok(read.sql.query_row(
                "SELECT COUNT(picture), COUNT(original) FROM scans",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .await
        .unwrap()
}

/// The app's own bytes are staged again, and the row names them.
#[tokio::test]
async fn bytes_staged_before_the_setup_are_staged_again() {
    let (store, _dir) = crate::test_fixtures::temp_db(&LIBRARY).await;
    let (picture, rest) = HeldPicture::new();
    let staged = Arc::clone(&picture);

    let write = store.write_staged(
        move |batch| Ok::<_, DbError>(staged.stage(batch)),
        |write, file| insert_scan(&write, file, None),
    );
    let (written, ()) = tokio::join!(write, keep_then_go_on(&store, rest));

    written.expect("the second staging's write succeeds");
    assert_eq!(picture.stagings.load(Ordering::Relaxed), 2);
    assert_eq!(scans(&store).await, (1, 0));
    store.close().await.unwrap();
}

/// Write a scan with the person's own file, staged before the setup that the
/// write waits for. `before_setup` changes the folder that has the file first.
async fn write_with_an_original(
    store: &Store,
    dir: &TestFolder,
    before_setup: impl FnOnce(&TestFolder),
) -> Result<(), DbError> {
    let path = dir.write("scan.tiff", "the scan");
    let budget = store.test_sources().files().clone();
    let lease = crate::lease_one(&budget).await;
    let prepared = coven::prepare_user_file(&path, &lease, |_| ()).await.unwrap();
    drop(lease);
    let (picture, rest) = HeldPicture::new();

    let write = store.write_originals(
        Originals { namespace: "originals", files: vec![(prepared, coven::Place::Cloud)] },
        &budget,
        move |batch| Ok::<_, DbError>(picture.stage(batch)),
        |write, picture, originals| insert_scan(&write, picture, Some(originals[0])),
    );
    let setup = async {
        before_setup(dir);
        keep_then_go_on(store, rest).await;
    };
    let (written, ()) = tokio::join!(write, setup);
    written
}

/// The person's own file is read and staged again, and the row names it.
#[tokio::test]
async fn an_original_staged_before_the_setup_is_read_again() {
    let (store, dir) = crate::test_fixtures::temp_db(&LIBRARY).await;
    write_with_an_original(&store, &dir, |_| ())
        .await
        .expect("the second staging's write succeeds");
    assert_eq!(scans(&store).await, (1, 1));
    store.close().await.unwrap();
}

/// A file that changed before it was read again fails the write.
#[tokio::test]
async fn an_original_that_changed_before_the_setup_fails_the_write() {
    let (store, dir) = crate::test_fixtures::temp_db(&LIBRARY).await;
    let changed = |dir: &TestFolder| {
        dir.write("scan.tiff", "another scan");
    };
    let written = write_with_an_original(&store, &dir, changed).await;
    let Err(DbError::Coven(error)) = &written else { panic!("{written:?}") };
    assert!(
        matches!(**error, coven::CovenError::Database(coven::DbError::UserFileChanged { .. })),
        "{error:?}"
    );
    assert_eq!(scans(&store).await, (0, 0));
    store.close().await.unwrap();
}
