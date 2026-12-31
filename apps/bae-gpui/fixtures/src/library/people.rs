//! The people that the people boards list, and the page each shows.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumLayout, BridgeArtistSummary, BridgeCountLabel,
    BridgeCreditRole, BridgeLackedItem, BridgeLinkSite, BridgeLinkedRecord, BridgeListedAlbum,
    BridgeListedRows, BridgeListedSection, BridgeListedWork, BridgeListsNotice,
    BridgeLookupCatalog, BridgeMembershipDiscogsPages, BridgeOtherName, BridgePeopleListRows,
    BridgePersonBio, BridgePersonHead, BridgePersonListing, BridgePersonMember,
    BridgePersonRoleKey, BridgePersonSectionKind, BridgePersonShownText, BridgePersonSource,
    BridgePersonWork, BridgeTermLabel, BridgeWebLink, BridgeWorkSummary,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakePeopleFixtures};

use crate::{
    album::details::{self, Credits},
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
const STOOD_IN: [&str; 6] =
    ["Bowed Light", "Kitchen Light", "Night Crossing", "Slow Harbor", "Tide Table", "Tin Roof"];

/// The picture files of the board tiles that have one.
const PICTURED: [&str; 19] = [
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
    "Mara Quill Quartet",
    "Northlight String Quartet",
    "Odile Fen",
];

/// One person of the boards, as their page shows them.
pub struct Person {
    pub name: &'static str,
    bio: &'static str,
    bio_source: BridgePersonSource,
    links: &'static [&'static str],
    also_known_as: &'static [&'static str],
    sections: Vec<Section>,
    /// What the page says of lists bae has not saved whole.
    notice: Option<BridgeListsNotice>,
    /// Whether Discogs listed the albums the library lacks, whose notice then ends the Albums
    /// section.
    albums_from_discogs: bool,
    has_picture: bool,
    /// Whether the person has a linked record.
    has_record: bool,
}

struct Section {
    kind: BridgePersonSectionKind,
    /// The count the heading shows.
    count: u64,
    /// How many of the count the library holds.
    held: u64,
    /// The library's rows the board draws.
    rows: Rows,
    /// The albums or works the library lacks that the board draws after them.
    lacked: Vec<BridgeLackedItem>,
}

/// The library's rows of a section, by what it lists.
enum Rows {
    Albums(Vec<BridgeAlbumAppearance>),
    Works(Vec<BridgePersonWork>),
    /// The people of a membership section, and the pages its data notice links.
    Members(Vec<BridgePersonMember>, BridgeMembershipDiscogsPages),
}

impl Rows {
    fn len(&self) -> u64 {
        let len = match self {
            Self::Albums(rows) => rows.len(),
            Self::Works(rows) => rows.len(),
            Self::Members(rows, _) => rows.len(),
        };
        len as u64
    }
}

impl Section {
    /// A section whose every item the library holds.
    fn of_library(kind: BridgePersonSectionKind, count: u64, rows: Rows) -> Self {
        Self { kind, count, held: count, rows, lacked: Vec::new() }
    }

    /// The section where the library holds `held` of its count, with `lacked` after its own.
    fn with_lacked(self, held: u64, lacked: Vec<BridgeLackedItem>) -> Self {
        Self { held, lacked, ..self }
    }
}

/// The picture of `title`, when the boards draw one.
fn picture(title: &str) -> Option<bae_gpui_bae_kit::BridgeImageRef> {
    (PICTURED.contains(&title) || STOOD_IN.contains(&title)).then(|| cover(title))
}

/// The tile of `title` on a person's page, whose card names `artist`.
fn tile(title: &str, artist: &str, year: i32) -> BridgeAlbumAppearance {
    appearance(BridgeAlbum { cover: picture(title), ..album(title, artist, year) })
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
    Section::of_library(BridgePersonSectionKind::Albums, count, Rows::Albums(rows))
}

/// The albums of others on which the person has the role `word`, each a title, its artist and
/// a year.
fn role_section(word: &str, count: u64, albums: &[(&str, &str, i32)]) -> Section {
    let rows = albums.iter().map(|&(title, artist, year)| tile(title, artist, year)).collect();
    Section::of_library(role_kind(word), count, Rows::Albums(rows))
}

