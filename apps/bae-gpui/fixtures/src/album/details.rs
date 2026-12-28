//! What the open album's Details sheet and a track's Credits popover show, as their boards draw
//! them.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCopyLine, BridgeCoveredTracks, BridgeCreditLine, BridgeCreditRole,
    BridgeCreditedName, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork,
    BridgeDurationUnits, BridgeEditionLabel, BridgeFactLine, BridgeFactTerm, BridgeNameLink,
    BridgePeopleLine, BridgePersonLink, BridgeReleaseDetails, BridgeReleaseHead,
    BridgeReleaseRecord, BridgeSourceAudioDescriptor, BridgeSourceAudioLayout,
    BridgeSourceAudioSummary, BridgeTermLabel, BridgeTrackCredits, BridgeTrackRun, BridgeWorkPage,
    BridgeWorksHeading,
};
use bae_gpui_fake_core::{FakeAnswers, FakeBridgeHost, FakeLibrary};

use crate::{
    board_picture_bytes, cd_flac,
    main_window::{self, answer_library_picture, LOW_TIDE_HOURS},
    people_picker::picture_of,
};

/// The people of the sheet whose pictures the boards have.
pub const PICTURED: [&str; 5] =
    ["Juno Vale", "Tomas Reye", "Oren Lusk", "Northlight String Quartet", "Mara Quill"];

/// How much of the release's credits the sheet has to show.
#[derive(Clone, Copy)]
pub enum Credits {
    All,
    /// Musicians and Production, one credit each, and neither a label nor a catalog.
    SectionsLeftOut,
    None,
}

/// The release the sheet's head shows, with no catalog linked.
pub fn release_head() -> BridgeReleaseHead {
    let separator = || BridgeTermLabel::Localized { key: "core.audio.list_separator".into() };
    let label = BridgeEditionLabel {
        name: Some("Harbor Records".into()),
        catalog_numbers: vec!["HR-1042".into()],
    };
    BridgeReleaseHead {
        year: Some(1992),
        edition: Some(BridgeFactLine {
            separator: separator(),
            terms: vec![
                BridgeFactTerm::Labels { labels: vec![label] },
                BridgeFactTerm::Worded {
                    label: BridgeTermLabel::Localized { key: "core.pressing.country.us".into() },
                },
            ],
        }),
        phone_edition: None,
        copy: Some(BridgeCopyLine {
            medium: Some(BridgeFactLine {
                separator: separator(),
                terms: vec![BridgeFactTerm::Worded {
                    label: BridgeTermLabel::Verbatim { text: "CD".into() },
                }],
            }),
            length: Some(BridgeDurationUnits::MinutesOnly { minutes: 52 }),
        }),
        audio: Some(BridgeSourceAudioSummary::Uniform {
            descriptor: BridgeSourceAudioDescriptor {
                layout: BridgeSourceAudioLayout::File,
                format: cd_flac(),
            },
        }),
        catalogs: None,
        discogs_page: None,
    }
}

/// The Details of the release of [`LOW_TIDE_HOURS`], with `credits` of its credits. The last two
/// works, after the suite, are `last_works`, on tracks 9 and 10.
pub fn release_details(credits: Credits, last_works: [&str; 2]) -> BridgeReleaseDetails {
    let mut head = release_head();
    if let Credits::SectionsLeftOut = credits {
        head.edition = None;
    } else {
        head.catalogs = Some(
            [
                BridgeCatalog::MusicBrainz,
                BridgeCatalog::Discogs,
                BridgeCatalog::AllMusic,
                BridgeCatalog::AppleMusic,
                BridgeCatalog::Bandcamp,
                BridgeCatalog::Deezer,
                BridgeCatalog::Genius,
                BridgeCatalog::MusikSammler,
                BridgeCatalog::RateYourMusic,
                BridgeCatalog::Spotify,
                BridgeCatalog::Wikidata,
            ]
            .into_iter()
            .map(|catalog| BridgeReleaseRecord {
                catalog,
                url: "https://example.com".parse().expect("a fixed address parses"),
            })
            .collect(),
        );
        let discogs = "https://www.discogs.com/release/1";
        head.discogs_page = Some(discogs.parse().expect("a fixed address parses"));
    }
    BridgeReleaseDetails {
        album_id: LOW_TIDE_HOURS.id.into(),
        title: LOW_TIDE_HOURS.title.into(),
        artist_line: BridgeCreditLine {
            names: vec![BridgeCreditedName {
                name: LOW_TIDE_HOURS.artist.into(),
                join: None,
                link: Some(BridgePersonLink::Artist { id: "mara".into() }),
            }],
        },
        cover: Some(main_window::cover(LOW_TIDE_HOURS.title)),
        head,
        credit_sections: sections(credits, last_works),
    }
}

/// The credits of the fourth track, with the work it records when `work`.
pub fn track_credits(work: bool) -> BridgeTrackCredits {
    let works = BridgeCreditsSection::Works {
        heading: BridgeWorksHeading::Work,
        works: vec![BridgeDetailsWork {
            work_id: "work".into(),
            title: "Low Tide Suite: I. Ebb".into(),
            depth: 0,
            page: BridgeWorkPage::Held { work_id: "work".into() },
            composers: Some(BridgePeopleLine { people: vec![name("Ada Lindqvist")] }),
            tracks: None,
        }],
    };
    let musicians = BridgeCreditsSection::Musicians {
        credits: vec![
            credit("Juno Vale", "Piano", None),
            credit("Tomas Reye", "Double bass", None),
            credit("Northlight String Quartet", "Strings", None),
        ],
    };
    let production = BridgeCreditsSection::Production {
        credits: vec![
            credit("Ines Varga", "Producer", None),
            credit("Pell Marsh", "Engineer", None),
            credit("Pell Marsh", "Mixer", None),
            credit("Leo Brandt", "Mastering", None),
        ],
    };
    BridgeTrackCredits {
        track_id: "track-4".into(),
        title: "Low Tide Hours".into(),
        position_text: "4".into(),
        sections: work.then_some(works).into_iter().chain([musicians, production]).collect(),
    }
}

