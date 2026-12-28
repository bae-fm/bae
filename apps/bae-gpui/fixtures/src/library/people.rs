//! The people that the people boards list, and the page each shows.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeArtistSummary, BridgeCountLabel, BridgeCreditRole,
    BridgeLinkSite, BridgeLinkedRecord, BridgeLookupCatalog, BridgeMembershipDiscogsPages,
    BridgeOtherName, BridgePeopleList, BridgePeopleListRows, BridgePersonBio, BridgePersonHead,
    BridgePersonMember, BridgePersonRoleKey, BridgePersonSection, BridgePersonSectionKind,
    BridgePersonSections, BridgePersonShownText, BridgePersonSource, BridgePersonWork,
    BridgeTermLabel, BridgeWebLink, BridgeWorkSummary,
};
use bae_gpui_fake_core::{FakeLibrary, FakePeopleFixtures};

use crate::{
    board_picture_bytes,
    library::{album, albums, appearance, composers, listing, Listing},
    main_window::{self, answer_library_picture, cover, GridAlbum, Playing},
    stand_in_picture_bytes,
};

/// The track that plays on the people boards.
pub(crate) const PLAYING: Playing = Playing {
    track_id: "track-glass-weather",
    title: "Glass Weather",
    album: GridAlbum {
        id: "album-Glass Weather",
        release_id: "release-Glass Weather",
        title: "Glass Weather",
        artist: "Juno Vale",
        year: 1974,
    },
    duration_ms: 281_000,
    position_ms: 72_000,
    buffered: 0.4,
};

/// The people the Artists boards list.
const ARTISTS: [&str; 5] =
    ["Juno Vale", "Mara Quill", "Northlight String Quartet", "Odile Fen", "Tomas Brell"];

/// The board tiles whose pictures the board stands in for, which have no picture file.
const STOOD_IN: [&str; 2] = ["Bowed Light", "Tide Table"];

/// The picture files of the board tiles that have one.
const PICTURED: [&str; 16] = [
    "Blue Room Sessions",
    "Copper Sky",
    "Driftwood",
    "Field Recordings",
    "Glass Harbor",
    "Glass Weather",
    "Harbor Bells",
    "Late Arrivals",
    "Long Weekend",
    "Low Tide Hours",
    "Midnight Circuit",
    "Northbound",
    "Paper Lanterns",
    "Small Hours",
    "Winter Kitchen",
    "Mara Quill",
];

/// One person of the boards, as their page shows them.
pub struct Person {
    pub name: &'static str,
    bio: &'static str,
    bio_source: BridgePersonSource,
    links: &'static [&'static str],
    also_known_as: &'static [&'static str],
    sections: Vec<Section>,
}

struct Section {
    kind: BridgePersonSectionKind,
    /// The count the heading shows.
    count: u64,
    /// The rows the board draws.
    rows: BridgePeopleListRows,
}

/// The picture of `title`, when the boards draw one.
fn picture(title: &str) -> Option<bae_gpui_bae_kit::BridgeImageRef> {
    (PICTURED.contains(&title) || STOOD_IN.contains(&title)).then(|| cover(title))
}

/// The tile of `title` on a person's page, whose card names `artist`.
fn tile(title: &str, artist: &str, year: i32) -> BridgeAlbumAppearance {
    appearance(BridgeAlbum { cover: picture(title), ..album(title, artist, year) })
}

/// The list of the albums `rows` that a board draws.
fn albums_rows(rows: Vec<BridgeAlbumAppearance>) -> BridgePeopleListRows {
    BridgePeopleListRows::Albums { count: rows.len() as u64, rows }
}

/// The albums by `person` on their page, whose cards name no artist.
fn albums_section(person: &str, count: u64, albums: &[(&str, i32)]) -> Section {
    let rows = albums
        .iter()
        .map(|&(title, year)| BridgeAlbumAppearance {
            display_artist_line: None,
            ..tile(title, person, year)
        })
        .collect();
    Section { kind: BridgePersonSectionKind::Albums, count, rows: albums_rows(rows) }
}

/// The albums of others on which the person has the role `word`, each a title, its artist and
/// a year.
fn role_section(word: &str, count: u64, albums: &[(&str, &str, i32)]) -> Section {
    let heading = BridgeCreditRole {
        role: BridgeTermLabel::Verbatim { text: word.into() },
        qualifiers: Vec::new(),
    };
    let role = BridgePersonRoleKey { role: word.to_lowercase(), role_words: None };
    let kind = BridgePersonSectionKind::Role { heading, role };
    let rows = albums.iter().map(|&(title, artist, year)| tile(title, artist, year)).collect();
    Section { kind, count, rows: albums_rows(rows) }
}

