//! How a release's documents name its album on other catalogs: the
//! statements a MusicBrainz release's documents make about its album on
//! Discogs, strongest first, and the claims that disagree.

use super::*;
use crate::album_links::AlbumLinks;
use crate::source_release::{UnfetchedDocument, UnfetchedReason};
use serde_json::json;

fn url(resource: &str) -> serde_json::Value {
    json!({"url":{"resource":resource}})
}

/// A release in group `g` linking `release_urls`, the group's relations
/// embedded as `embedded` where given.
fn release(
    release_urls: &[&str],
    embedded: Option<&[&str]>,
    supporting: Vec<SourcePayload>,
) -> ReleasePayloads {
    let mut group = json!({"id":"g"});
    if let Some(urls) = embedded {
        group["relations"] = urls.iter().map(|resource| url(resource)).collect();
    }
    ReleasePayloads::for_test(
        LookupRef::new(LookupCatalog::MusicBrainz, "mb-release"),
        json!({
            "id":"mb-release", "title":"Album Title",
            "artist-credit":[{"name":"Artist Name","artist":{"id":"artist-id","name":"Artist Name"}}],
            "release-group": group,
            "relations": release_urls.iter().map(|resource| url(resource)).collect::<Vec<_>>(),
            "cover-art-archive": {"front": false, "darkened": false},
        })
        .to_string(),
        supporting,
    )
}

fn group_document(urls: &[&str]) -> SourcePayload {
    SourcePayload::new(
        PayloadSource::MusicBrainzReleaseGroup,
        "g",
        json!({"id":"g","relations":urls.iter().map(|resource| url(resource)).collect::<Vec<_>>()})
            .to_string(),
    )
}

fn wikidata(item: &str, master: &str) -> SourcePayload {
    SourcePayload::new(
        PayloadSource::Wikidata,
        item,
        json!({"entities":{item:{"claims":{"P1954":[{"mainsnak":{"datavalue":{"value":master}}}]}}}})
            .to_string(),
    )
}

fn discogs_release(id: u64, master: Option<u64>) -> SourcePayload {
    SourcePayload::new(
        PayloadSource::Discogs,
        id.to_string(),
        json!({"id":id,"title":"Album Title","master_id":master}).to_string(),
    )
}

fn master(key: &str) -> MetadataRef {
    MetadataRef::new(Catalog::Discogs, key).unwrap()
}

#[test]
fn the_group_page_is_taken_over_every_weaker_statement() {
    let payloads = release(
        &["https://www.discogs.com/release/11"],
        None,
        vec![
            group_document(&[
                "https://www.discogs.com/master/201",
                "https://www.wikidata.org/wiki/Q1",
            ]),
            wikidata("Q1", "202"),
            discogs_release(11, Some(101)),
        ],
    );
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Read(vec![master("201")]));
}

#[test]
fn the_group_relations_the_release_embeds_are_its_page() {
    let payloads = release(&[], Some(&["https://www.discogs.com/master/201"]), vec![]);
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Read(vec![master("201")]));
}

#[test]
fn a_wikidata_item_the_page_links_is_taken_over_a_release_link() {
    let payloads = release(
        &["https://www.discogs.com/release/11"],
        None,
        vec![
            group_document(&["https://www.wikidata.org/wiki/Q1"]),
            wikidata("Q1", "202"),
            discogs_release(11, Some(101)),
        ],
    );
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Read(vec![master("202")]));
}

#[test]
fn a_linked_release_names_its_master_when_nothing_stronger_does() {
    let payloads = release(
        &["https://www.discogs.com/release/11"],
        None,
        vec![group_document(&[]), discogs_release(11, Some(101))],
    );
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Read(vec![master("101")]));
}

#[test]
fn linked_releases_name_one_master_only_when_every_one_was_read() {
    let mut payloads = release(
        &["https://www.discogs.com/release/11", "https://www.discogs.com/release/12"],
        None,
        vec![group_document(&[]), discogs_release(11, Some(101))],
    );
    payloads.unfetched.push(UnfetchedDocument {
        document: PayloadSource::Discogs,
        key: "12".to_string(),
        reason: UnfetchedReason::Failed(crate::LookupFailure::Timeout),
    });
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Unread);

    let both = release(
        &["https://www.discogs.com/release/11", "https://www.discogs.com/release/12"],
        None,
        vec![group_document(&[]), discogs_release(11, Some(101)), discogs_release(12, Some(101))],
    );
    assert_eq!(both.album_statements().unwrap(), AlbumLinks::Read(vec![master("101")]));
}

