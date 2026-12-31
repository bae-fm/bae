//! The catalogs' answers and pictures the identification tests serve.

use super::*;

pub(crate) fn discid_json(release_id: &str, group_id: &str, track_lengths: &[u64]) -> String {
    let mut release: serde_json::Value =
        serde_json::from_str(&mb_release_json(release_id, group_id, track_lengths))
            .expect("release fixture parses");
    release["media"][0]["discs"] = serde_json::json!([{ "id": FIXTURE_DISC_ID }]);
    serde_json::json!({ "releases": [release] }).to_string()
}

/// The same disc-ID answer for a release that prints a barcode. MusicBrainz
/// states a release's barcode on every answer that names it, so a disc-ID
/// result carries the code that pairs it with the Discogs record of the same
/// pressing.
pub(crate) fn discid_json_stating_barcode(
    release_id: &str,
    group_id: &str,
    track_lengths: &[u64],
    barcode: &str,
) -> String {
    let mut answer: serde_json::Value =
        serde_json::from_str(&discid_json(release_id, group_id, track_lengths))
            .expect("the disc ID fixture parses");
    answer["releases"][0]["barcode"] = serde_json::json!(barcode);
    answer.to_string()
}

/// `discid_json` for a release that carries `catalog_number`.
pub(crate) fn discid_json_with_catalog(
    release_id: &str,
    group_id: &str,
    track_lengths: &[u64],
    catalog_number: &str,
) -> String {
    let mut answer: serde_json::Value =
        serde_json::from_str(&discid_json(release_id, group_id, track_lengths))
            .expect("the disc ID fixture parses");
    answer["releases"][0]["label-info"] = serde_json::json!([{ "catalog-number": catalog_number }]);
    answer.to_string()
}

/// [`discogs_release_json`] with a second track, which the folder's two
/// files make.
pub(crate) fn two_track_discogs_release(release_id: &str) -> String {
    let mut release: serde_json::Value =
        serde_json::from_str(&bae_catalogs::test_releases::discogs_release_json(release_id))
            .expect("the Discogs release fixture parses");
    release["tracklist"].as_array_mut().expect("a tracklist").push(serde_json::json!({
        "position": "2", "title": "Track 2", "duration": "0:01", "type_": "track", "artists": []
    }));
    release.to_string()
}

/// A small PNG, which is what an image host serves.
pub(crate) fn cover_png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(16, 16)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("the test cover encodes");
    bytes.into_inner()
}

/// A Disc ID answered by two pressings of the album the folder holds, so the
/// run offers both and picks neither. The first states a disambiguation, and
/// its own page adds a recording's producer.
pub(crate) async fn two_pressings_fixture(name: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::new(name).await;
    let dir = fixture.disc_id_candidate("Album");
    route_two_pressings(&fixture, fixture.probed_total_ms(&dir));
    (fixture, dir)
}

/// The routes of [`two_pressings_fixture`], for any fixture.
pub(crate) fn route_two_pressings(fixture: &Fixture, probed: u64) {
    let pressing = |release_id: &str, country: &str| {
        let mut release: serde_json::Value =
            serde_json::from_str(&mb_release_json(release_id, "rg-disc", &[probed, 0])).unwrap();
        release["media"][0]["discs"] = serde_json::json!([{ "id": FIXTURE_DISC_ID }]);
        release["country"] = serde_json::json!(country);
        release
    };
    let mut first = pressing("mb-disc-de", "DE");
    first["disambiguation"] = serde_json::json!("club edition");
    let second = pressing("mb-disc-gb", "GB");
    let mut document = first.clone();
    document["media"][0]["tracks"][0]["recording"] = serde_json::json!({
        "relations": [{
            "target-type": "artist",
            "type": "producer",
            "artist": { "id": "mb-producer", "name": "Producer Name" },
        }],
    });
    fixture.provider.route(
        "/discid/",
        200,
        serde_json::json!({ "releases": [first, second.clone()] }).to_string(),
    );
    fixture.provider.route("/release/mb-disc-de?", 200, document.to_string());
    fixture.provider.route("/release/mb-disc-gb?", 200, second.to_string());
    fixture.provider.route(
        "/release-group/rg-disc?",
        200,
        serde_json::json!({
            "id": "rg-disc", "title": "Album", "first-release-date": "1981", "relations": []
        })
        .to_string(),
    );
}
