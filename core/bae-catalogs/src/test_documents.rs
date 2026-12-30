//! Catalog documents the catalog model's tests and the stored release's tests
//! read: what each catalog would answer for one imaginary release.

use crate::catalog::LookupCatalog;
use crate::payloads::ReleasePayloads;
use crate::records::{LookupRef, PayloadSource, SourcePayload};
use crate::remote_image::{CoverEntry, RemoteCover};
use crate::source_release::SourceRelease;
use serde_json::json;

/// A Discogs vinyl release, 7811, on master 7822: its own year, label and
/// two sided tracks.
pub fn linked_discogs_release() -> String {
    json!({
        "id": 7811, "master_id": 7822, "title": "Selected Album", "year": 2005,
        "artists": [{"id": 7833, "name": "Selected Artist"}],
        "labels": [{"name": "Selected Label", "catno": "S-7811"}],
        "formats": [{"name": "Vinyl"}],
        "tracklist": [
            {"position": "A1", "title": "First Track", "type_": "track"},
            {"position": "B1", "title": "Second Track", "type_": "track"}
        ]
    })
    .to_string()
}

/// The MusicBrainz release group the Discogs master 7822 names back, naming
/// the album on Discogs and AllMusic.
pub fn linked_release_group() -> String {
    json!({
        "id": "album-group", "title": "Linked Album", "first-release-date": "1979",
        "artist-credit": [{"name": "Selected Artist", "artist": {"id": "artist-id", "name": "Selected Artist"}}],
        "relations": [
            {"url": {"resource": "https://www.discogs.com/master/7822"}},
            {"url": {"resource": "https://www.allmusic.com/album/mw0000007811"}}
        ]
    }).to_string()
}

/// The Discogs master 7822: the album's title, first year and artist.
pub fn linked_discogs_master() -> String {
    json!({"id":7822,"title":"Master Album","year":1980,"artists":[{"id":7833,"name":"Selected Artist"}]}).to_string()
}

/// The MusicBrainz release cross-linked to the Discogs release 7811, in its
/// release group `album-group`.
pub fn linked_musicbrainz_release() -> String {
    json!({
        "id": "linked-release", "title": "Linked Album", "date": "1999", "country": "JP", "barcode": "1234567890123",
        "artist-credit": [{"name":"Selected Artist", "artist":{"id":"artist-id", "name":"Selected Artist"}}],
        "release-group":{"id":"album-group","first-release-date":"1979"},
        "label-info":[{"label":{"name":"Linked Label"},"catalog-number":"OTHER-1"}],
        "media":[{"format":"CD", "tracks":[{"number":"1", "title":"Different Track"}]}],
        "relations":[{"url":{"resource":"https://www.discogs.com/release/7811"}}],
        "cover-art-archive":{"front":false,"darkened":false}
    }).to_string()
}

/// A MusicBrainz release in `group_id` whose url-rels name each of `urls`.
pub fn musicbrainz_release_with_relations(
    id: &str,
    group_id: &str,
    urls: &[&str],
) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "title": "Album Title",
        "artist-credit": [],
        "label-info": [],
        "media": [],
        "release-group": { "id": group_id },
        "cover-art-archive": { "front": false, "darkened": false },
        "relations": urls
            .iter()
            .map(|url| serde_json::json!({
                "target-type": "url",
                "type": "other databases",
                "url": { "resource": url }
            }))
            .collect::<Vec<_>>(),
    })
}

/// A release-group document whose url-rels name a Wikidata item, which is
/// where MusicBrainz editors file the link.
pub fn wikidata_linked_release_group(group: &str, item: &str) -> String {
    serde_json::json!({
        "id": group,
        "relations": [
            { "url": { "resource": format!("https://www.wikidata.org/wiki/{item}") } }
        ]
    })
    .to_string()
}

/// One item's entity document, stating the album's key in three catalogs: the
/// Discogs master nothing else names, plus two catalogs MusicBrainz links to
/// neither of.
pub fn wikidata_item(item: &str) -> String {
    serde_json::json!({
        "entities": {
            item: {
                "claims": {
                    "P1954": [{ "mainsnak": { "datavalue": { "value": "909090" } } }],
                    "P1729": [{ "mainsnak": { "datavalue": { "value": "mw0000424242" } } }],
                    "P2205": [{
                        "mainsnak": { "datavalue": { "value": "4242424242424242424242" } }
                    }]
                }
            }
        }
    })
    .to_string()
}