/// The kind of the section of the albums on which a person has the role `word`.
pub(super) fn role_kind(word: &str) -> BridgePersonSectionKind {
    let heading = BridgeCreditRole {
        role: BridgeTermLabel::Verbatim { text: word.into() },
        qualifiers: Vec::new(),
    };
    let role = BridgePersonRoleKey { role: word.to_lowercase(), role_words: None };
    BridgePersonSectionKind::Role { heading, role }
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
        .collect();
    Section::of_library(BridgePersonSectionKind::Works, count, Rows::Works(rows))
}

/// An album a catalog lists that the library lacks, whose card names `artist`.
fn lacked_album(title: &str, artist: Option<&str>, year: u32) -> BridgeLackedItem {
    BridgeLackedItem {
        id: title.into(),
        title: title.into(),
        year: Some(year),
        credit: artist.map(Into::into),
        cover_url: Some(title.into()),
    }
}

/// A work of `composer` that a catalog lists and the library lacks.
fn lacked_work(title: &str, composer: &str) -> BridgeLackedItem {
    BridgeLackedItem {
        id: title.into(),
        title: title.into(),
        year: None,
        credit: Some(composer.into()),
        cover_url: None,
    }
}

/// The people in a band, each a name and what they play, whom Discogs named, so the section has
/// its data notice.
fn members_section(members: &[(&str, &str)]) -> Section {
    let discogs_pages = BridgeMembershipDiscogsPages {
        person_page: Some(discogs_page()),
        see_all: Some(discogs_page()),
    };
    memberships_section(BridgePersonSectionKind::Members, members, discogs_pages)
}

/// The section `kind` of memberships, each a name and what is played in it, with the data notice
/// that `discogs_pages` links.
fn memberships_section(
    kind: BridgePersonSectionKind,
    members: &[(&str, &str)],
    discogs_pages: BridgeMembershipDiscogsPages,
) -> Section {
    let rows = members
        .iter()
        .map(|&(name, plays)| BridgePersonMember {
            person_id: name.into(),
            name: name.into(),
            picture: picture(name),
            instruments: vec![plays.into()],
        })
        .collect::<Vec<_>>();
    let count = rows.len() as u64;
    Section::of_library(kind, count, Rows::Members(rows, discogs_pages))
}

/// The page of the Discogs record each person of the boards links.
pub(super) const DISCOGS_PAGE: &str = "https://example.com/discogs/284731";

fn discogs_page<Url: std::str::FromStr<Err: std::fmt::Debug>>() -> Url {
    DISCOGS_PAGE.parse().expect("a valid address")
}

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
        notice: None,
        albums_from_discogs: false,
        has_picture: true,
        has_record: true,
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
        notice: None,
        albums_from_discogs: false,
        has_picture: true,
        has_record: true,
    }
}

/// Mara's albums, of which her longest page shows these.
const MARA_ALBUMS: [(&str, i32); 6] = [
    ("Driftwood", 1972),
    ("Northbound", 1974),
    ("Field Recordings", 1979),
    ("Tide Table", 1983),
    ("Slow Harbor", 1986),
    ("Kitchen Light", 1989),
];

/// Mara's works, of which her longest page shows these.
const MARA_WORKS: [(&str, &str, bool); 5] = [
    ("Harbor Lights", "Low Tide Hours", false),
    ("Night Ferry", "Low Tide Hours", false),
    ("Field Song", "Field Recordings", false),
    ("Northbound", "Northbound", false),
    ("Salt Road", "Driftwood", false),
];

/// The albums on which Mara plays guitar, of which her longest page shows these.
const MARA_GUITAR: [(&str, &str, i32); 6] = [
    ("Harbor Bells", "Ines Varga Trio", 1988),
    ("Copper Sky", "Odile Fen", 1972),
    ("Glass Harbor", "Ines Varga Trio", 1959),
    ("Paper Lanterns", "The Cold Assassins", 1971),
    ("Late Arrivals", "The Cold Assassins", 1974),
    ("Long Weekend", "The Cold Assassins", 1976),
];

/// Mara's *Albums* section showing the first `shown` of her albums.
fn mara_albums(shown: usize) -> Section {
    albums_section("Mara Quill", 41, &MARA_ALBUMS[..shown]).with_lacked(24, Vec::new())
}