/// The works of `composer`, each a title, the album whose cover it shows and whether it is a
/// part.
fn works_section(composer: &str, count: u64, works: &[(&str, &str, bool)]) -> Section {
    let rows = works
        .iter()
        .zip(0..)
        .map(|(&(title, art, part), id)| BridgePersonWork {
            id,
            work: BridgeWorkSummary {
                work_id: format!("work-{id}"),
                title: title.into(),
                composer_names: Some(composer.into()),
                representative_cover: picture(art),
            },
            part,
            page_work_id: format!("work-{id}"),
        })
        .collect::<Vec<_>>();
    Section {
        kind: BridgePersonSectionKind::Works,
        count,
        rows: BridgePeopleListRows::PersonWorks { shown: works.len() as u64, rows },
    }
}

/// The people in a band, each a name and what they play.
fn members_section(members: &[(&str, &str)]) -> Section {
    let rows = members
        .iter()
        .map(|&(name, plays)| BridgePersonMember {
            person_id: name.into(),
            name: name.into(),
            picture: picture(name),
            instruments: vec![plays.into()],
        })
        .collect::<Vec<_>>();
    Section {
        kind: BridgePersonSectionKind::Members,
        count: rows.len() as u64,
        rows: BridgePeopleListRows::PersonMembers {
            count: rows.len() as u64,
            rows,
            // Discogs named the members, so the section has its data notice.
            discogs_pages: BridgeMembershipDiscogsPages {
                person_page: Some(DISCOGS_PAGE.parse().expect("a valid address")),
                see_all: Some(DISCOGS_PAGE.parse().expect("a valid address")),
            },
        },
    }
}

/// The page of the Discogs record each person of the boards links.
pub(super) const DISCOGS_PAGE: &str = "https://example.com/discogs/284731";

const JUNO_BIO: &str = "Juno Vale is a singer and pianist who writes slow, close songs for voice \
and piano. She made her first record in a borrowed church hall and has worked with the same \
producer since. Her songs are recorded live in one room, with the singer and the piano close to \
the microphones, and she has toured the same small halls every autumn for ten years. Her second \
record sold out its first pressing in a week, and she still answers every letter she gets. She \
now writes for other singers as well, and teaches a short course on writing for voice each \
spring.";

const JUNO_LINKS: &[&str] = &[
    "Wikipedia",
    "Website",
    "Bandcamp",
    "Discogs",
    "MusicBrainz",
    "YouTube",
    "Instagram",
    "SoundCloud",
    "AllMusic",
    "Wikidata",
    "Facebook",
];

fn juno_with(sections: Vec<Section>) -> Person {
    Person {
        name: "Juno Vale",
        bio: JUNO_BIO,
        bio_source: BridgePersonSource::Wikipedia,
        links: JUNO_LINKS,
        also_known_as: &[],
        sections,
    }
}

pub fn juno() -> Person {
    juno_with(vec![
        albums_section(
            "Juno Vale",
            3,
            &[("Winter Kitchen", 1998), ("Glass Weather", 2003), ("Midnight Circuit", 2009)],
        ),
        works_section(
            "Juno Vale",
            2,
            &[("Glass Weather", "Glass Weather", false), ("Weather Song", "Glass Weather", false)],
        ),
        role_section("Piano", 1, &[("Low Tide Hours", "Mara Quill", 1992)]),
    ])
}

/// Juno's page after the person gave two other names.
pub fn juno_with_other_names() -> Person {
    Person { also_known_as: &["J. Vale", "Juno V."], ..juno() }
}

/// Juno's page with no sections under the bio.
pub fn juno_without_sections() -> Person {
    juno_with(Vec::new())
}