/// The main window's library with the page of its open album, whose release has `credits` in its
/// Details and whose fourth track has [`track_credits`].
pub fn library(credits: Credits) -> FakeBridgeHost {
    FakeBridgeHost::with_library(sheet_library(credits))
}

/// The library that [`library`] puts behind a host.
pub(crate) fn sheet_library(credits: Credits) -> FakeLibrary {
    let page = super::page();
    let release_id = page.release.id.clone();
    let mut library = super::library_showing(page);

    let mut details = FakeAnswers::default();
    let answer = release_details(credits, ["Harbor Waltz", "Slow Morning"]);
    details.set(release_id, vec![Ok(Some(answer))]);
    library.albums.details = Arc::new(details);

    let mut by_track = FakeAnswers::default();
    let answer = track_credits(true);
    by_track.set(answer.track_id.clone(), vec![Ok(Some(answer))]);
    library.albums.credits = Arc::new(by_track);

    for name in PICTURED {
        answer_library_picture(&library, &picture_of(name), board_picture_bytes(name));
    }
    library
}

/// The person `name`, with their picture when the boards have one.
pub(crate) fn name(name: &str) -> BridgeNameLink {
    BridgeNameLink {
        name: name.into(),
        link: BridgePersonLink::Artist { id: name.into() },
        picture: PICTURED.contains(&name).then(|| picture_of(name)),
    }
}

pub(crate) fn credit(person: &str, role: &str, tracks: Option<&[u32]>) -> BridgeDetailsCredit {
    BridgeDetailsCredit {
        role: BridgeCreditRole {
            role: BridgeTermLabel::Verbatim { text: role.into() },
            qualifiers: Vec::new(),
        },
        people: vec![name(person)],
        picture: None,
        tracks: tracks.map(covered),
    }
}

/// The tracks `tracks`, each run of consecutive tracks as its two ends.
fn covered(tracks: &[u32]) -> BridgeCoveredTracks {
    if let [position] = tracks {
        return BridgeCoveredTracks::One { position: position.to_string() };
    }
    BridgeCoveredTracks::Runs {
        runs: tracks
            .chunk_by(|first, next| first + 1 == *next)
            .map(|run| BridgeTrackRun {
                first: run[0].to_string(),
                last: run[run.len() - 1].to_string(),
                count: run.len() as u32,
            })
            .collect(),
    }
}

pub(crate) fn work(
    title: &str,
    depth: u32,
    composers: &[&str],
    tracks: Option<u32>,
) -> BridgeDetailsWork {
    BridgeDetailsWork {
        work_id: title.into(),
        title: title.into(),
        depth,
        page: BridgeWorkPage::Held { work_id: title.into() },
        composers: (!composers.is_empty()).then(|| BridgePeopleLine {
            people: composers.iter().map(|composer| name(composer)).collect(),
        }),
        tracks: tracks.map(|track| covered(&[track])),
    }
}

fn sections(credits: Credits, [ninth, tenth]: [&str; 2]) -> Vec<BridgeCreditsSection> {
    let musicians = |credits| BridgeCreditsSection::Musicians { credits };
    match credits {
        Credits::None => Vec::new(),
        Credits::SectionsLeftOut => vec![
            musicians(vec![credit("Juno Vale", "Piano", None)]),
            BridgeCreditsSection::Production {
                credits: vec![credit("Ines Varga", "Producer", None)],
            },
        ],
        Credits::All => vec![
            musicians(vec![
                credit("Juno Vale", "Piano", None),
                credit("Tomas Reye", "Double bass", Some(&[1, 3, 4, 7, 9])),
                credit("Oren Lusk", "Drums", Some(&[1, 3, 7])),
                credit("Northlight String Quartet", "Strings", Some(&[4, 9, 10])),
            ]),
            BridgeCreditsSection::Works {
                heading: BridgeWorksHeading::Works,
                works: vec![
                    work("Low Tide Suite", 0, &["Ada Lindqvist"], None),
                    work("I. Ebb", 1, &[], Some(4)),
                    work("II. Slack Water", 1, &[], Some(5)),
                    work("III. Flood", 1, &[], Some(6)),
                    work(ninth, 0, &["Ada Lindqvist"], Some(9)),
                    work(tenth, 0, &["Juno Vale", "Leo Brandt"], Some(10)),
                ],
            },
            BridgeCreditsSection::Production {
                credits: vec![
                    credit("Ines Varga", "Producer", None),
                    credit("Pell Marsh", "Engineer", None),
                    credit("Pell Marsh", "Mixer", Some(&[1, 2, 3, 4, 5, 6])),
                    credit("Ada Lindqvist", "Arranger", Some(&[2, 5])),
                    credit("Leo Brandt", "Mastering", None),
                ],
            },
            BridgeCreditsSection::Other {
                credits: vec![
                    credit("Ines Hart", "Liner notes", None),
                    credit("Mara Quill", "Photography", None),
                    credit("Ada Morrow", "Design", None),
                ],
            },
        ],
    }
}