/// Mara's *Works* section showing the first `shown` of her works.
fn mara_works(shown: usize) -> Section {
    works_section("Mara Quill", 58, &MARA_WORKS[..shown]).with_lacked(31, Vec::new())
}

/// Mara's *Guitar* section of `count` albums, `held` of them in the library, showing `albums`.
fn mara_guitar(count: u64, held: u64, albums: &[(&str, &str, i32)]) -> Section {
    role_section("Guitar", count, albums).with_lacked(held, Vec::new())
}

/// Mara's page with `sections`, which lists `also_known_as` as her other names.
fn mara_with(also_known_as: &'static [&'static str], sections: Vec<Section>) -> Person {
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
        also_known_as,
        sections,
        notice: None,
        albums_from_discogs: false,
        has_picture: true,
        has_record: true,
    }
}

/// Mara's page after a long career, whose sections run past the window.
pub fn mara() -> Person {
    let member_of = memberships_section(
        BridgePersonSectionKind::MemberOf,
        &[
            ("Mara Quill Quartet", "Guitar and voice"),
            ("Northlight String Quartet", "First violin"),
        ],
        BridgeMembershipDiscogsPages { person_page: None, see_all: None },
    );
    mara_with(
        &[],
        vec![mara_albums(6), mara_works(5), member_of, mara_guitar(22, 14, &MARA_GUITAR)],
    )
}

/// Mara's page as the merge boards draw it behind the sheet: four albums, two works and two
/// guitar albums, and no bands.
pub(super) fn mara_behind_merge() -> Person {
    let guitar = mara_guitar(22, 14, &MARA_GUITAR[1..3]);
    mara_with(&[], vec![mara_albums(4), mara_works(2), guitar])
}

/// Mara's page after the other spelling of the name merged into it: one more guitar credit and a
/// production credit.
pub fn mara_merged() -> Person {
    let producer = role_section("Producer", 1, &[("Harbor Bells", "Ines Varga Trio", 1988)]);
    mara_with(
        &["Mara Quil"],
        vec![mara_albums(4), mara_works(2), mara_guitar(23, 15, &MARA_GUITAR), producer],
    )
}

/// Leo's page, of whom bae has no bio or picture: a work and a mastering credit.
fn leo() -> Person {
    Person {
        name: "Leo Brandt",
        bio: "",
        bio_source: BridgePersonSource::Wikipedia,
        links: &["Discogs", "MusicBrainz"],
        also_known_as: &[],
        sections: vec![
            works_section(
                "Juno Vale and Leo Brandt",
                1,
                &[("Slow Morning", "Low Tide Hours", false)],
            ),
            role_section("Mastering", 1, &[("Low Tide Hours", "Mara Quill", 1992)]),
        ],
        notice: None,
        albums_from_discogs: false,
        has_picture: false,
        has_record: true,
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
        notice: None,
        albums_from_discogs: false,
        has_picture: true,
        has_record: true,
    }
}

const ODILE_BIO: &str = "Odile Fen is a singer and pedal steel player who has made nine albums \
of slow country songs, most of them recorded at home. She sings on records by other bands, writes \
for radio plays, and tours each summer with a borrowed van.";

/// Odile's page with `sections`, saying `notice` of her lists.
fn odile_with(sections: Vec<Section>, notice: Option<BridgeListsNotice>) -> Person {
    Person {
        name: "Odile Fen",
        bio: ODILE_BIO,
        bio_source: BridgePersonSource::Wikipedia,
        links: &["Wikipedia", "Website", "Discogs", "MusicBrainz"],
        also_known_as: &[],
        sections,
        notice,
        albums_from_discogs: false,
        has_picture: true,
        has_record: true,
    }
}