pub fn quartet() -> Person {
    Person {
        name: "Northlight String Quartet",
        bio: "Northlight String Quartet is a string quartet that plays new music and records \
with singers. Its members met as students and have kept the same line-up since their first \
concert. They rehearse four days a week in a converted schoolroom, and they play from memory \
whenever the music allows it. Their records of new music have been commissioned by festivals \
across the country, and they give one open rehearsal each month. They also teach young quartets, \
and several of their students now play in orchestras and chamber groups of their own.",
        bio_source: BridgePersonSource::Wikipedia,
        links: &["Wikipedia", "Website", "Discogs"],
        also_known_as: &[],
        sections: vec![
            members_section(&[
                ("Mara Quill", "First violin"),
                ("Elin Sand", "Second violin"),
                ("Petter Holm", "Viola"),
                ("Saga Lind", "Cello"),
            ]),
            albums_section("Northlight String Quartet", 1, &[("Bowed Light", 2001)]),
            role_section("Strings", 1, &[("Glass Weather", "Juno Vale", 2003)]),
        ],
    }
}

/// Mara's page after the other spelling of the name merged into it.
pub fn mara_merged() -> Person {
    Person {
        name: "Mara Quill",
        bio: "Mara Quill is a singer, guitarist and songwriter who has made records for more \
than forty years, alone, with her quartet and with the Northlight String Quartet. She writes most \
of her songs on a guitar she bought second-hand as a student, and records them in a few takes. \
Her live shows mix new songs with old ones, and she is known for rewriting a verse on the night. \
She has produced records for younger singers, and she keeps a small label that releases one \
album a year, always on vinyl first.",
        bio_source: BridgePersonSource::Wikipedia,
        links: &["Wikipedia", "Website", "Discogs", "MusicBrainz", "Wikidata"],
        also_known_as: &["Mara Quil"],
        sections: vec![
            albums_section(
                "Mara Quill",
                24,
                &[
                    ("Driftwood", 1972),
                    ("Northbound", 1974),
                    ("Field Recordings", 1979),
                    ("Tide Table", 1983),
                ],
            ),
            works_section(
                "Mara Quill",
                31,
                &[
                    ("Harbor Lights", "Low Tide Hours", false),
                    ("Night Ferry", "Low Tide Hours", false),
                ],
            ),
            role_section(
                "Guitar",
                15,
                &[
                    ("Harbor Bells", "Ines Varga Trio", 1988),
                    ("Copper Sky", "Odile Fen", 1972),
                    ("Glass Harbor", "Ines Varga Trio", 1959),
                    ("Paper Lanterns", "The Cold Assassins", 1971),
                    ("Late Arrivals", "The Cold Assassins", 1974),
                    ("Long Weekend", "The Cold Assassins", 1976),
                ],
            ),
            role_section("Producer", 1, &[("Harbor Bells", "Ines Varga Trio", 1988)]),
        ],
    }
}

pub fn ada() -> Person {
    Person {
        name: "Ada Lindqvist",
        bio: "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and \
records with the Northlight String Quartet. Her scores are known for their long, slow lines and \
for leaving room for the players to breathe. She wrote her first quartet for a friend's wedding, \
and the piece has since been played in more than thirty countries. She also arranges folk songs \
for strings, and spends part of each year as a guest teacher at a small conservatory by the sea.",
        bio_source: BridgePersonSource::Discogs,
        links: &["Wikipedia", "Discogs", "MusicBrainz"],
        also_known_as: &[],
        sections: vec![
            works_section(
                "Ada Lindqvist",
                3,
                &[
                    ("Low Tide Suite", "Blue Room Sessions", false),
                    ("I. Ebb", "Blue Room Sessions", true),
                    ("II. Slack Water", "Blue Room Sessions", true),
                    ("III. Flood", "Blue Room Sessions", true),
                    ("Harbor Waltz", "Glass Harbor", false),
                    ("Nocturne for Two Pianos", "Small Hours", false),
                ],
            ),
            role_section("Arranger", 1, &[("Paper Lanterns", "The Cold Assassins", 1971)]),
            role_section("Orchestrator", 1, &[("Late Arrivals", "The Cold Assassins", 1974)]),
        ],
    }
}

fn web_link(name: &str) -> BridgeWebLink {
    let site = match name {
        "Wikipedia" => BridgeLinkSite::Wikipedia,
        "Wikidata" => BridgeLinkSite::Wikidata,
        "Discogs" => BridgeLinkSite::Discogs,
        "MusicBrainz" => BridgeLinkSite::MusicBrainz,
        "AllMusic" => BridgeLinkSite::AllMusic,
        "Bandcamp" => BridgeLinkSite::Bandcamp,
        "YouTube" => BridgeLinkSite::YouTube,
        "Instagram" => BridgeLinkSite::Instagram,
        "SoundCloud" => BridgeLinkSite::SoundCloud,
        "Facebook" => BridgeLinkSite::Facebook,
        "Website" => BridgeLinkSite::Website,
        other => unreachable!("no link site is named {other:?}"),
    };
    let opens_at_once = site != BridgeLinkSite::Website;
    let url = if opens_at_once {
        format!("https://example.com/{name}")
    } else {
        "https://junovale.example/".into()
    };
    BridgeWebLink { url, site, opens_at_once }
}

