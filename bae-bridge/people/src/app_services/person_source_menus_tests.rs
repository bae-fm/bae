use super::*;
use bae_catalogs::person_sources::{PersonSourcesRequest, SourceFailure, SourceLink, SourceValues};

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

/// A field's menu lists the value each of its sources gives in the shown
/// language, a missing value as nothing, and never lists Wikimedia Commons,
/// which gives pictures only. The bio's menu has no MusicBrainz, which gives
/// no bio.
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
        None,
    )
    .linked();

    fn row<V>(source: PersonSource, state: MenuState<V>) -> MenuRow<V> {
        MenuRow { source, state }
    }
    use PersonSource::{Discogs, MusicBrainz, Wikipedia};
    assert_eq!(
        menus.name.rows,
        [
            row(MusicBrainz, MenuState::Nothing),
            row(Discogs, MenuState::Nothing),
            row(Wikipedia, MenuState::Gives("Wiki Name".to_string())),
        ]
    );
    assert_eq!(
        menus.bio.rows,
        [
            row(Discogs, MenuState::Nothing),
            row(Wikipedia, MenuState::Gives("Svensk bio.".to_string())),
        ]
    );
    // A link a source gives for no language is in every language.
    assert_eq!(
        menus.links.rows,
        [
            row(MusicBrainz, MenuState::Nothing),
            row(
                Discogs,
                MenuState::Gives(vec![
                    "https://all.test/a".to_string(),
                    "https://all.test/b".to_string()
                ])
            ),
            row(Wikipedia, MenuState::Gives(vec!["https://sv.wikipedia.test/a".to_string()])),
        ]
    );
    assert!(menus.name.unreachable.is_none());
}

/// A source that is still asking or needs the key keeps its row, and one
/// that cannot be reached leaves its rows to the one line that names it.
#[test]
fn an_unreachable_source_is_named_in_one_line_not_listed() {
    let menus = SourceMenus::of(
        &snapshot([
            gives("Music Name"),
            SourceState::NeedsKey,
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
        ]),
        "en",
        None,
    )
    .linked();

    assert_eq!(
        menus.name.rows,
        [
            MenuRow {
                source: PersonSource::MusicBrainz,
                state: MenuState::Gives("Music Name".to_string())
            },
            MenuRow { source: PersonSource::Discogs, state: MenuState::NeedsKey },
        ]
    );
    assert_eq!(menus.name.unreachable, Some(vec![PersonSource::Wikipedia]));
    assert_eq!(menus.bio.unreachable, Some(vec![PersonSource::Wikipedia]));
    assert_eq!(
        menus.bio.rows,
        [MenuRow { source: PersonSource::Discogs, state: MenuState::NeedsKey }]
    );

    let asking = SourceMenus::of(
        &snapshot([
            SourceState::Asking,
            SourceState::Asking,
            SourceState::Asking,
            SourceState::Asking,
        ]),
        "en",
        None,
    )
    .linked();
    assert!(asking.links.rows.iter().all(|row| row.state == MenuState::Asking));
    assert_eq!(asking.links.rows.len(), 3);
}

/// With every source out of reach, a menu has no row and names every
/// source of its field, in the order sources show.
#[test]
fn offline_a_menu_names_every_source_and_lists_none() {
    let offline = SourceMenus::of(
        &snapshot([
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
        ]),
        "en",
        None,
    )
    .linked();

    assert!(offline.bio.rows.is_empty());
    assert_eq!(offline.bio.unreachable, Some(vec![PersonSource::Discogs, PersonSource::Wikipedia]));
    let every = vec![PersonSource::MusicBrainz, PersonSource::Discogs, PersonSource::Wikipedia];
    assert_eq!(offline.name.unreachable, Some(every.clone()));
    assert_eq!(offline.links.unreachable, Some(every));
}

#[test]
fn a_menu_that_lists_a_discogs_value_names_the_discogs_page() {
    let discogs_page = url::Url::parse("https://www.discogs.com/artist/510001").unwrap();
    let discogs = SourceValues {
        bios: [("en".to_string(), "Discogs bio.".to_string())].into(),
        ..SourceValues::default()
    };
    let menus = SourceMenus::of(
        &snapshot([
            gives("Music Name"),
            SourceState::Answered(discogs),
            SourceState::Asking,
            SourceState::Asking,
        ]),
        "en",
        Some(&discogs_page),
    )
    .linked();

    assert_eq!(menus.bio.discogs_page, Some(discogs_page));
    // Discogs gave no name and no links, so those menus show none of its data.
    assert_eq!((menus.name.discogs_page, menus.links.discogs_page), (None, None));
}