/// Odile's page, with albums and works the library lacks.
pub fn odile() -> Person {
    let odile = "Odile Fen";
    let albums = albums_section(odile, 9, &[("Winter Kitchen", 1971), ("Copper Sky", 1972)])
        .with_lacked(
            2,
            [
                ("Lantern Year", 1968),
                ("Quiet Machinery", 1975),
                ("North Window", 1978),
                ("Slow Orchard", 1983),
                ("Low Fires", 1987),
                ("Ferry Lights", 1994),
            ]
            .map(|(title, year)| lacked_album(title, None, year))
            .into(),
        );
    let works = works_section(
        odile,
        12,
        &[
            ("Copper Sky", "Copper Sky", false),
            ("Copper Wire", "Copper Sky", false),
            ("Margins", "Winter Kitchen", false),
        ],
    )
    .with_lacked(
        3,
        ["Paper Weather", "Second Harbor"].map(|title| lacked_work(title, odile)).into(),
    );
    let vocals = role_section("Vocals", 3, &[("Glass Harbor", "Ines Varga Trio", 1959)])
        .with_lacked(
            1,
            vec![
                lacked_album("Wire Songs", Some("Tomas Brell"), 1980),
                lacked_album("Glass Orchard", Some("Ines Varga Trio"), 1991),
            ],
        );
    odile_with(vec![albums, works, vocals], None)
}

/// Odile's page while her lists are not saved whole: the albums and works the library holds,
/// and the albums of `lacked` after its own.
fn odile_lists(lacked: &[(&str, u32)], notice: Option<BridgeListsNotice>) -> Person {
    let held = [("Winter Kitchen", 1971), ("Copper Sky", 1972)];
    let count = (held.len() + lacked.len()) as u64;
    let lacked = lacked.iter().map(|&(title, year)| lacked_album(title, None, year)).collect();
    let albums = albums_section("Odile Fen", count, &held).with_lacked(held.len() as u64, lacked);
    let works = works_section(
        "Odile Fen",
        3,
        &[
            ("Copper Sky", "Copper Sky", false),
            ("Copper Wire", "Copper Sky", false),
            ("Margins", "Winter Kitchen", false),
        ],
    );
    odile_with(vec![albums, works], notice)
}

/// The albums the catalogs have answered with so far.
const ODILE_ANSWERED: [(&str, u32); 2] = [("Lantern Year", 1968), ("Quiet Machinery", 1975)];

/// Odile's page while the catalogs have more to answer.
pub fn odile_fetching() -> Person {
    odile_lists(&ODILE_ANSWERED, Some(BridgeListsNotice::Fetching { share: Some(0.4) }))
}

/// Odile's page while bae cannot reach the catalogs.
pub fn odile_unreachable() -> Person {
    odile_lists(&[], Some(BridgeListsNotice::Unreachable))
}

/// Odile's page with albums that Discogs listed.
pub fn odile_from_discogs() -> Person {
    Person { albums_from_discogs: true, ..odile() }
}

/// Tomas's page, of whom nobody has a picture, though he has a linked record.
pub fn tomas_unpictured() -> Person {
    Person { links: &["MusicBrainz"], notice: None, has_record: true, ..tomas_unrecorded() }
}

/// Tomas's page, of whom neither catalog has a record.
pub fn tomas_unrecorded() -> Person {
    Person {
        name: "Tomas Brell",
        bio: "",
        bio_source: BridgePersonSource::Wikipedia,
        links: &[],
        also_known_as: &[],
        sections: vec![albums_section(
            "Tomas Brell",
            2,
            &[("Night Crossing", 1982), ("Tin Roof", 1985)],
        )],
        notice: Some(BridgeListsNotice::NoRecord),
        albums_from_discogs: false,
        has_picture: false,
        has_record: false,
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
    let discogs = BridgeLinkedRecord {
        catalog: BridgeLookupCatalog::Discogs,
        record_id: "284731".into(),
        url: DISCOGS_PAGE.into(),
    };
    let (linked, unlinked) = if person.has_record {
        (vec![discogs], vec![BridgeLookupCatalog::MusicBrainz])
    } else {
        (Vec::new(), vec![BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs])
    };
    BridgePersonHead {
        person_id: id.clone(),
        name: id,
        picture: person.has_picture.then(|| cover(person.name)),
        also_known_as: (!other_names.is_empty()).then_some(other_names),
        linked,
        unlinked,
    }
}

/// The reads of `person`'s page, which answer any count of tiles.
fn page(person: &Person) -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    let id = person.name.to_string();
    fixtures.head.set(id.clone(), vec![Ok(Some(head(person)))]);
    let text = BridgePersonShownText {
        bio: (!person.bio.is_empty())
            .then(|| BridgePersonBio { text: person.bio.into(), source: person.bio_source }),
        links: Some(person.web_links()),
        discogs_page: (person.bio_source == BridgePersonSource::Discogs).then(discogs_page),
    };
    fixtures.shown_text.set((id.clone(), "en-US".into()), vec![Ok(text)]);
    let listing = BridgePersonListing {
        sections: person.sections.iter().map(|section| listed_section(person, section)).collect(),
        notice: person.notice,
    };
    for per_row in 1..=12 {
        let layout = BridgeAlbumLayout::Tiles { per_row };
        fixtures.listings.set((id.clone(), layout), vec![Ok(listing.clone())]);
    }
    for section in &person.sections {
        let kind = &section.kind;
        match &section.rows {
            Rows::Albums(albums) => {
                let rows = listed_albums(person, section, albums);
                fixtures.set_section_list(&id, kind, vec![Ok(rows)]);
            }
            Rows::Works(works) => {
                let rows = listed_works(section, works);
                fixtures.set_section_list(&id, kind, vec![Ok(rows)]);
            }
            Rows::Members(members, discogs_pages) => {
                let rows = BridgePeopleListRows::PersonMembers {
                    count: members.len() as u64,
                    rows: members.clone(),
                    discogs_pages: discogs_pages.clone(),
                };
                fixtures.set_section_list(&id, kind, vec![Ok(rows)]);
            }
        }
    }
    fixtures
}

