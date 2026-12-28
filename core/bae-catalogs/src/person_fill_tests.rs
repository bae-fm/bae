use super::*;
use crate::catalog::LookupCatalog;
use crate::person_sources::{SourceFailure, SourceLink, SourceState};
use std::collections::BTreeMap;

fn languages() -> Vec<String> {
    vec!["en".to_string(), "de".to_string(), "fr".to_string()]
}

fn link(language: Option<&str>, url: &str) -> SourceLink {
    SourceLink { language: language.map(str::to_string), url: url.to_string() }
}

fn bios(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(language, bio)| (language.to_string(), bio.to_string())).collect()
}

fn member(catalog: LookupCatalog, id: &str, instruments: &[&str]) -> CatalogMembership {
    CatalogMembership {
        catalog,
        id: id.to_string(),
        name: format!("Member {id}"),
        instruments: instruments.iter().map(|instrument| instrument.to_string()).collect(),
    }
}

fn snapshot(sources: Vec<(FetchedSource, SourceState)>) -> SourcesSnapshot {
    SourcesSnapshot { sources, musicbrainz_busy: false }
}

/// Each language takes Wikipedia's bio where Wikipedia has an article in it,
/// else Discogs' bio in it, and a language neither gives a bio or a link in
/// gets no text.
#[test]
fn each_language_takes_wikipedias_bio_else_discogs() {
    let answered = snapshot(vec![
        (FetchedSource::MusicBrainz, SourceState::Answered(SourceValues::default())),
        (
            FetchedSource::Discogs,
            SourceState::Answered(SourceValues {
                bios: bios(&[("en", "Discogs says so.")]),
                ..SourceValues::default()
            }),
        ),
        (
            FetchedSource::Wikipedia,
            SourceState::Answered(SourceValues {
                bios: bios(&[("de", "Wikipedia sagt es.")]),
                ..SourceValues::default()
            }),
        ),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(
        fill.texts,
        [
            FilledText {
                language: "en".into(),
                bio: Some(FilledBio {
                    text: "Discogs says so.".into(),
                    source: BioSource::Discogs
                }),
                links: vec![],
            },
            FilledText {
                language: "de".into(),
                bio: Some(FilledBio {
                    text: "Wikipedia sagt es.".into(),
                    source: BioSource::Wikipedia,
                }),
                links: vec![],
            },
        ]
    );
}

/// A language's links are every answering source's links for it or for every
/// language, each once, and an address that is no web address is left out.
#[test]
fn a_languages_links_gather_every_sources_links() {
    let answered = snapshot(vec![
        (
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues {
                links: vec![
                    link(None, "https://example.test/home"),
                    link(None, "https://www.wikidata.org/wiki/Q42"),
                ],
                ..SourceValues::default()
            }),
        ),
        (
            FetchedSource::Discogs,
            SourceState::Answered(SourceValues {
                links: vec![link(None, " https://example.test/home "), link(None, "not a link")],
                ..SourceValues::default()
            }),
        ),
        (
            FetchedSource::Wikipedia,
            SourceState::Answered(SourceValues {
                links: vec![link(Some("de"), "https://de.wikipedia.org/wiki/Test")],
                ..SourceValues::default()
            }),
        ),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    let links: Vec<(&str, Vec<&str>)> = fill
        .texts
        .iter()
        .map(|text| (text.language.as_str(), text.links.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        links,
        [
            ("en", vec!["https://example.test/home", "https://www.wikidata.org/wiki/Q42"]),
            (
                "de",
                vec![
                    "https://example.test/home",
                    "https://www.wikidata.org/wiki/Q42",
                    "https://de.wikipedia.org/wiki/Test",
                ]
            ),
            ("fr", vec!["https://example.test/home", "https://www.wikidata.org/wiki/Q42"]),
        ]
    );
}

/// The members and the bands each come from MusicBrainz where it names any,
/// else from Discogs, and an end no catalog names anyone at is none.
#[test]
fn memberships_take_musicbrainz_where_it_names_any_else_discogs() {
    let answered = snapshot(vec![
        (
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues {
                members: vec![member(LookupCatalog::MusicBrainz, "mb-a", &["bass"])],
                ..SourceValues::default()
            }),
        ),
        (
            FetchedSource::Discogs,
            SourceState::Answered(SourceValues {
                members: vec![member(LookupCatalog::Discogs, "1", &[])],
                bands: vec![member(LookupCatalog::Discogs, "2", &[])],
                ..SourceValues::default()
            }),
        ),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(
        fill.memberships,
        FilledMemberships {
            members: Some(vec![member(LookupCatalog::MusicBrainz, "mb-a", &["bass"])]),
            bands: Some(vec![member(LookupCatalog::Discogs, "2", &[])]),
        }
    );
    let unnamed = PersonFill::of(
        &snapshot(vec![(
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues::default()),
        )]),
        &languages(),
    );
    assert_eq!(unnamed.memberships, FilledMemberships::default());
}

/// A Discogs record bae holds no key to ask about gives nothing, and the
/// sources that answered still fill the person.
#[test]
fn discogs_without_a_key_gives_nothing() {
    let answered = snapshot(vec![
        (FetchedSource::Discogs, SourceState::NeedsKey),
        (
            FetchedSource::Wikipedia,
            SourceState::Answered(SourceValues {
                bios: bios(&[("fr", "Wikipédia le dit.")]),
                ..SourceValues::default()
            }),
        ),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(
        fill,
        PersonFill {
            texts: vec![FilledText {
                language: "fr".into(),
                bio: Some(FilledBio {
                    text: "Wikipédia le dit.".into(),
                    source: BioSource::Wikipedia,
                }),
                links: vec![],
            }],
            ..PersonFill::default()
        }
    );
}

/// What MusicBrainz says of the person in its short fields goes with the
/// fill; no other source says it.
#[test]
fn the_fill_takes_what_musicbrainz_says() {
    let says = crate::musicbrainz::MbArtistSays {
        disambiguation: Some("the test group".into()),
        ..Default::default()
    };
    let answered = snapshot(vec![(
        FetchedSource::MusicBrainz,
        SourceState::Answered(SourceValues { says: Some(says.clone()), ..SourceValues::default() }),
    )]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(fill.says, Some(says));
}

/// Answers of MusicBrainz, Discogs and Wikipedia that each give something,
/// except the source `unreachable`.
fn all_but(unreachable: FetchedSource) -> SourcesSnapshot {
    let values = |source| match source {
        FetchedSource::MusicBrainz => SourceValues {
            links: vec![link(None, "https://example.test/home")],
            members: vec![member(LookupCatalog::MusicBrainz, "mb-a", &[])],
            other_names: vec!["Alias".into()],
            ..SourceValues::default()
        },
        FetchedSource::Discogs => SourceValues {
            bios: bios(&[("en", "Discogs says so."), ("fr", "Discogs le dit.")]),
            members: vec![member(LookupCatalog::Discogs, "1", &[])],
            ..SourceValues::default()
        },
        _ => {
            SourceValues { bios: bios(&[("fr", "Wikipédia le dit.")]), ..SourceValues::default() }
        }
    };
    snapshot(
        [FetchedSource::MusicBrainz, FetchedSource::Discogs, FetchedSource::Wikipedia]
            .into_iter()
            .map(|source| {
                let state = if source == unreachable {
                    SourceState::Unreachable(SourceFailure::MayPass)
                } else {
                    SourceState::Answered(values(source))
                };
                (source, state)
            })
            .collect(),
    )
}

/// Each language's bio, and how many links it has.
fn bios_and_links(fill: &PersonFill) -> Vec<(&str, Option<&str>, usize)> {
    fill.texts
        .iter()
        .map(|text| {
            let bio = text.bio.as_ref().map(|bio| bio.text.as_str());
            (text.language.as_str(), bio, text.links.len())
        })
        .collect()
}

/// A source out of reach keeps back the fields it could give a preferred
/// value or add to, since a person keeps what they have: the other sources'
/// fields are stored.
#[test]
fn an_unreachable_source_keeps_back_the_fields_it_decides() {
    let mb_members = Some(vec![member(LookupCatalog::MusicBrainz, "mb-a", &[])]);

    let fill = PersonFill::of(&all_but(FetchedSource::Wikipedia), &languages());
    assert!(fill.texts.is_empty(), "Wikipedia's bio comes first, and it adds links: {fill:?}");
    assert_eq!(fill.memberships.members, mb_members);
    assert_eq!(fill.other_names, ["Alias"]);

    let fill = PersonFill::of(&all_but(FetchedSource::MusicBrainz), &languages());
    assert_eq!(
        bios_and_links(&fill),
        [("en", Some("Discogs says so."), 0), ("fr", Some("Wikipédia le dit."), 0)]
    );
    assert_eq!(fill.memberships, FilledMemberships::default(), "MusicBrainz' members come first");

    let fill = PersonFill::of(&all_but(FetchedSource::Discogs), &languages());
    assert_eq!(bios_and_links(&fill), [("fr", Some("Wikipédia le dit."), 0)]);
    assert_eq!(fill.memberships.members, mb_members);
}

/// Commons, which gives no field, keeps nothing back.
#[test]
fn an_unreachable_commons_keeps_nothing_back() {
    let answered = snapshot(vec![
        (
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues {
                links: vec![link(None, "https://example.test/home")],
                ..SourceValues::default()
            }),
        ),
        (FetchedSource::Commons, SourceState::Unreachable(SourceFailure::MayPass)),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(fill.texts.len(), 3);
}

/// A failed download of a picture is tried again, and bytes that are no image
/// count as no picture.
#[test]
fn only_bytes_that_are_no_image_count_as_no_picture() {
    let unavailable = crate::remote_image::RemoteImageError::at(
        "https://i.discogs.com/person.jpg",
        crate::remote_image::RemoteImageFailure::Status {
            status: 503,
            detail: "unavailable".to_string(),
        },
    );
    let download = PictureFetchError::Image(bae_diagnostics::CategorizedError::new(
        unavailable.category(),
        unavailable,
    ));
    assert!(!download.says_no_picture());

    let unreadable =
        PictureFetchError::Resize(ResizeError::Image { detail: "not an image".to_string() });
    assert!(unreadable.says_no_picture());
}

/// A person's other names are MusicBrainz' aliases, then Discogs' name
/// variations, each with its spaces trimmed and no blank one.
#[test]
fn the_other_names_are_musicbrainz_aliases_then_discogs_variations() {
    let answered = snapshot(vec![
        (
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues {
                other_names: vec![" Alias One ".into(), "  ".into(), "Alias Two".into()],
                ..SourceValues::default()
            }),
        ),
        (
            FetchedSource::Discogs,
            SourceState::Answered(SourceValues {
                other_names: vec!["Variation".into(), "".into()],
                ..SourceValues::default()
            }),
        ),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(fill.other_names, ["Alias One", "Alias Two", "Variation"]);
}

/// A Discogs source that needs a key adds no names.
#[test]
fn a_source_that_needs_a_key_gives_no_other_names() {
    let answered = snapshot(vec![
        (
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues {
                other_names: vec!["Alias".into()],
                ..SourceValues::default()
            }),
        ),
        (FetchedSource::Discogs, SourceState::NeedsKey),
    ]);

    let fill = PersonFill::of(&answered, &languages());

    assert_eq!(fill.other_names, ["Alias"]);
}
