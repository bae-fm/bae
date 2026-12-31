//! What a Disc ID lookup's releases state.

use super::*;

/// A release document's URL relations name its counterparts: a Discogs
/// release page is a link, a master page names the album and not this
/// pressing, and a page on no known catalog names nothing.
#[test]
fn discid_metadata_links_the_releases_its_document_names() {
    let response: MbReleaseResponse = serde_json::from_value(serde_json::json!({
        "id": "mb-release-1",
        "title": "Album Title",
        "artist-credit": [{ "name": "Artist Name" }],
        "release-group": { "id": "mb-group-1" },
        "label-info": [],
        "media": [
            { "format": "CD", "discs": [{ "id": "disc-1" }], "tracks": [{ "number": "1", "length": 240000, "title": "CD Track" }] }
        ],
        "relations": [
            { "url": { "resource": "https://www.discogs.com/release/42-Artist-Name-Album-Title" } },
            { "url": { "resource": "https://www.discogs.com/master/7-Artist-Name-Album-Title" } },
            { "url": { "resource": "https://example.test/pages/album" } },
            { "url": { "resource": "https://www.discogs.com/release/43" } }
        ],
        "cover-art-archive": { "front": false, "darkened": false }
    }))
    .expect("MusicBrainz DiscID response parses");

    let metadata = mb_discid_release_to_metadata("disc-1", response)
        .expect("the release contains the queried disc");

    assert_eq!(
        metadata.links,
        vec![
            crate::records::MetadataRef::new(Catalog::Discogs, "42").unwrap(),
            crate::records::MetadataRef::new(Catalog::Discogs, "43").unwrap(),
        ]
    );
    assert_eq!(metadata.media, StatedMedia::PerMedium(vec![Some(Medium::Cd)]));
}

/// A disc ID names one medium of a release that has several. The pressing is
/// made of every medium the response lists, whichever medium the response
/// lists first, as a Discogs record's pressing is made of every format it
/// names.
#[test]
fn discid_metadata_carries_every_medium_into_pairing() {
    let barcode = "012345678905";
    let discid_release = |media: serde_json::Value| -> MetadataResult {
        let response: MbReleaseResponse = serde_json::from_value(serde_json::json!({
            "id": "mb-release-1",
            "title": "Album Title",
            "date": "1992",
            "barcode": barcode,
            "artist-credit": [{ "name": "Artist Name" }],
            "release-group": { "id": "mb-group-1" },
            "label-info": [],
            "media": media,
            "relations": [],
            "cover-art-archive": { "front": false, "darkened": false }
        }))
        .expect("MusicBrainz DiscID response parses");
        mb_discid_release_to_metadata("disc-1", response)
            .expect("the release contains the queried disc")
    };
    let vinyl_then_cd = discid_release(serde_json::json!([
        { "format": "12\" Vinyl", "discs": [], "tracks": [{ "number": "A1", "length": 180000, "title": "Vinyl Track" }, { "number": "A2", "length": 180000, "title": "Vinyl Track" }] },
        { "format": "CD", "discs": [{ "id": "disc-1" }], "tracks": [{ "number": "1", "length": 240000, "title": "CD Track" }] }
    ]));
    let cd_then_vinyl = discid_release(serde_json::json!([
        { "format": "CD", "discs": [{ "id": "disc-1" }], "tracks": [{ "number": "1", "length": 240000, "title": "CD Track" }] },
        { "format": "12\" Vinyl", "discs": [], "tracks": [{ "number": "A1", "length": 180000, "title": "Vinyl Track" }, { "number": "A2", "length": 180000, "title": "Vinyl Track" }] }
    ]));
    for release in [&vinyl_then_cd, &cd_then_vinyl] {
        let mut media = release.facts().media;
        media.sort_by_key(|counted| counted.medium);
        assert_eq!(
            media,
            vec![
                MediaCount { medium: Medium::Cd, count: 1 },
                MediaCount { medium: Medium::Vinyl, count: 1 },
            ],
            "the pressing is every medium the release lists, not the one the disc is"
        );
    }

    let discogs_of = |formats: &[(&str, &[&str])]| -> MetadataResult {
        let mut result = result_with_title("Artist Name - Album Title");
        result.year = Some("1992".to_string());
        result.master_id = Some(7);
        result.barcode = vec![barcode.to_string()];
        result.formats = formats
            .iter()
            .map(|(name, descriptions)| crate::discogs::DiscogsFormat {
                name: name.to_string(),
                qty: "1".to_string(),
                descriptions: descriptions.iter().map(|d| d.to_string()).collect(),
                text: None,
            })
            .collect();
        discogs_search_result_to_metadata(result)
    };
    let media = |result: &MetadataResult| {
        let mut media = result.facts().media;
        media.sort_by_key(|counted| counted.medium);
        media
    };
    assert_eq!(
        media(&discogs_of(&[("Cassette", &["Album"])])),
        vec![MediaCount { medium: Medium::Cassette, count: 1 }]
    );
    assert_eq!(
        media(&discogs_of(&[("Vinyl", &["LP"]), ("CD", &["Album"])])),
        vec![
            MediaCount { medium: Medium::Cd, count: 1 },
            MediaCount { medium: Medium::Vinyl, count: 1 },
        ],
        "a Discogs record naming two formats is a pressing of both media"
    );
}