/// The sources a *Pictures* with a Discogs section lists.
const BOTH: &[FetchedSource] = &[FetchedSource::Commons, FetchedSource::Discogs];

/// The sources a *Pictures* without one lists.
const COMMONS_ALONE: &[FetchedSource] = &[FetchedSource::Commons];

/// A *Pictures* without a Discogs section lists Commons' section and address
/// alone, though Discogs answered with a picture.
#[test]
fn pictures_without_discogs_list_commons_alone() {
    let pictures = |url: &str| {
        SourceState::Answered(SourceValues {
            pictures: vec![url.to_string()],
            ..SourceValues::default()
        })
    };
    let answered = snapshot([
        SourceState::Asking,
        pictures("https://img.test/discogs.jpg"),
        SourceState::Asking,
        pictures("https://img.test/commons.jpg"),
    ]);
    assert_eq!(
        SourcePictureSections::addresses(COMMONS_ALONE, &answered),
        ["https://img.test/commons.jpg"]
    );
    let kept = [("https://img.test/commons.jpg".to_string(), false)];
    let shown = SourcePictureSections::of(COMMONS_ALONE, &answered, &kept, None);
    let sources: Vec<_> = shown.sections.iter().map(|section| section.source).collect();
    assert_eq!(sources, [FetchedSource::Commons]);
}

#[test]
fn pictures_without_discogs_do_not_name_it_as_still_asked() {
    let asking = snapshot([
        SourceState::Asking,
        SourceState::Asking,
        SourceState::Asking,
        SourceState::Asking,
    ]);
    let shown = SourcePictureSections::of(COMMONS_ALONE, &asking, &[], None);
    assert_eq!(shown.asking, Some(AskingSources::Named(vec![FetchedSource::Commons])));
    assert!(shown.sections.is_empty());
}

#[test]
fn pictures_without_discogs_do_not_name_it_as_out_of_reach() {
    let offline = snapshot([
        SourceState::Unreachable(SourceFailure::MayPass),
        SourceState::Unreachable(SourceFailure::MayPass),
        SourceState::Unreachable(SourceFailure::MayPass),
        SourceState::Unreachable(SourceFailure::MayPass),
    ]);
    let shown = SourcePictureSections::of(COMMONS_ALONE, &offline, &[], None);
    assert_eq!(shown.unreachable, Some(vec![FetchedSource::Commons]));
    assert!(shown.sections.is_empty());
}

#[test]
fn pictures_without_discogs_do_not_ask_for_its_key() {
    let needs_key = snapshot([
        SourceState::Asking,
        SourceState::NeedsKey,
        SourceState::Asking,
        SourceState::Answered(SourceValues::default()),
    ]);
    assert!(SourcePictureSections::of(COMMONS_ALONE, &needs_key, &[], None).sections.is_empty());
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
    let discogs_page = url::Url::parse("https://www.discogs.com/artist/510001").unwrap();
    // The library's answer for the addresses the snapshot shows, in order.
    let kept = [
        ("https://img.test/one.jpg".to_string(), false),
        ("https://img.test/two.jpg".to_string(), true),
    ];
    let shown = SourcePictureSections::of(
        BOTH,
        &snapshot([
            pictures(&["https://never.test/shown.jpg"]),
            pictures(&["https://img.test/one.jpg", "https://img.test/two.jpg"]),
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Answered(SourceValues::default()),
        ]),
        &kept,
        Some(&discogs_page),
    );
    assert_eq!(
        shown.sections,
        [PictureSection {
            source: FetchedSource::Discogs,
            state: PicturesState::Pictures {
                pictures: vec![
                    SourcePicture { url: "https://img.test/one.jpg".into(), kept: false },
                    SourcePicture { url: "https://img.test/two.jpg".into(), kept: true },
                ],
                discogs_page: Some(discogs_page.clone()),
            }
        }]
    );
    assert!(shown.unreachable.is_none());

    let waiting = SourcePictureSections::of(
        BOTH,
        &snapshot([
            SourceState::Asking,
            SourceState::NeedsKey,
            SourceState::Asking,
            SourceState::Unreachable(SourceFailure::MayPass),
        ]),
        &[],
        Some(&discogs_page),
    );
    assert_eq!(
        waiting.sections,
        [PictureSection { source: FetchedSource::Discogs, state: PicturesState::NeedsKey }]
    );
    assert_eq!(waiting.unreachable, Some(vec![FetchedSource::Commons]));
    assert!(waiting.asking.is_none(), "a source that needs a key or can't be reached isn't asked");

    let asking = SourcePictureSections::of(
        BOTH,
        &snapshot([
            SourceState::Asking,
            SourceState::Asking,
            SourceState::Asking,
            SourceState::Asking,
        ]),
        &[],
        Some(&discogs_page),
    );
    let named = AskingSources::Named(vec![FetchedSource::Commons, FetchedSource::Discogs]);
    assert_eq!(asking.asking, Some(named));
    assert!(asking.sections.is_empty(), "a source still asked has no section");

    let offline = SourcePictureSections::of(
        BOTH,
        &snapshot([
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
            SourceState::Unreachable(SourceFailure::MayPass),
        ]),
        &[],
        Some(&discogs_page),
    );
    assert!(offline.sections.is_empty());
    assert_eq!(offline.unreachable, Some(vec![FetchedSource::Commons, FetchedSource::Discogs]));
}

