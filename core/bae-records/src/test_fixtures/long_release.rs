//! A release long enough that a read going over every file or credit once for
//! each track shows in its work.

use super::library::RecordsFixture;
use super::test_records;
use bae_types::credit_role::{CreditRoleKind, CreditedAs};

/// The album of the release [`write_long_release`] writes.
pub const MANY_CREDITS_ALBUM: &str = "c9e3a7f4-5d61-4e8a-9f20-000000000001";
/// The release [`write_long_release`] writes.
pub const MANY_CREDITS_RELEASE: &str = "c9e3a7f4-5d61-4e8a-9f20-000000000002";

fn long_id(kind: u32, number: u32) -> String {
    format!("c9e3a7f4-5d61-4e8a-9f20-{kind:04}{number:08}")
}

/// Write into `db` a release of `count` tracks, each with its own audio file
/// under `tmp`, a performer of its own and a work of its own.
pub async fn write_long_release(
    db: &bae_store::Store,
    tmp: &bae_util::test_files::TestFolder,
    count: u32,
) {
    let tracks: Vec<(String, String)> =
        (0..count).map(|number| (long_id(1, number), format!("Track Title {number}"))).collect();
    let titled: Vec<(&str, &str)> =
        tracks.iter().map(|(id, title)| (id.as_str(), title.as_str())).collect();
    let mut fixture = RecordsFixture::new();
    for number in 0..count {
        fixture = fixture.artist(&long_id(2, number), &format!("Performer Name {number}"));
    }
    fixture = fixture
        .album(MANY_CREDITS_ALBUM, "Album Title", None, &[&long_id(2, 0)])
        .release(MANY_CREDITS_ALBUM, MANY_CREDITS_RELEASE)
        .tracks(MANY_CREDITS_RELEASE, &titled);
    for number in 0..count {
        let track = long_id(1, number);
        let work = long_id(3, number);
        fixture = fixture
            .track_role(
                &long_id(4, number),
                &track,
                &long_id(2, number),
                (
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    CreditedAs::of(CreditRoleKind::Arranger),
                ),
            )
            .work(&work, &format!("Work Title {number}"))
            .performs(&track, &work);
    }
    let records = test_records(db);
    fixture.write(&records).await;
    for (track, _) in &tracks {
        super::audio::store_audio(&records, tmp, MANY_CREDITS_RELEASE, track, false).await;
    }
}
