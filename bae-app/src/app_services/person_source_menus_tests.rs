use super::*;
use bae_catalogs::person_sources::{PersonSourcesRequest, SourceLink, SourceValues};

fn snapshot(states: [SourceState; 4]) -> SourcesSnapshot {
    let mut snapshot = SourcesSnapshot::asking(&PersonSourcesRequest {
        musicbrainz: Some("mb-1".to_string()),
        discogs: Some("7".to_string()),
        ..PersonSourcesRequest::default()
    });
    let [musicbrainz, discogs, wikipedia, commons] = states;
    snapshot.sources = vec![
        (FetchedSource::MusicBrainz, musicbrainz),
        (FetchedSource::Discogs, discogs),
        (FetchedSource::Wikipedia, wikipedia),
        (FetchedSource::Commons, commons),
    ];
    snapshot
}

fn link(language: Option<&str>, url: &str) -> SourceLink {
    SourceLink { language: language.map(str::to_string), url: url.to_string() }
}

fn gives(name: &str) -> SourceState {
    SourceState::Answered(SourceValues { name: Some(name.to_string()), ..SourceValues::default() })
}

/// A field's menu lists the value each source gives in the shown language, a
/// missing value as nothing, and never lists Wikimedia Commons, which gives
/// pictures only.
#[test]
fn each_menu_lists_what_the_sources_give_in_the_shown_language() {
    let wikipedia = SourceValues {
        name: Some("Wiki Name".to_string()),
        bios: [
            ("en".to_string(), "English bio.".to_string()),
            ("sv".to_string(), "Svensk bio.".to_string()),
        ]
        .into(),
        links: vec![
            link(Some("en"), "https://en.wikipedia.test/a"),
            link(Some("sv"), "https://sv.wikipedia.test/a"),
        ],
        ..SourceValues::default()
    };
    let discogs = SourceValues {
        bios: [("en".to_string(), "Discogs bio.".to_string())].into(),
        links: vec![link(None, "https://all.test/a"), link(None, "https://all.test/b")],
        ..SourceValues::default()
    };
    let menus = SourceMenus::of(
        &snapshot([
            SourceState::Answered(SourceValues::default()),
            SourceState::Answered(discogs),
            SourceState::Answered(wikipedia),
            SourceState::Answered(SourceValues {
                pictures: vec!["https://img.test/one.jpg".to_string()],
                ..SourceValues::default()
            }),
        ]),
        "sv",
    );

    let row = |source, state| MenuRow { source, state };
    use PersonSource::{Discogs, MusicBrainz, Wikipedia};
    assert_eq!(
        menus.name.rows,
        [
            row(MusicBrainz, MenuState::Nothing),
            row(Discogs, MenuState::Nothing),
            row(Wikipedia, MenuState::Gives(FieldValue::Text("Wiki Name".into()))),
        ]
    );
    assert_eq!(
        menus.bio.rows,
        [
            row(MusicBrainz, MenuState::Nothing),
            row(Discogs, MenuState::Nothing),
            row(Wikipedia, MenuState::Gives(FieldValue::Text("Svensk bio.".into()))),
        ]
    );
    // A link a source gives for no language is in every language.
    assert_eq!(
        menus.links.rows,
        [
            row(MusicBrainz, MenuState::Nothing),
            row(
                Discogs,
                MenuState::Gives(FieldValue::Links(vec![
                    "https://all.test/a".into(),
                    "https://all.test/b".into()
                ]))
            ),
            row(
                Wikipedia,
                MenuState::Gives(FieldValue::Links(vec!["https://sv.wikipedia.test/a".into()]))
            ),
        ]
    );
    assert!(menus.name.unreachable.is_empty());
}

/// A source that is still asking or needs the key keeps its row, and one
/// that cannot be reached leaves its rows to the one line that names it.
#[test]
fn an_unreachable_source_is_named_in_one_line_not_listed() {
    let menus = SourceMenus::of(
        &snapshot([
            gives("Music Name"),
            SourceState::NeedsKey,
            SourceState::Unreachable,
            SourceState::Unreachable,
        ]),
        "en",
    );

    assert_eq!(
        menus.name.rows,
        [
            MenuRow {
                source: PersonSource::MusicBrainz,
                state: MenuState::Gives(FieldValue::Text("Music Name".into()))
            },
            MenuRow { source: PersonSource::Discogs, state: MenuState::NeedsKey },
        ]
    );
    assert_eq!(menus.name.unreachable, [PersonSource::Wikipedia]);
    assert_eq!(menus.bio.unreachable, [PersonSource::Wikipedia]);

    let asking = SourceMenus::of(
        &snapshot([
            SourceState::Asking,
            SourceState::Asking,
            SourceState::Asking,
            SourceState::Asking,
        ]),
        "en",
    );
    assert!(asking.links.rows.iter().all(|row| row.state == MenuState::Asking));
    assert_eq!(asking.links.rows.len(), 3);
}

/// With every source out of reach, a menu has no row and names every
/// source, in the order sources show.
#[test]
fn offline_a_menu_names_every_source_and_lists_none() {
    let offline = SourceMenus::of(
        &snapshot([
            SourceState::Unreachable,
            SourceState::Unreachable,
            SourceState::Unreachable,
            SourceState::Unreachable,
        ]),
        "en",
    );

    assert!(offline.bio.rows.is_empty());
    assert_eq!(
        offline.bio.unreachable,
        [PersonSource::MusicBrainz, PersonSource::Discogs, PersonSource::Wikipedia]
    );
}

/// The pictures screen has a section for Discogs and Wikimedia Commons only
/// while they ask, need the key or show a picture, and names the ones it
/// cannot reach.
#[test]
fn the_pictures_screen_lists_the_sources_with_pictures() {
    let pictures = |urls: &[&str]| {
        SourceState::Answered(SourceValues {
            pictures: urls.iter().map(ToString::to_string).collect(),
            ..SourceValues::default()
        })
    };
    let shown = SourcePictureSections::of(&snapshot([
        pictures(&["https://never.test/shown.jpg"]),
        pictures(&["https://img.test/one.jpg", "https://img.test/two.jpg"]),
        SourceState::Unreachable,
        SourceState::Answered(SourceValues::default()),
    ]));
    assert_eq!(
        shown.sections,
        [PictureSection {
            source: FetchedSource::Discogs,
            state: PicturesState::Pictures(vec![
                "https://img.test/one.jpg".into(),
                "https://img.test/two.jpg".into()
            ])
        }]
    );
    assert!(shown.unreachable.is_empty());

    let waiting = SourcePictureSections::of(&snapshot([
        SourceState::Asking,
        SourceState::NeedsKey,
        SourceState::Asking,
        SourceState::Unreachable,
    ]));
    assert_eq!(
        waiting.sections,
        [PictureSection { source: FetchedSource::Discogs, state: PicturesState::NeedsKey }]
    );
    assert_eq!(waiting.unreachable, [FetchedSource::Commons]);

    let offline = SourcePictureSections::of(&snapshot([
        SourceState::Unreachable,
        SourceState::Unreachable,
        SourceState::Unreachable,
        SourceState::Unreachable,
    ]));
    assert!(offline.sections.is_empty());
    assert_eq!(offline.unreachable, [FetchedSource::Discogs, FetchedSource::Commons]);
}
