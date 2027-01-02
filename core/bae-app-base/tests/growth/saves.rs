//! The saves that the check of the writes runs on each library: one more of each
//! thing the library has, and what a person does to one.

mod files;
mod import;
mod lacked;
mod members;
mod people;
mod playback;
mod releases;
mod runs;
mod settings;
pub(crate) mod transfers;

use crate::library::GrownLibrary;
pub(crate) use files::cover;

/// Run each of the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let folders = &library.folders.library;
    let artist = library.holds.albums / 10;
    // Each in a box, since together they are larger than a thread's stack.
    Box::pin(files::save(folders)).await;
    Box::pin(runs::save(folders, artist)).await;
    Box::pin(import::save(folders, artist)).await;
    Box::pin(members::save(library)).await;
    Box::pin(playback::save(library)).await;
    Box::pin(settings::save(library)).await;
    Box::pin(transfers::save(library)).await;
    Box::pin(people::save(library)).await;
    Box::pin(lacked::save(library)).await;
    Box::pin(releases::save(library)).await;
}
