use super::*;
use bae_catalogs::person_sources::{SourceFailure, SourceValues};

const COMMONS_PICTURE: &str = "https://img.test/commons.jpg";
const DISCOGS_PICTURE: &str = "https://img.test/discogs.jpg";

/// The sources of a person's pictures with discogs.com picked, and with a
/// mirror of Discogs picked.
const BOTH: &[FetchedSource] = &[FetchedSource::Commons, FetchedSource::Discogs];
const COMMONS_ALONE: &[FetchedSource] = &[FetchedSource::Commons];

const DOWN: SourceState = SourceState::Unreachable(SourceFailure::MayPass);

/// What the sources of a person who links a record in each catalog say.
fn says(commons: SourceState, discogs: SourceState) -> SourcesSnapshot {
    SourcesSnapshot {
        sources: vec![
            (FetchedSource::MusicBrainz, SourceState::Answered(SourceValues::default())),
            (FetchedSource::Discogs, discogs),
            (FetchedSource::Wikipedia, SourceState::Answered(SourceValues::default())),
            (FetchedSource::Commons, commons),
        ],
        musicbrainz_busy: false,
    }
}

fn shows(urls: &[&str]) -> SourceState {
    SourceState::Answered(SourceValues {
        pictures: urls.iter().map(ToString::to_string).collect(),
        ..SourceValues::default()
    })
}

fn kept(id: &str, is_main: bool, origin_url: Option<&str>) -> BridgePersonPicture {
    BridgePersonPicture {
        picture_id: id.to_string(),
        image: bae_records::person_picture_ref(id, Some("v1".to_string())),
        is_main,
        origin_url: origin_url.map(str::to_string),
        discogs_page: None,
    }
}

fn library(pictures: Vec<BridgePersonPicture>) -> BridgePersonPictures {
    BridgePersonPictures { count: u32::try_from(pictures.len()).unwrap(), pictures }
}

fn discogs_page() -> url::Url {
    url::Url::parse("https://www.discogs.com/artist/510001").unwrap()
}

fn gallery(
    browsed: &[FetchedSource],
    snapshot: &SourcesSnapshot,
    pictures: Vec<BridgePersonPicture>,
) -> BridgePersonGallery {
    BridgePersonGallery::of(browsed, snapshot, &library(pictures), Some(&discogs_page()))
}

/// What a group is, with its pictures' ids.
#[derive(Debug, PartialEq)]
enum Group {
    Library(Vec<String>),
    From(BridgeFetchedSource, Vec<String>),
    Waiting(BridgeFetchedSource),
}

/// The groups of a gallery with a picture, and the picture it opens on.
fn shown(gallery: &BridgePersonGallery) -> (Vec<Group>, &str) {
    let BridgePersonGallery::Pictures { groups, opens_on, .. } = gallery else {
        panic!("the gallery shows a picture: {gallery:?}");
    };
    let groups = groups
        .iter()
        .map(|group| {
            let ids = group.pictures().iter().map(|picture| picture.id.clone()).collect();
            match group {
                BridgePersonGalleryGroup::Library { .. } => Group::Library(ids),
                BridgePersonGalleryGroup::Source { source, .. } => Group::From(*source, ids),
                BridgePersonGalleryGroup::Waiting { source } => Group::Waiting(*source),
            }
        })
        .collect();
    (groups, &opens_on.id)
}

fn keeps(ids: &[&str]) -> Group {
    Group::Library(ids.iter().map(ToString::to_string).collect())
}

fn from(source: BridgeFetchedSource, id: &str) -> Group {
    Group::From(source, vec![id.to_string()])
}

/// The gallery opens on the main picture. The arrows go through the kept
/// pictures, then Commons', then Discogs', and wrap around.
#[test]
fn the_kept_pictures_come_before_each_sources() {
    let gallery = gallery(
        BOTH,
        &says(shows(&[COMMONS_PICTURE]), shows(&[DISCOGS_PICTURE])),
        vec![kept("one", false, None), kept("two", true, None)],
    );

    let (groups, opens_on) = shown(&gallery);
    assert_eq!(opens_on, "two");
    assert_eq!(
        groups,
        [
            keeps(&["one", "two"]),
            from(BridgeFetchedSource::Commons, COMMONS_PICTURE),
            from(BridgeFetchedSource::Discogs, DISCOGS_PICTURE),
        ]
    );
    let BridgePersonGallery::Pictures { groups, shows_strip, keeps_discogs_line, .. } = &gallery
    else {
        panic!("the gallery shows a picture");
    };
    assert!(*shows_strip && *keeps_discogs_line);
    let walked: Vec<_> = groups
        .iter()
        .flat_map(|group| group.pictures())
        .map(|picture| {
            let around = picture.neighbours.as_ref().expect("one of several");
            (around.previous.as_str(), around.next.as_str())
        })
        .collect();
    assert_eq!(
        walked,
        [
            (DISCOGS_PICTURE, "two"),
            ("one", COMMONS_PICTURE),
            ("two", DISCOGS_PICTURE),
            (COMMONS_PICTURE, "one"),
        ]
    );
    let pages: Vec<_> = groups
        .iter()
        .flat_map(|group| group.pictures())
        .map(|picture| picture.discogs_page.clone())
        .collect();
    assert_eq!(pages, [None, None, None, Some(discogs_page())]);
}

