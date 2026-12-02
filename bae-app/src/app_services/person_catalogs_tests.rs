use super::*;
use bae_catalogs::person_sources::{PersonSourcesRequest, SourceValues};
use std::collections::HashSet;

/// A snapshot where MusicBrainz gave nothing, Discogs two pictures, Wikipedia
/// needs nothing and Commons could not be reached.
fn snapshot() -> SourcesSnapshot {
    let mut snapshot = SourcesSnapshot::asking(&PersonSourcesRequest {
        musicbrainz: Some("mb-1".to_string()),
        discogs: Some("7".to_string()),
        ..PersonSourcesRequest::default()
    });
    snapshot.sources = vec![
        (FetchedSource::MusicBrainz, SourceState::Answered(SourceValues::default())),
        (
            FetchedSource::Discogs,
            SourceState::Answered(SourceValues {
                pictures: vec![
                    "https://img.test/one.jpg".into(),
                    "https://img.test/two.jpg".into(),
                ],
                ..SourceValues::default()
            }),
        ),
        (FetchedSource::Wikipedia, SourceState::Asking),
        (FetchedSource::Commons, SourceState::Unreachable),
    ];
    snapshot
}

/// Each source's pictures are marked kept when the person's kept pictures
/// copy their address; sources that gave none, are asking or failed keep
/// their state.
#[test]
fn a_source_picture_is_kept_when_a_kept_picture_copies_it() {
    let copies = HashSet::from(["https://img.test/two.jpg".to_string()]);

    let pictures = PersonSourcePictures::of(&snapshot(), &copies);

    let picture = |url: &str, kept| SourcePicture { url: url.to_string(), kept };
    assert_eq!(
        pictures.sources,
        [
            (FetchedSource::MusicBrainz, SourcePicturesState::Answered(vec![])),
            (
                FetchedSource::Discogs,
                SourcePicturesState::Answered(vec![
                    picture("https://img.test/one.jpg", false),
                    picture("https://img.test/two.jpg", true),
                ])
            ),
            (FetchedSource::Wikipedia, SourcePicturesState::Asking),
            (FetchedSource::Commons, SourcePicturesState::Unreachable),
        ]
    );
}