#[test]
fn a_linked_release_that_was_not_fetched_leaves_the_album_unread() {
    let mut payloads =
        release(&["https://www.discogs.com/release/11"], None, vec![group_document(&[])]);
    payloads.unfetched.push(UnfetchedDocument {
        document: PayloadSource::Discogs,
        key: "11".to_string(),
        reason: UnfetchedReason::NotAsked,
    });
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Unread);
}

#[test]
fn documents_that_link_nothing_name_no_album() {
    let payloads = release(&[], None, vec![group_document(&[])]);
    assert_eq!(payloads.album_statements().unwrap(), AlbumLinks::Read(Vec::new()));
}

fn selected(urls: &[&str]) -> ReleasePayloads {
    ReleasePayloads::for_test(
        LookupRef::new(LookupCatalog::MusicBrainz, "selected-release"),
        json!({
            "id":"selected-release", "title":"Selected Album", "date":"2005",
            "artist-credit":[{"name":"Selected Artist","artist":{"id":"artist-id","name":"Selected Artist"}}],
            "media":[{"format":"Vinyl","tracks":[{"number":"A1","title":"First Track"},{"number":"B1","title":"Second Track"}]}],
            "relations":urls.iter().map(|url| json!({"url":{"resource":url}})).collect::<Vec<_>>(),
            "cover-art-archive":{"front":false,"darkened":false}
        }).to_string(),
        vec![],
    )
}

fn pressing(id: u64, parent: Option<u64>) -> SourcePayload {
    SourcePayload::new(
        PayloadSource::Discogs,
        id.to_string(),
        json!({
            "id":id,"title":"Linked Album","master_id":parent,
        })
        .to_string(),
    )
}

fn master_document(id: u64, year: u32) -> SourcePayload {
    SourcePayload::new(
        PayloadSource::DiscogsMaster,
        id.to_string(),
        json!({
            "id":id,"title":"Parent Album","year":year,
            "images":[{"type":"primary","uri":format!("https://images.example/{id}.jpg")}]
        })
        .to_string(),
    )
}

fn parsed(payloads: &ReleasePayloads) -> crate::release_values::ReleaseValues {
    payloads.extract().unwrap().every_medium_values().unwrap()
}

fn assert_permutation(payloads: &ReleasePayloads, check: impl Fn(&ReleasePayloads)) {
    check(payloads);
    let mut reversed = payloads.clone();
    reversed.supporting.reverse();
    for document in &mut reversed.supporting {
        let mut json: serde_json::Value = serde_json::from_str(&document.json).unwrap();
        if let Some(relations) = json.get_mut("relations").and_then(serde_json::Value::as_array_mut)
        {
            relations.reverse();
        }
        if let Some(entities) = json.get_mut("entities").and_then(serde_json::Value::as_object_mut)
        {
            for entity in entities.values_mut() {
                if let Some(claims) =
                    entity.get_mut("claims").and_then(serde_json::Value::as_object_mut)
                {
                    for statements in claims.values_mut() {
                        statements.as_array_mut().unwrap().reverse();
                    }
                }
            }
        }
        document.json = json.to_string();
    }
    let mut anchor: serde_json::Value = serde_json::from_str(&reversed.anchor).unwrap();
    anchor["relations"].as_array_mut().unwrap().reverse();
    reversed.anchor = anchor.to_string();
    check(&reversed);
    assert_eq!(payloads.extract().unwrap().records(), reversed.extract().unwrap().records());
    assert_eq!(parsed(payloads).album_year, parsed(&reversed).album_year);
}

#[test]
fn ambiguous_pressings_contribute_only_a_proven_common_parent() {
    for parents in [(Some(101), Some(102)), (Some(101), None), (Some(101), Some(101))] {
        let mut payloads =
            selected(&["https://www.discogs.com/release/11", "https://www.discogs.com/release/12"]);
        payloads.supporting = vec![
            pressing(11, parents.0),
            pressing(12, parents.1),
            master_document(101, 1971),
            master_document(102, 1982),
        ];
        assert_permutation(&payloads, |payloads| {
            let same = parents == (Some(101), Some(101));
            assert_eq!(parsed(payloads).album_year, Some(if same { 1971 } else { 2005 }));
            let records = payloads.extract().unwrap().records();
            let discogs = records.iter().find(|record| record.catalog() == Catalog::Discogs);
            assert_eq!(
                discogs.map(|record| record.page().to_string()),
                same.then(|| "https://www.discogs.com/master/101".to_string())
            );
            assert!(discogs.is_none_or(|record| record.release_ref().is_none()));
            assert_eq!(
                crate::test_documents::offered_pictures(&payloads.extract().unwrap(), &[]).len(),
                usize::from(same)
            );
            let parsed = parsed(payloads);
            assert_eq!(crate::release_values::value_labels(&parsed)[1], "1.2.1");
            assert_eq!(parsed.tracks[1].title, "Second Track");
        });
    }
}