/// The medium a disc ID names is one disc of what the folder may hold, so
/// its tracks are not the release's tracklist read against the folder's
/// audio: the result states none until the release's document is read.
#[test]
fn discid_metadata_states_no_tracklist_of_the_medium_it_names() {
    let response: MbReleaseResponse = serde_json::from_value(serde_json::json!({
        "id": "mb-release-1",
        "title": "Album Title",
        "artist-credit": [{ "name": "Artist Name" }],
        "release-group": { "id": "mb-group-1" },
        "label-info": [],
        "media": [
            {
                "format": "12\" Vinyl",
                "discs": [],
                "tracks": [
                    { "number": "A1", "length": 180000, "title": "Vinyl Track" },
                    { "number": "A2", "length": 180000, "title": "Vinyl Track" }
                ]
            },
            {
                "format": "CD",
                "discs": [{ "id": "disc-1" }],
                "tracks": [
                    { "number": "1", "length": 240000, "title": "CD Track" }
                ]
            }
        ],
        "relations": [],
        "cover-art-archive": { "front": false, "darkened": false }
    }))
    .expect("MusicBrainz DiscID response parses");

    let metadata = mb_discid_release_to_metadata("disc-1", response)
        .expect("the release contains the queried disc");

    assert_eq!(metadata.source_tracks, None);
}

#[test]
fn discid_metadata_skips_only_releases_without_one_matching_medium() {
    let no_match = response_with_media(vec![MbMedium {
        discs: vec![],
        format: Some("12\" Vinyl".to_string()),
        tracks: vec![make_mb_track("A1", "Vinyl Track")],
    }]);
    let multiple_matches = response_with_media(vec![
        MbMedium {
            discs: vec![crate::musicbrainz::MbDisc { id: "disc-1".to_string() }],
            format: Some("CD".to_string()),
            tracks: vec![make_mb_track("1", "First CD Track")],
        },
        MbMedium {
            discs: vec![crate::musicbrainz::MbDisc { id: "disc-1".to_string() }],
            format: Some("CD".to_string()),
            tracks: vec![make_mb_track("1", "Second CD Track")],
        },
    ]);
    let mut valid = response_with_media(vec![MbMedium {
        discs: vec![crate::musicbrainz::MbDisc { id: "disc-1".to_string() }],
        format: Some("CD".to_string()),
        tracks: vec![make_mb_track("1", "CD Track")],
    }]);
    valid.id = "mb-release-2".to_string();

    let answered = |release: crate::musicbrainz::MbReleaseResponse| {
        let json = serde_json::to_string(&release).unwrap();
        (release, json)
    };
    let metadata = mb_discid_releases_to_metadata(
        "disc-1",
        vec![answered(no_match), answered(multiple_matches), answered(valid)],
    );

    assert_eq!(metadata.len(), 1);
    let (result, document) = &metadata[0];
    assert_eq!(result.release_id, "mb-release-2");
    assert_eq!(result.media, StatedMedia::PerMedium(vec![Some(Medium::Cd)]));
    assert_eq!(
        document.release(),
        &LookupRef::new(LookupCatalog::MusicBrainz, "mb-release-2"),
        "the release kept is paired with its own document"
    );
}

/// A release a Disc ID lookup returned names its whole credit as its artist.
#[test]
fn discid_metadata_names_its_whole_credit() {
    let response: MbReleaseResponse = serde_json::from_value(serde_json::json!({
        "id": "mb-release-1",
        "title": "Album Title",
        "artist-credit": [
            { "name": "Artist One", "joinphrase": " feat. " },
            { "name": "Artist Two" }
        ],
        "label-info": [],
        "media": [
            { "format": "CD", "discs": [{ "id": "disc-1" }], "tracks": [] }
        ],
        "relations": [],
        "cover-art-archive": { "front": false, "darkened": false }
    }))
    .expect("MusicBrainz DiscID response parses");
    let metadata = mb_discid_release_to_metadata("disc-1", response)
        .expect("the release contains the queried disc");
    assert_eq!(
        metadata.artist.as_ref().map(bae_types::credits::CreditLine::plain_text).as_deref(),
        Some("Artist One feat. Artist Two")
    );
}

/// A card has one address and no second try. It takes the release's own cover
/// where the answer states one, and the album's where the answer, as a
/// mirror's, says nothing of the release's.
#[test]
fn a_disc_id_answer_that_states_no_cover_of_its_own_shows_the_albums() {
    let answered = |archive: Option<serde_json::Value>| -> MetadataResult {
        let mut release = serde_json::json!({
            "id": "mb-release-1",
            "title": "Album Title",
            "artist-credit": [{ "name": "Artist Name" }],
            "release-group": { "id": "mb-group-1" },
            "label-info": [],
            "media": [
                { "format": "CD", "discs": [{ "id": "disc-1" }], "tracks": [] }
            ],
            "relations": []
        });
        if let Some(block) = archive {
            release["cover-art-archive"] = block;
        }
        let response: MbReleaseResponse =
            serde_json::from_value(release).expect("MusicBrainz DiscID response parses");
        mb_discid_release_to_metadata("disc-1", response)
            .expect("the release contains the queried disc")
    };

    assert_eq!(
        answered(None).cover_art,
        Some(ArchiveCover::musicbrainz_release_group("mb-group-1"))
    );
    assert_eq!(
        answered(Some(serde_json::json!({ "front": true, "darkened": false }))).cover_art,
        Some(ArchiveCover {
            standing: crate::remote_image::CoverStanding::Stated,
            ..ArchiveCover::musicbrainz_release("mb-release-1")
        })
    );
}
