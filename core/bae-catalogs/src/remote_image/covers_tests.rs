use super::*;
use crate::catalog::LookupCatalog;
use crate::records::LookupRef;
use crate::source_release::{pick_covers, picker_covers, SourceRelease};

#[test]
fn a_picture_address_names_the_service_that_serves_it() {
    assert_eq!(service_of(&format!("{ARCHIVE}/release/rel-1/front")), "Cover Art Archive");
    assert_eq!(service_of("https://i.discogs.com/picture.jpg"), "Discogs");
    assert_eq!(
        service_of("https://commons.wikimedia.org/wiki/Special:FilePath/Picture.jpg"),
        "Wikimedia Commons"
    );
    assert_eq!(service_of("https://images.example/picture.jpg"), "images.example");
}

#[test]
fn cover_art_archive_addresses_are_derived_from_the_entity_id() {
    let base = ARCHIVE;

    let copies = |front: &str| {
        [250, 500, 1200]
            .map(|max_edge| DownscaledCopy { url: format!("{front}-{max_edge}"), max_edge })
            .to_vec()
    };

    let release = ArchiveCover::musicbrainz_release("rel-1");
    let front = format!("{base}/release/rel-1/front");
    assert_eq!(release.image.downscaled, copies(&front));
    assert_eq!(release.image.url, front);
    assert_eq!(release.label, CoverLabel::Lead { release_group: false });

    let group = ArchiveCover::musicbrainz_release_group("rg-1");
    let front = format!("{base}/release-group/rg-1/front");
    assert_eq!(group.image.downscaled, copies(&front));
    assert_eq!(group.image.url, front);
    assert_eq!(group.label, CoverLabel::Lead { release_group: true });
}

#[test]
fn a_slot_reads_the_smallest_copy_that_fills_it() {
    let image = RemoteImageSet::with_copies(
        "https://caa.example/front".to_string(),
        vec![
            DownscaledCopy { url: "https://caa.example/front-1200".to_string(), max_edge: 1200 },
            DownscaledCopy { url: "https://caa.example/front-250".to_string(), max_edge: 250 },
            DownscaledCopy { url: "https://caa.example/front-500".to_string(), max_edge: 500 },
        ],
    );

    // A 40-point row on a 2x display, then the 200- and 260-point panes.
    assert_eq!(image.url_covering(80), "https://caa.example/front-250");
    assert_eq!(image.url_covering(250), "https://caa.example/front-250");
    assert_eq!(image.url_covering(400), "https://caa.example/front-500");
    assert_eq!(image.url_covering(520), "https://caa.example/front-1200");
    // Longer than every copy.
    assert_eq!(image.url_covering(2400), "https://caa.example/front");
}

#[test]
fn an_image_served_at_one_size_is_read_there_for_every_slot() {
    let image = RemoteImageSet::original("https://discogs.example/only.jpg".to_string());

    assert_eq!(image.url_covering(80), "https://discogs.example/only.jpg");
    assert_eq!(image.url_covering(520), "https://discogs.example/only.jpg");
}

#[test]
fn push_unique_cover_dedupes_by_url() {
    let cover = |thumbnail: &str, release_group: bool| RemoteCover {
        image: RemoteImageSet::with_copies(
            "https://caa.example/cover.jpg".to_string(),
            vec![DownscaledCopy { url: thumbnail.to_string(), max_edge: 250 }],
        ),
        label: CoverLabel::Lead { release_group },
        source: CoverService::MusicBrainz,
        standing: CoverStanding::Stated,
    };
    let mut covers = vec![cover("https://caa.example/thumb-a.jpg", false)];

    push_unique_cover(&mut covers, cover("https://caa.example/thumb-b.jpg", true));

    assert_eq!(covers.len(), 1);
    assert_eq!(covers[0].image.downscaled[0].url, "https://caa.example/thumb-a.jpg");
}

fn entry(cover: ArchiveCover) -> CoverEntry {
    CoverEntry::Picture(cover.into())
}

/// A cover nothing states keeps its place among the covers a pick tries: the
/// pressing's own comes before the front of the release group.
#[test]
fn what_is_not_stated_keeps_its_place_among_a_picks_covers() {
    let own = ArchiveCover::musicbrainz_release("release");
    let group = ArchiveCover::musicbrainz_release_group("group");
    let mut primary =
        SourceRelease::for_test(LookupRef::new(LookupCatalog::MusicBrainz, "release"));
    primary.covers.release = vec![entry(own.clone())];
    primary.covers.album = vec![entry(group.clone())];

    assert_eq!(pick_covers(&primary, &[]), [own, group]);
}

/// A pick downloads the Cover Art Archive's covers alone, so a Discogs picture
/// does not hold back the front of the release group. A picker offers it, and
/// leaves the front out where a picture is stated.
#[test]
fn a_pick_downloads_no_discogs_picture_and_a_picker_offers_it() {
    let own = ArchiveCover::musicbrainz_release("release");
    let group = ArchiveCover::musicbrainz_release_group("group");
    let discogs = crate::discogs::remote_cover_from_urls(
        Some("https://i.discogs.com/picture.jpg"),
        None,
        url::Url::parse("https://www.discogs.com/release/5").expect("a release page"),
    )
    .expect("a cover");
    let mut primary =
        SourceRelease::for_test(LookupRef::new(LookupCatalog::MusicBrainz, "release"));
    primary.covers.release = vec![entry(own.clone())];
    primary.covers.album = vec![entry(group.clone())];
    let mut partner = SourceRelease::for_test(LookupRef::new(LookupCatalog::Discogs, "5"));
    partner.covers.release = vec![CoverEntry::Picture(discogs.clone())];
    partner.covers.album = vec![CoverEntry::UnlistedDiscogs(DiscogsPage::Master("6".to_string()))];
    let partners = [partner];

    assert_eq!(pick_covers(&primary, &partners), [own.clone(), group]);
    assert_eq!(picker_covers(&primary, &partners), [own.into(), discogs]);
}

/// A card shows one picture with no second try, so where the release's own
/// cover is not stated, it shows the album's.
#[test]
fn a_card_shows_the_albums_cover_where_the_releases_own_is_not_stated() {
    let own = ArchiveCover::musicbrainz_release("release");
    let group = ArchiveCover::musicbrainz_release_group("group");

    assert_eq!(card_cover([&own, &group].into_iter()), Some(group.clone()));
}