#[test]
fn missing_ambiguous_pressing_does_not_prove_a_common_parent() {
    let mut payloads =
        selected(&["https://www.discogs.com/release/11", "https://www.discogs.com/release/12"]);
    payloads.supporting = vec![pressing(11, Some(101)), master_document(101, 1971)];
    assert_permutation(&payloads, |payloads| {
        assert_eq!(parsed(payloads).album_year, Some(2005));
        assert_eq!(payloads.extract().unwrap().records().len(), 1);
        assert!(
            crate::test_documents::offered_pictures(&payloads.extract().unwrap(), &[]).is_empty()
        );
    });
}

#[test]
fn competing_direct_album_links_do_not_choose_by_key_or_order() {
    let mut payloads =
        selected(&["https://www.discogs.com/master/101", "https://www.discogs.com/master/102"]);
    payloads.supporting = vec![master_document(101, 1971), master_document(102, 1982)];
    assert_permutation(&payloads, |payloads| {
        assert_eq!(parsed(payloads).album_year, Some(2005));
        assert_eq!(payloads.extract().unwrap().records().len(), 1);
        assert!(
            crate::test_documents::offered_pictures(&payloads.extract().unwrap(), &[]).is_empty()
        );
    });
}

#[test]
fn competing_direct_catalog_claims_are_not_resolved_by_weaker_wikidata_claims() {
    let mut payloads = selected(&[
        "https://www.allmusic.com/album/mw11",
        "https://www.allmusic.com/album/mw12",
        "https://www.wikidata.org/wiki/Q101",
    ]);
    payloads.supporting.push(SourcePayload::new(
        PayloadSource::Wikidata,
        "Q101",
        json!({
            "entities":{"Q101":{"claims":{"P1729":[{"mainsnak":{"datavalue":{"value":"mw11"}}}]}}}
        })
        .to_string(),
    ));
    assert_permutation(&payloads, |payloads| {
        assert!(!payloads
            .extract()
            .unwrap()
            .records()
            .iter()
            .any(|record| record.catalog() == Catalog::AllMusic));
    });
}

#[test]
fn competing_wikidata_values_are_unclaimed_and_stronger_direct_identity_wins() {
    for direct in [false, true] {
        let mut urls = vec!["https://www.wikidata.org/wiki/Q101"];
        if direct {
            urls.push("https://www.allmusic.com/album/mw13");
        }
        let mut payloads = selected(&urls);
        payloads.supporting.push(SourcePayload::new(
            PayloadSource::Wikidata,
            "Q101",
            json!({
                "entities":{"Q101":{"claims":{"P1729":[
                    {"mainsnak":{"datavalue":{"value":"mw11"}}},
                    {"mainsnak":{"datavalue":{"value":"mw12"}}}
                ]}}}
            })
            .to_string(),
        ));
        assert_permutation(&payloads, |payloads| {
            let records = payloads.extract().unwrap().records();
            assert_eq!(
                records
                    .iter()
                    .find(|record| record.catalog() == Catalog::AllMusic)
                    .map(|record| record.page().to_string()),
                direct.then(|| "https://www.allmusic.com/album/mw13".to_string())
            );
        });
    }
}

#[test]
fn an_admitted_wikidata_item_cannot_restore_a_conflicting_album() {
    let mut payloads = selected(&[
        "https://www.discogs.com/master/101",
        "https://www.discogs.com/master/102",
        "https://www.wikidata.org/wiki/Q101",
    ]);
    payloads.supporting =
        vec![master_document(101, 1971), master_document(102, 1982), SourcePayload::new(
        PayloadSource::Wikidata, "Q101", json!({
            "entities":{"Q101":{"claims":{"P1954":[{"mainsnak":{"datavalue":{"value":"101"}}}]}}}
        }).to_string(),
    )];
    assert_permutation(&payloads, |payloads| {
        assert_eq!(parsed(payloads).album_year, Some(2005));
        assert!(!payloads
            .extract()
            .unwrap()
            .records()
            .iter()
            .any(|record| record.catalog() == Catalog::Discogs));
        assert!(
            crate::test_documents::offered_pictures(&payloads.extract().unwrap(), &[]).is_empty()
        );
    });
}