/// A MusicBrainz release with everything its tracklist can state: a vinyl
/// medium and a CD medium, a credit that names no artist, composer
/// relations, and a performed work with parts in both directions.
pub fn musicbrainz_documents() -> ReleasePayloads {
    let composer = json!({
        "target-type": "artist",
        "type": "composer",
        "target-credit": "Composer Printed",
        "artist": { "id": "mb-artist-composer", "name": "Artist Composer", "sort-name": "Composer, Artist" }
    });
    let work = json!({
        "id": "mb-work-movement",
        "title": "Work Movement",
        "type": "Song",
        "relations": [
            composer,
            {
                "target-type": "work",
                "type": "parts",
                "direction": "backward",
                "work": {
                    "id": "mb-work-parent",
                    "title": "Work Parent",
                    "disambiguation": "Work Disambiguation",
                    "relations": [
                        {
                            "target-type": "work",
                            "type": "parts",
                            "direction": "forward",
                            "work": { "id": "mb-work-sibling", "title": "Work Sibling" }
                        }
                    ]
                }
            }
        ]
    });
    let anchor = json!({
        "id": "mb-release",
        "title": "Album Title",
        "disambiguation": "made in Nordland",
        "annotation": "Matrix: NORD-1\n\n  Pressed by Plant Name  ",
        "date": "1999-04-01",
        "country": "GB",
        "barcode": "0123456789012",
        "artist-credit": [
            { "name": "Artist Name", "artist": { "id": "mb-artist", "name": "Artist Name", "sort-name": "Name, Artist" } }
        ],
        "release-group": { "id": "mb-group", "first-release-date": "1998" },
        "label-info": [
            { "label": { "name": "Label Name" }, "catalog-number": "CAT-1" },
            { "label": { "name": "Second Label" } },
            { "catalog-number": "CAT-2" }
        ],
        "media": [
            {
                "format": "12\" Vinyl",
                "discs": [{ "id": "disc-id-one" }, { "id": "disc-id-two" }, { "id": "disc-id-one" }],
                "tracks": [
                    {
                        "position": 1,
                        "number": "A1",
                        "length": 180000,
                        "recording": {
                            "title": "Track One",
                            "relations": [
                                composer,
                                { "target-type": "work", "type": "performance", "work": work }
                            ]
                        },
                        "artist-credit": [
                            { "name": "Artist Name", "artist": { "id": "mb-artist", "name": "Artist Name", "sort-name": "Name, Artist" } },
                            { "name": "Guest Artist" }
                        ]
                    },
                    { "position": 2, "number": "B1", "recording": { "title": "Track Two" } }
                ]
            },
            {
                "format": "CD",
                "tracks": [
                    { "position": 1, "title": "Track Three", "length": 200000 },
                    { "position": 2, "number": "2" }
                ]
            }
        ],
        "relations": [
            { "url": { "resource": "https://www.discogs.com/release/4242" } }
        ],
        "cover-art-archive": { "front": true, "darkened": false }
    });
    ReleasePayloads::for_test(
        LookupRef::new(LookupCatalog::MusicBrainz, "mb-release"),
        anchor.to_string(),
        vec![SourcePayload::new(
            PayloadSource::MusicBrainzReleaseGroup,
            "mb-group",
            json!({
                "id": "mb-group",
                "title": "Album Title",
                "first-release-date": "1998",
                "relations": [
                    { "url": { "resource": "https://www.discogs.com/master/909" } }
                ]
            })
            .to_string(),
        )],
    )
}

/// A Discogs release with every row shape: a heading over sub-track rows, an
/// index holding sub-tracks, a second disc, composer credits on the release
/// and on a row, and images.
pub fn discogs_documents() -> ReleasePayloads {
    let anchor = json!({
        "id": 4242,
        "title": "Album Title",
        "year": 1999,
        "master_id": 909,
        "formats": [{ "name": "CD", "text": "Small label" }, { "name": "Album" }],
        "notes": "Made in Nordland.\r\n\r\nSleeve printed by Printer Name.",
        "labels": [{ "name": "Label Name", "catno": "CAT-1" }],
        "companies": [
            { "name": "Plant Name", "entity_type_name": "Pressed By" },
            { "name": "Maker Name", "entity_type_name": "Made By" }
        ],
        "identifiers": [
            { "type": "Barcode", "value": "0123456789012" },
            { "type": "Matrix / Runout", "value": "MADE IN NORDLAND BY PLANT", "description": "Variant 1" },
            { "type": "Rights Society", "value": "BIEM/NORD" },
            { "type": "Barcode", "value": "0 12345 67890 1", "description": "Text" },
            { "type": "Label Code", "value": "LC 0000" }
        ],
        "images": [
            { "type": "primary", "uri": "https://images.example/front.jpg", "uri150": "https://images.example/front-150.jpg" }
        ],
        "artists": [{ "id": 11, "name": "Artist Name" }],
        "extraartists": [
            { "id": 12, "name": "Artist Composer", "role": "Written-By", "anv": "A. Composer" },
            { "id": 13, "name": "Artist Producer", "role": "Producer" }
        ],
        "tracklist": [
            { "position": "", "type_": "heading", "title": "Heading Title" },
            { "position": "1-1a", "type_": "track", "title": "Part One", "duration": "1:00" },
            { "position": "1-1b", "type_": "track", "title": "Part Two", "duration": "2:00",
              "extraartists": [{ "id": 12, "name": "Artist Composer", "role": "Composed By" }] },
            {
                "position": "", "type_": "index", "title": "Index Title", "duration": "5:00",
                "sub_tracks": [
                    { "position": "2-1a", "type_": "track", "title": "Part Three", "duration": "2:00",
                      "artists": [{ "id": 14, "name": "Guest Artist" }] },
                    { "position": "2-1b", "type_": "track", "title": "Part Four", "duration": "3:00" }
                ]
            },
            { "position": "2-2", "type_": "track", "title": "Track Title", "duration": "4:00" }
        ]
    });
    ReleasePayloads::for_test(
        LookupRef::new(LookupCatalog::Discogs, "4242"),
        anchor.to_string(),
        Vec::new(),
    )
}

/// The pictures a pick of `primary` and `partners` offers, as far as their
/// documents list them.
pub fn offered_pictures(primary: &SourceRelease, partners: &[SourceRelease]) -> Vec<RemoteCover> {
    crate::remote_image::offered_covers(
        crate::source_release::pick_covers(primary, partners)
            .iter()
            .filter_map(CoverEntry::picture)
            .cloned(),
    )
}
