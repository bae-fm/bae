//! What bae reads the page of an album, and of a work, that the library lacks from, as the
//! catalogs state each.

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::credits::ArtistCredit;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority};
use bae_catalogs::source_release::{PartDirection, SourceRelease, SourceWork, SourceWorkEvent};
use bae_types::credit_role::{CreditRoleKind, CreditedAs};

/// The release `release` that bae reads the page of the album `album` from: `tracks` tracks,
/// each with a composer and a work that has a writer. One artist composes and one writes, on
/// every track, so a longer release adds no artist to the library.
pub(crate) async fn release_of(album: &str, release: &str, tracks: usize) -> SourceRelease {
    let titles: Vec<String> = (1..=tracks).map(|number| format!("Track Title {number}")).collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    let mut document = bae_catalogs::test_releases::mb_release_with_works(
        release,
        album,
        &titles,
        &vec![1_000; tracks],
    );
    document["release-group"] = serde_json::json!({ "id": album, "title": "Album Title" });
    let composer =
        serde_json::json!({ "id": format!("{album}-composer"), "name": "Composer Name" });
    let writer = serde_json::json!({ "id": format!("{album}-writer"), "name": "Writer Name" });
    for track in document["media"][0]["tracks"].as_array_mut().expect("the release has tracks") {
        let relations = &mut track["recording"]["relations"];
        relations[0]["artist"] = composer.clone();
        relations[1]["work"]["relations"] = serde_json::json!([{
            "target-type": "artist",
            "type": "composer",
            "artist": writer,
        }]);
    }

    let fakes = FakeCatalogs::offline();
    fakes.seed_musicbrainz_release(release, document.to_string());
    let releases = serde_json::json!({
        "release-count": 1,
        "releases": [{ "id": release, "status": "Official" }],
    });
    fakes.seed_group_releases(album, 0, releases.to_string());
    let group = serde_json::json!({ "id": album, "title": "Album Title" });
    fakes.seed_musicbrainz_release_group(album, group.to_string());
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    session.read_listed_album(&ListedAlbumKey::of(album), class).await.unwrap()
}

/// The work `id` as MusicBrainz states it, with a composer and `parts` parts.
pub(crate) fn work_of(id: &str, parts: usize) -> SourceWork {
    let work = |id: String, events| SourceWork {
        musicbrainz_work_id: id,
        title: "Work Title".to_string(),
        disambiguation: None,
        work_type: Some("Suite".to_string()),
        events,
    };
    let composer = SourceWorkEvent::Credit {
        artist: ArtistCredit::named("Composer Name"),
        role: CreditedAs::of(CreditRoleKind::Composer),
    };
    let parts = (1..=parts).map(|number| SourceWorkEvent::Part {
        direction: PartDirection::Forward,
        work: work(format!("{id}-part-{number}"), Vec::new()),
    });
    work(id.to_string(), std::iter::once(composer).chain(parts).collect())
}