#[test]
fn selected_parent_wins_over_conflicting_album_links() {
    let mut payloads = selected(&[
        "https://musicbrainz.org/release-group/other-group",
        "https://musicbrainz.org/release-group/another-group",
    ]);
    let mut anchor: serde_json::Value = serde_json::from_str(&payloads.anchor).unwrap();
    anchor["release-group"] = json!({"id":"selected-group"});
    payloads.anchor = anchor.to_string();
    for (id, year) in
        [("selected-group", "1980"), ("other-group", "1971"), ("another-group", "1972")]
    {
        payloads.supporting.push(SourcePayload::new(
            PayloadSource::MusicBrainzReleaseGroup,
            id,
            json!({"id":id,"first-release-date":year}).to_string(),
        ));
    }
    assert_permutation(&payloads, |payloads| {
        assert_eq!(parsed(payloads).album_year, Some(1980));
        assert_eq!(
            payloads.extract().unwrap().records()[0].album_ref().unwrap().key(),
            "selected-group"
        );
    });
}

#[test]
fn selected_album_url_precedes_counterpart_parent_inference() {
    for counterpart_urls in [
        vec!["https://www.discogs.com/release/11"],
        vec!["https://www.discogs.com/release/11", "https://www.discogs.com/release/12"],
    ] {
        let mut urls = counterpart_urls;
        urls.push("https://www.discogs.com/master/102");
        let mut payloads = selected(&urls);
        payloads.supporting = vec![
            pressing(11, Some(101)),
            pressing(12, Some(101)),
            master_document(101, 1971),
            master_document(102, 1982),
        ];
        assert_permutation(&payloads, |payloads| {
            assert_eq!(parsed(payloads).album_year, Some(1982));
            assert_eq!(
                payloads.album_links().unwrap(),
                vec![MetadataRef::new(Catalog::Discogs, "102").unwrap()]
            );
            let records = payloads.extract().unwrap().records();
            let discogs =
                records.iter().find(|record| record.catalog() == Catalog::Discogs).unwrap();
            if let Some(release) = discogs.release_ref() {
                assert_eq!(release.key(), "11");
                assert_eq!(
                    discogs.album_ref().unwrap().key(),
                    "101",
                    "metadata precedence must not rewrite a pressing's stated parent"
                );
            } else {
                assert_eq!(discogs.album_ref().unwrap().key(), "102");
            }
        });
    }
}

#[test]
fn a_wikidata_item_is_taken_over_linked_releases_that_disagree() {
    for missing in [false, true] {
        let mut payloads = selected(&[
            "https://www.discogs.com/release/11",
            "https://www.discogs.com/release/12",
            "https://www.wikidata.org/wiki/Q101",
        ]);
        if missing {
            let mut anchor: serde_json::Value = serde_json::from_str(&payloads.anchor).unwrap();
            anchor["relations"]
                .as_array_mut()
                .unwrap()
                .push(json!({"url":{"resource":"https://www.discogs.com/release/13"}}));
            payloads.anchor = anchor.to_string();
        }
        payloads.supporting = vec![pressing(11, Some(101)), pressing(12, Some(102)), master_document(101, 1971), master_document(102, 1982), SourcePayload::new(PayloadSource::Wikidata, "Q101", json!({"entities":{"Q101":{"claims":{"P1954":[{"mainsnak":{"datavalue":{"value":"101"}}}]}}}}).to_string())];
        assert_permutation(&payloads, |payloads| {
            assert_eq!(parsed(payloads).album_year, Some(1971));
            assert_eq!(
                payloads.album_links().unwrap(),
                vec![
                    MetadataRef::new(Catalog::Discogs, "101").unwrap(),
                    MetadataRef::new(Catalog::Wikidata, "Q101").unwrap()
                ]
            );
            assert_eq!(
                crate::test_documents::offered_pictures(&payloads.extract().unwrap(), &[]).len(),
                1
            );
        });
    }
}