/// The Discogs page under the albums of `section` of `person`'s page, where Discogs listed them.
fn albums_discogs_page<Url>(person: &Person, section: &Section) -> Option<Url>
where
    Url: std::str::FromStr<Err: std::fmt::Debug>,
{
    let listed = person.albums_from_discogs && section.kind == BridgePersonSectionKind::Albums;
    listed.then(discogs_page)
}

/// The section as the page's listing gives it: it shows the rows the board draws, and offers
/// See all when it lists more.
fn listed_section(person: &Person, section: &Section) -> BridgeListedSection {
    let shown = section.rows.len() + section.lacked.len() as u64;
    BridgeListedSection {
        kind: section.kind.clone(),
        count: section.count,
        held: section.held,
        shown,
        most: shown,
        shows_see_all: section.count > shown,
        discogs_page: albums_discogs_page(person, section),
    }
}

/// What the list of a section of albums answers: the library's `albums`, then those it lacks.
fn listed_albums(
    person: &Person,
    section: &Section,
    albums: &[BridgeAlbumAppearance],
) -> BridgeListedRows {
    let held = albums.iter().cloned().map(|album| BridgeListedAlbum::Held { album });
    let lacked = section.lacked.iter().cloned().map(|item| BridgeListedAlbum::Lacked { item });
    let rows: Vec<_> = held.chain(lacked).collect();
    BridgeListedRows::Albums {
        count: rows.len() as u64,
        rows,
        discogs_page: albums_discogs_page(person, section),
    }
}

/// What the *Works* list answers: the library's `works`, then those it lacks.
fn listed_works(section: &Section, works: &[BridgePersonWork]) -> BridgeListedRows {
    let held = works.iter().cloned().map(|work| BridgeListedWork::Credited { work });
    let lacked = section.lacked.iter().cloned().map(|item| BridgeListedWork::Lacked { item });
    let rows: Vec<_> = held.chain(lacked).collect();
    BridgeListedRows::Works { shown: rows.len() as u64, rows }
}

/// Has `library` give `person` their page, with the pictures the people boards draw.
fn give_page(library: &mut FakeLibrary, person: &Person) {
    for title in PICTURED {
        let image = cover(title);
        answer_library_picture(library, &image, board_picture_bytes(title));
    }
    for title in STOOD_IN {
        let image = cover(title);
        answer_library_picture(library, &image, stand_in_picture_bytes(title));
    }
    for lacked in person.sections.iter().flat_map(|section| &section.lacked) {
        if let Some(url) = &lacked.cover_url {
            library.images.answer_catalog_cover(url, stand_in_picture_bytes(url));
        }
    }
    library.people = Arc::new(page(person));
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
    give_page(&mut library, person);
    library
}

/// The main window's library whose open album's Details credit Leo Brandt, who has a page.
pub fn credited_in_details() -> FakeBridgeHost {
    let mut library = details::sheet_library(Credits::All);
    give_page(&mut library, &leo());
    FakeBridgeHost::with_library(library)
}