#[test]
fn a_kept_copy_of_a_sources_picture_shows_once() {
    let gallery = gallery(
        BOTH,
        &says(shows(&[COMMONS_PICTURE]), shows(&[DISCOGS_PICTURE])),
        vec![kept("one", true, Some(COMMONS_PICTURE))],
    );
    assert_eq!(
        shown(&gallery).0,
        [keeps(&["one"]), from(BridgeFetchedSource::Discogs, DISCOGS_PICTURE),]
    );
}

/// A kept picture whose file this device lacks has no bytes to show, so the
/// source's own picture stays.
#[test]
fn a_kept_picture_with_no_file_leaves_the_sources_picture() {
    let missing = BridgePersonPicture { image: None, ..kept("one", true, Some(COMMONS_PICTURE)) };
    let gallery = gallery(COMMONS_ALONE, &says(shows(&[COMMONS_PICTURE]), DOWN), vec![missing]);
    let (groups, opens_on) = shown(&gallery);
    assert_eq!(opens_on, COMMONS_PICTURE);
    assert_eq!(groups, [from(BridgeFetchedSource::Commons, COMMONS_PICTURE)]);
}

/// With the mirror of Discogs picked, neither Discogs' pictures nor their
/// addresses show, whatever Discogs says.
#[test]
fn a_gallery_without_discogs_names_it_nowhere() {
    let answered = says(shows(&[COMMONS_PICTURE]), shows(&[DISCOGS_PICTURE]));
    let with_picture = gallery(COMMONS_ALONE, &answered, vec![kept("one", true, None)]);
    assert_eq!(
        shown(&with_picture).0,
        [keeps(&["one"]), from(BridgeFetchedSource::Commons, COMMONS_PICTURE)]
    );

    let none = |commons, discogs| gallery(COMMONS_ALONE, &says(commons, discogs), Vec::new());
    assert_eq!(none(shows(&[]), SourceState::Asking), BridgePersonGallery::NoPictures);
    assert_eq!(none(shows(&[]), SourceState::NeedsKey), BridgePersonGallery::NoPictures);
    assert_eq!(
        none(DOWN, DOWN),
        BridgePersonGallery::Unreachable { sources: vec![BridgeFetchedSource::Commons] }
    );
}

/// Core's answer while Commons is still asked, of a person with a kept
/// picture and one from Discogs, keeps Commons' place between them.
fn assert_commons_keeps_its_place(musicbrainz_busy: bool) {
    let asking = SourcesSnapshot {
        musicbrainz_busy,
        ..says(SourceState::Asking, shows(&[DISCOGS_PICTURE]))
    };
    assert_eq!(
        shown(&gallery(BOTH, &asking, vec![kept("one", true, None)])).0,
        [
            keeps(&["one"]),
            Group::Waiting(BridgeFetchedSource::Commons),
            from(BridgeFetchedSource::Discogs, DISCOGS_PICTURE),
        ]
    );
}

#[test]
fn a_source_still_asked_keeps_its_place() {
    assert_commons_keeps_its_place(false);
}

#[test]
fn a_source_a_busy_musicbrainz_keeps_waiting_keeps_its_place() {
    assert_commons_keeps_its_place(true);
}

/// The groups of a person who keeps one picture, whose sources say
/// `snapshot`, with whether the strip shows. The lone picture has no arrows.
fn lone_picture(snapshot: &SourcesSnapshot) -> (Vec<Group>, bool) {
    let gallery = gallery(BOTH, snapshot, vec![kept("one", true, None)]);
    let BridgePersonGallery::Pictures { opens_on, shows_strip, .. } = &gallery else {
        panic!("the kept picture shows");
    };
    assert_eq!(opens_on.neighbours, None);
    (shown(&gallery).0, *shows_strip)
}

#[test]
fn a_lone_picture_shows_the_strip_while_a_source_is_asked() {
    let (groups, shows_strip) = lone_picture(&says(SourceState::Asking, DOWN));
    assert_eq!(groups, [keeps(&["one"]), Group::Waiting(BridgeFetchedSource::Commons)]);
    assert!(shows_strip);
}

#[test]
fn a_lone_picture_shows_no_strip_once_the_sources_calls_failed() {
    assert_eq!(lone_picture(&says(DOWN, DOWN)), (vec![keeps(&["one"])], false));
}

/// A person who keeps no picture sees the first that a source gives, and
/// otherwise waits until each source has answered. The words then say first
/// that a source is out of reach, then that Discogs needs a key.
#[test]
fn a_person_without_a_photo_sees_a_sources_or_why_there_is_none() {
    let none = |commons, discogs| gallery(BOTH, &says(commons, discogs), Vec::new());

    let found = none(SourceState::Asking, shows(&[DISCOGS_PICTURE]));
    assert_eq!(shown(&found).1, DISCOGS_PICTURE);
    assert_eq!(none(SourceState::Asking, DOWN), BridgePersonGallery::Waiting);
    assert_eq!(
        none(DOWN, SourceState::NeedsKey),
        BridgePersonGallery::Unreachable { sources: vec![BridgeFetchedSource::Commons] }
    );
    assert_eq!(
        none(DOWN, DOWN),
        BridgePersonGallery::Unreachable {
            sources: vec![BridgeFetchedSource::Commons, BridgeFetchedSource::Discogs]
        }
    );
    assert_eq!(none(shows(&[]), SourceState::NeedsKey), BridgePersonGallery::DiscogsNeedsKey);
    assert_eq!(none(shows(&[]), shows(&[])), BridgePersonGallery::NoPictures);
}
