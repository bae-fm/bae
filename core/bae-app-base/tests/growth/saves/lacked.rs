//! The saves of the pages of what the library lacks: a read of an album and of a work that
//! fails and is tried again, and what bae then keeps of each.

use crate::lacked_sources::{release_of, work_of};
use crate::library::GrownLibrary;
use bae_records::test_fixtures::test_records;

// A save writes nothing for an id whose page bae keeps, so none of these is the id of a page
// that the library has.
const ALBUM: &str = "0c4a9f9c-1111-4222-8333-944455556666";
const RELEASE: &str = "0c4a9f9c-7777-4222-8333-944455556666";
const WORK: &str = "0c4a9f9c-2222-4222-8333-944455556666";

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let records = &test_records(&library.store);
    records.fail_and_retry_lacked_album_for_test(ALBUM).await.unwrap();
    let release = release_of(ALBUM, RELEASE, 1).await;
    records.save_lacked_album(ALBUM, release).await.unwrap();

    records.fail_and_retry_lacked_work_for_test(WORK).await.unwrap();
    records.save_lacked_work(WORK, work_of(WORK, 1)).await.unwrap();
}