impl Person {
    /// The bio their page shows.
    pub(super) fn bio(&self) -> &'static str {
        self.bio
    }

    /// The links their page shows.
    pub(super) fn web_links(&self) -> Vec<BridgeWebLink> {
        self.links.iter().map(|name| web_link(name)).collect()
    }
}

/// The head of `person`'s page.
pub(super) fn head(person: &Person) -> BridgePersonHead {
    let id = person.name.to_string();
    let other_names: Vec<_> = person
        .also_known_as
        .iter()
        .map(|&name| BridgeOtherName { key: name.into(), name: name.into() })
        .collect();
    BridgePersonHead {
        person_id: id.clone(),
        name: id,
        picture: Some(cover(person.name)),
        also_known_as: (!other_names.is_empty()).then_some(other_names),
        linked: vec![BridgeLinkedRecord {
            catalog: BridgeLookupCatalog::Discogs,
            record_id: "284731".into(),
            url: DISCOGS_PAGE.into(),
        }],
        unlinked: vec![BridgeLookupCatalog::MusicBrainz],
    }
}

/// The reads of `person`'s page, which answer any count of tiles.
fn page(person: &Person) -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    let id = person.name.to_string();
    fixtures.head.set(id.clone(), vec![Ok(Some(head(person)))]);
    let text = BridgePersonShownText {
        bio: Some(BridgePersonBio { text: person.bio.into(), source: person.bio_source }),
        links: Some(person.web_links()),
        discogs_page: (person.bio_source == BridgePersonSource::Discogs)
            .then(|| DISCOGS_PAGE.parse().expect("a valid address")),
    };
    fixtures.shown_text.set((id.clone(), "en-US".into()), vec![Ok(text)]);
    let sections: Vec<_> = person
        .sections
        .iter()
        .map(|section| {
            let shown = shown_rows(&section.rows);
            BridgePersonSection {
                kind: section.kind.clone(),
                count: section.count,
                shown,
                most: shown,
                shows_see_all: section.count > shown,
            }
        })
        .collect();
    for tiles in 1..=12 {
        let sections = BridgePersonSections { sections: sections.clone() };
        fixtures.sections.set((id.clone(), tiles), vec![Ok(sections)]);
    }
    for section in &person.sections {
        let list = BridgePeopleList::PersonSection {
            person_id: id.clone(),
            section: section.kind.clone(),
        };
        fixtures.lists.set(format!("{list:?}"), vec![Ok(section.rows.clone())]);
    }
    fixtures
}

fn shown_rows(rows: &BridgePeopleListRows) -> u64 {
    let count = match rows {
        BridgePeopleListRows::Albums { rows, .. } => rows.len(),
        BridgePeopleListRows::PersonWorks { rows, .. } => rows.len(),
        BridgePeopleListRows::PersonMembers { rows, .. } => rows.len(),
        other => unreachable!("a person's page has no section of {other:?}"),
    };
    count as u64
}

/// The library of the people boards, playing Glass Weather: its Artists and Composers views
/// list the boards' people, and `person` has a page.
pub fn library(person: &Person) -> FakeLibrary {
    let artists = ARTISTS
        .map(|name| BridgeArtistSummary {
            person_id: name.into(),
            name: name.into(),
            count_line: BridgeCountLabel { key: "core.library.album_count".into(), count: 1 },
            image: Some(cover(name)),
        })
        .into();
    let mut library = listing(Listing {
        albums: albums(),
        artists,
        composers: composers(),
        ..Listing::default()
    });
    main_window::play(&mut library, &PLAYING);
    for title in PICTURED {
        let image = cover(title);
        answer_library_picture(&library, &image, board_picture_bytes(title));
    }
    for title in STOOD_IN {
        let image = cover(title);
        answer_library_picture(&library, &image, stand_in_picture_bytes(title));
    }
    library.people = Arc::new(page(person));
    library
}
