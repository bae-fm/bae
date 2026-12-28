//! The saves of the pages of what the library lacks: a read of an album and of a work that
//! fails and is tried again, and what bae then keeps of each.

use crate::library::GrownLibrary;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::credits::ArtistCredit;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority};
use bae_catalogs::source_release::{PartDirection, SourceWork, SourceWorkEvent};
use bae_records::test_fixtures::test_records;
use bae_types::credit_role::{CreditRoleKind, CreditedAs};

const ALBUM: &str = "0c4a9f9c-1111-4222-8333-944455556666";
const RELEASE: &str = "0c4a9f9c-7777-4222-8333-944455556666";
const WORK: &str = "0c4a9f9c-2222-4222-8333-944455556666";

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let records = &test_records(&library.store);
    records.fail_and_retry_lacked_album_for_test(ALBUM).await.unwrap();
    let fakes = FakeCatalogs::offline();
    let mut release = bae_catalogs::test_releases::mb_release_with_works(
        RELEASE,
        "lacked",
        &["Track One"],
        &[1_000],
    );
    release["release-group"] = serde_json::json!({ "id": ALBUM, "title": "Album Title" });
    release["media"][0]["tracks"][0]["recording"]["relations"][1]["work"]["relations"] = serde_json::json!([{
        "target-type": "artist",
        "type": "composer",
        "artist": { "id": "lacked-composer", "name": "Composer Name" },
    }]);
    fakes.seed_musicbrainz_release(RELEASE, release.to_string());
    let releases = serde_json::json!({
        "release-count": 1,
        "releases": [{ "id": RELEASE, "status": "Official" }],
    });
    fakes.seed_group_releases(ALBUM, 0, releases.to_string());
    let group = serde_json::json!({ "id": ALBUM, "title": "Album Title" });
    fakes.seed_musicbrainz_release_group(ALBUM, group.to_string());
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    let release = session.read_listed_album(&ListedAlbumKey::of(ALBUM), class).await.unwrap();
    records.save_lacked_album(ALBUM, release).await.unwrap();

    records.fail_and_retry_lacked_work_for_test(WORK).await.unwrap();
    let work = |id: &str, events| SourceWork {
        musicbrainz_work_id: id.to_string(),
        title: "Work Title".to_string(),
        disambiguation: None,
        work_type: Some("Suite".to_string()),
        events,
    };
    let events = vec![
        SourceWorkEvent::Credit {
            artist: ArtistCredit::named("Composer Name"),
            role: CreditedAs::of(CreditRoleKind::Composer),
        },
        SourceWorkEvent::Part { direction: PartDirection::Forward, work: work("part", Vec::new()) },
    ];
    records.save_lacked_work(WORK, work(WORK, events)).await.unwrap();
}