/// Only Discogs' section names the Discogs page.
#[test]
fn only_the_discogs_section_names_the_discogs_page() {
    let pictures = |url: &str| {
        SourceState::Answered(SourceValues {
            pictures: vec![url.to_string()],
            ..SourceValues::default()
        })
    };
    let discogs_page = url::Url::parse("https://www.discogs.com/artist/510001").unwrap();

    let shown = SourcePictureSections::of(
        BOTH,
        &snapshot([
            SourceState::Asking,
            pictures("https://img.test/one.jpg"),
            SourceState::Asking,
            pictures("https://img.test/two.jpg"),
        ]),
        &[
            ("https://img.test/two.jpg".to_string(), false),
            ("https://img.test/one.jpg".to_string(), false),
        ],
        Some(&discogs_page),
    );

    let pages: Vec<_> = shown
        .sections
        .into_iter()
        .map(|section| match section.state {
            PicturesState::Pictures { discogs_page, .. } => (section.source, discogs_page),
            PicturesState::NeedsKey => panic!("both sources answered"),
        })
        .collect();
    assert_eq!(
        pages,
        [(FetchedSource::Commons, None), (FetchedSource::Discogs, Some(discogs_page))]
    );
}

/// A busy MusicBrainz shows on each field's menu while the sources ask, and in place of the
/// names of the sources still asked on the pictures sheet, which says nothing of the wait once
/// the sources that give pictures have answered.
#[test]
fn a_busy_musicbrainz_shows_on_the_menus_and_the_pictures_line() {
    let busy = |states| {
        let mut snapshot = snapshot(states);
        snapshot.musicbrainz_busy = true;
        snapshot
    };
    let asking =
        busy([SourceState::Asking, SourceState::Asking, SourceState::Asking, SourceState::Asking]);

    let menus = SourceMenus::of(&asking, "en", None).linked();
    assert!(menus.name.musicbrainz_busy);
    assert!(menus.bio.musicbrainz_busy);
    assert!(menus.links.musicbrainz_busy);
    let pictures = SourcePictureSections::of(BOTH, &asking, &[], None);
    assert_eq!(pictures.asking, Some(AskingSources::MusicBrainzBusy));

    let answered = SourceState::Answered(SourceValues::default());
    let pictured = busy([SourceState::Asking, answered.clone(), SourceState::Asking, answered]);
    assert_eq!(SourcePictureSections::of(BOTH, &pictured, &[], None).asking, None);
}

/// A person who links no record has no source to ask, which the answer says
/// apart from sources that can't be reached, whose menus have no row either.
#[test]
fn a_person_who_links_no_record_has_no_source_menus() {
    let unlinked = SourcesSnapshot::asking(&PersonSourcesRequest::default());

    assert_eq!(SourceMenus::of(&unlinked, "en", None), SourceMenus::NoLinkedRecord);
}
