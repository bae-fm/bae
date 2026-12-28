use super::*;
use crate::catalog::LookupCatalog;
use crate::person_sources::SourceLink;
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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships)
        .expect("every source answered");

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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships)
        .expect("every source answered");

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
/// else from Discogs, and an end no catalog names anyone at is none; a fill
/// that asks for no memberships has none.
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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships)
        .expect("every source answered");

    assert_eq!(
        fill.memberships,
        Some(FilledMemberships {
            members: Some(vec![member(LookupCatalog::MusicBrainz, "mb-a", &["bass"])]),
            bands: Some(vec![member(LookupCatalog::Discogs, "2", &[])]),
        })
    );
    let unasked = PersonFill::of(&answered, &languages(), FillReach::WithoutMemberships)
        .expect("every source answered");
    assert_eq!(unasked.memberships, None, "a fill that asks for no memberships has none");

    let unnamed = PersonFill::of(
        &snapshot(vec![(
            FetchedSource::MusicBrainz,
            SourceState::Answered(SourceValues::default()),
        )]),
        &languages(),
        FillReach::WithMemberships,
    )
    .expect("every source answered");
    assert_eq!(unnamed.memberships, Some(FilledMemberships { members: None, bands: None }));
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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships);

    assert_eq!(
        fill,
        Ok(PersonFill {
            texts: vec![FilledText {
                language: "fr".into(),
                bio: Some(FilledBio {
                    text: "Wikipédia le dit.".into(),
                    source: BioSource::Wikipedia,
                }),
                links: vec![],
            }],
            memberships: Some(FilledMemberships::default()),
            says: None,
            other_names: vec![],
        })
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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships).unwrap();

    assert_eq!(fill.says, Some(says));
}

/// A source the fill reads that could not be reached fails the fill, named
/// in the sources' order; Commons, which a fill doesn't read, fails nothing.
#[test]
fn an_unreachable_source_fails_the_fill() {
    let answered = |musicbrainz, wikipedia| {
        snapshot(vec![
            (FetchedSource::MusicBrainz, musicbrainz),
            (FetchedSource::Wikipedia, wikipedia),
            (FetchedSource::Commons, SourceState::Unreachable),
        ])
    };
    let fill = |snapshot: &SourcesSnapshot| {
        PersonFill::of(snapshot, &languages(), FillReach::WithMemberships)
    };

    assert_eq!(
        fill(&answered(SourceState::Unreachable, SourceState::Unreachable)),
        Err(SourceUnreachable(FetchedSource::MusicBrainz))
    );
    assert_eq!(
        fill(&answered(SourceState::Answered(SourceValues::default()), SourceState::Unreachable)),
        Err(SourceUnreachable(FetchedSource::Wikipedia))
    );
    assert!(fill(&answered(
        SourceState::Answered(SourceValues::default()),
        SourceState::Answered(SourceValues::default())
    ))
    .is_ok());
}

/// A person's lookup names the person when trying again can pass: a source
/// out of reach or a picture whose download failed. A picture that is no
/// image fails the same way each time, so it keeps its own class.
#[test]
fn a_failed_lookup_names_the_person_only_when_trying_again_can_pass() {
    use bae_diagnostics::UiErrorCategory as C;
    let failed = |failure| PersonLookupFailed { name: "Test Person".to_string(), failure };
    let named = C::PersonLookupFailed { person: "Test Person".to_string() };

    assert_eq!(
        failed(PersonFetchError::Unreachable(SourceUnreachable(FetchedSource::Wikipedia)))
            .category(),
        named
    );
    let unavailable = crate::remote_image::RemoteImageError::at(
        "https://i.discogs.com/person.jpg",
        crate::remote_image::RemoteImageFailure::Status {
            status: 503,
            detail: "unavailable".to_string(),
        },
    );
    assert_eq!(
        failed(PersonFetchError::Picture(PictureFetchError::Image(
            bae_diagnostics::CategorizedError::new(unavailable.category(), unavailable)
        )))
        .category(),
        named
    );
    assert_eq!(
        failed(PersonFetchError::Picture(PictureFetchError::Resize(
            bae_diagnostics::ResizeError::Image { detail: "not an image".to_string() }
        )))
        .category(),
        C::CatalogAnswerUnreadable { catalog: "Discogs".to_string() }
    );
}

/// A report of a failed lookup names why the fetch failed, down to the
/// catalog's error.
#[test]
fn a_failed_lookups_report_names_its_causes() {
    let failed = PersonLookupFailed {
        name: "Test Person".to_string(),
        failure: PersonFetchError::Picture(PictureFetchError::Catalog(
            crate::CatalogError::DiscogsNotConfigured,
        )),
    };

    assert_eq!(
        bae_diagnostics::ErrorFields::of(&failed).iter().collect::<Vec<_>>(),
        [(
            "kind",
            "PersonLookupFailed > PersonFetchError::Picture > PictureFetchError::Catalog \
             > CatalogError::DiscogsNotConfigured"
                .to_string()
        )]
    );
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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships)
        .expect("every source answered");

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

    let fill = PersonFill::of(&answered, &languages(), FillReach::WithMemberships)
        .expect("a source that needs a key does not fail the fill");

    assert_eq!(fill.other_names, ["Alias"]);
}
