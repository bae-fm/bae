import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

/// What a board's person page shows: the person, the people the board's list
/// names, and the sections with the rows the board draws of each.
struct BoardPerson {
    struct Section {
        let kind: BridgePersonSectionKind
        /// The count the heading shows.
        let count: UInt64
        /// The tiles the board draws: title, artist line and year.
        var tiles: [Tile] = []
        /// The rows the board draws: title, cover and whether a part.
        var works: [Work] = []
        /// The bands the board draws: name and what the person plays.
        var members: [Member] = []
    }

    struct Member {
        let name: String
        let plays: String
        /// Whether bae has a picture of the band.
        let hasPicture: Bool

        init(_ name: String, _ plays: String, hasPicture: Bool = true) {
            self.name = name
            self.plays = plays
            self.hasPicture = hasPicture
        }
    }

    struct Tile {
        let title: String
        let artist: String?
        let year: Int32

        init(_ title: String, _ artist: String?, _ year: Int32) {
            self.title = title
            self.artist = artist
            self.year = year
        }
    }

    struct Work {
        let title: String
        let art: String
        let part: Bool
        /// The composers the row names, when they are not the person alone.
        let composers: String?

        init(
            _ title: String,
            _ art: String,
            _ part: Bool,
            composers: String? = nil
        ) {
            self.title = title
            self.art = art
            self.part = part
            self.composers = composers
        }
    }

    let name: String
    let bio: String
    let links: [String]
    let composer: Bool
    let list: [String]
    let sections: [Section]
    /// Whether bae has a picture of the person.
    var hasPicture = true
}

extension BoardPerson {
    /// The links as core hands them over: each with the site it classifies
    /// the address as.
    var webLinks: [BridgeWebLink] {
        links.map { name in
            let site: BridgeLinkSite =
                switch name {
                case "Wikipedia": .wikipedia
                case "Wikidata": .wikidata
                case "Discogs": .discogs
                case "MusicBrainz": .musicBrainz
                case "AllMusic": .allMusic
                case "Bandcamp": .bandcamp
                case "YouTube": .youTube
                case "Instagram": .instagram
                case "SoundCloud": .soundCloud
                case "Facebook": .facebook
                default: .website
                }
            return BridgeWebLink(
                url: "https://example.com/\(name)",
                site: site,
                opensAtOnce: name != "Website"
            )
        }
    }

    /// The people the Artists boards list: Ada Lindqvist has no albums.
    static let artists = [
        "Juno Vale", "Mara Quill", "Northlight String Quartet", "Odile Fen",
        "Tomas Brell",
    ]

    /// The people the Composers boards list.
    static let composers = ["Ada Lindqvist"] + artists

    static let juno = BoardPerson(
        name: "Juno Vale",
        bio:
            "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since. Her songs are recorded live in one room, with the singer and the piano close to the microphones, and she has toured the same small halls every autumn for ten years. Her second record sold out its first pressing in a week, and she still answers every letter she gets. She now writes for other singers as well, and teaches a short course on writing for voice each spring.",
        links: [
            "Wikipedia", "Website", "Bandcamp", "Discogs", "MusicBrainz",
            "YouTube", "Instagram", "SoundCloud", "AllMusic", "Wikidata",
            "Facebook",
        ],
        composer: false,
        list: artists,
        sections: [
            Section(
                kind: .albums,
                count: 3,
                tiles: [
                    Tile("Winter Kitchen", nil, 1998),
                    Tile("Glass Weather", nil, 2003),
                    Tile("Midnight Circuit", nil, 2009),
                ]
            ),
            Section(
                kind: .works,
                count: 2,
                works: [
                    Work("Glass Weather", "Glass Weather", false),
                    Work("Weather Song", "Glass Weather", false),
                ]
            ),
            Section(
                kind: .role(
                    heading: .word("Piano"),
                    role: BridgePersonRoleKey(role: "piano", roleWords: nil)
                ),
                count: 1,
                tiles: [Tile("Low Tide Hours", "Mara Quill", 1992)]
            ),
        ]
    )

    static let mara = BoardPerson(
        name: "Mara Quill",
        bio:
            "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, alone, with her quartet and with the Northlight String Quartet. She writes most of her songs on a guitar she bought second-hand as a student, and records them in a few takes. Her live shows mix new songs with old ones, and she is known for rewriting a verse on the night. She has produced records for younger singers, and she keeps a small label that releases one album a year, always on vinyl first.",
        links: ["Wikipedia", "Website", "Discogs", "MusicBrainz", "Wikidata"],
        composer: false,
        list: artists,
        sections: [
            Section(
                kind: .albums,
                count: 24,
                tiles: [
                    Tile("Driftwood", nil, 1972), Tile("Northbound", nil, 1974),
                    Tile("Field Recordings", nil, 1979),
                    Tile("Tide Table", nil, 1983),
                    Tile("Slow Harbor", nil, 1986),
                    Tile("Kitchen Light", nil, 1989),
                ]
            ),
            Section(
                kind: .memberOf,
                count: 2,
                members: [
                    Member("Mara Quill Quartet", "Guitar and voice"),
                    Member("Northlight String Quartet", "First violin"),
                ]
            ),
            Section(
                kind: .works,
                count: 31,
                works: [
                    Work("Harbor Lights", "Low Tide Hours", false),
                    Work("Night Ferry", "Low Tide Hours", false),
                    Work("Field Song", "Field Recordings", false),
                    Work("Northbound", "Northbound", false),
                    Work("Salt Road", "Driftwood", false),
                ]
            ),
            Section(
                kind: .role(
                    heading: .word("Guitar"),
                    role: BridgePersonRoleKey(role: "guitar", roleWords: nil)
                ),
                count: 14,
                tiles: [
                    Tile("Harbor Bells", "Ines Varga Trio", 1988),
                    Tile("Copper Sky", "Odile Fen", 1972),
                    Tile("Glass Harbor", "Ines Varga Trio", 1959),
                    Tile("Paper Lanterns", "The Cold Assassins", 1971),
                    Tile("Late Arrivals", "The Cold Assassins", 1974),
                    Tile("Long Weekend", "The Cold Assassins", 1976),
                ]
            ),
        ]
    )

    /// Mara's page as the merge boards draw it behind the sheet: four albums,
    /// two works and two guitar tiles, and no bands.
    static var maraBehindMerge: BoardPerson {
        let shown: [Section] = mara.sections.compactMap { section in
            var section = section
            switch section.kind {
            case .albums:
                section.tiles = Array(section.tiles.prefix(4))
            case .works:
                section.works = Array(section.works.prefix(2))
            case .memberOf:
                return nil
            case .members:
                break
            case .role:
                section.tiles = section.tiles.filter {
                    ["Copper Sky", "Glass Harbor"].contains($0.title)
                }
            }
            return section
        }
        return BoardPerson(
            name: mara.name,
            bio: mara.bio,
            links: mara.links,
            composer: mara.composer,
            list: mara.list,
            sections: shown
        )
    }

    /// A person with no bio or picture, whom the album's Details opened in
    /// place of the album.
    static let leo = BoardPerson(
        name: "Leo Brandt",
        bio: "",
        links: ["Discogs", "MusicBrainz"],
        composer: false,
        list: artists,
        sections: [
            Section(
                kind: .works,
                count: 1,
                works: [
                    Work(
                        "Slow Morning",
                        "Low Tide Hours",
                        false,
                        composers: "Juno Vale and Leo Brandt"
                    )
                ]
            ),
            Section(
                kind: .role(
                    heading: .word("Mastering"),
                    role: BridgePersonRoleKey(role: "mastering", roleWords: nil)
                ),
                count: 1,
                tiles: [Tile("Low Tide Hours", "Mara Quill", 1992)]
            ),
        ],
        hasPicture: false
    )

    static let ada = BoardPerson(
        name: "Ada Lindqvist",
        bio:
            "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and records with the Northlight String Quartet. Her scores are known for their long, slow lines and for leaving room for the players to breathe. She wrote her first quartet for a friend's wedding, and the piece has since been played in more than thirty countries. She also arranges folk songs for strings, and spends part of each year as a guest teacher at a small conservatory by the sea.",
        links: ["Wikipedia", "Discogs", "MusicBrainz"],
        composer: true,
        list: composers,
        sections: [
            Section(
                kind: .works,
                count: 3,
                works: [
                    Work("Low Tide Suite", "Blue Room Sessions", false),
                    Work("I. Ebb", "Blue Room Sessions", true),
                    Work("II. Slack Water", "Blue Room Sessions", true),
                    Work("III. Flood", "Blue Room Sessions", true),
                    Work("Harbor Waltz", "Glass Harbor", false),
                    Work("Nocturne for Two Pianos", "Small Hours", false),
                ]
            ),
            Section(
                kind: .role(
                    heading: .word("Arranger"),
                    role: BridgePersonRoleKey(role: "arranger", roleWords: nil)
                ),
                count: 1,
                tiles: [Tile("Paper Lanterns", "The Cold Assassins", 1971)]
            ),
            Section(
                kind: .role(
                    heading: .word("Orchestrator"),
                    role: BridgePersonRoleKey(
                        role: "orchestrator",
                        roleWords: nil
                    )
                ),
                count: 1,
                tiles: [Tile("Late Arrivals", "The Cold Assassins", 1974)]
            ),
        ]
    )
}

extension ShotScene {
    /// The reads of the page the board draws for `person`.
    static func personPage(
        _ person: BoardPerson,
        otherNames: [BridgeOtherName]? = nil,
        onAlbums: @escaping @Sendable () -> Void = {}
    ) -> PersonReads {
        let tiles = person.sections.map { section in
            (
                kind: section.kind,
                albums: section.tiles.map { tile in
                    BridgeAlbumAppearance(
                        album: gridAlbum(tile.title, person.name, tile.year),
                        primaryReleaseUnplayable: false,
                        displayArtistLine: tile.artist.map { .named($0) }
                    )
                }
            )
        }
        return PersonReads.fixed(
            head: BridgePersonHead(
                personId: person.name,
                name: person.name,
                picture: person.hasPicture ? cover(person.name) : nil,
                alsoKnownAs: otherNames,
                linked: [
                    BridgeLinkedRecord(
                        catalog: .discogs,
                        recordId: "284731",
                        url: "https://example.com/discogs/284731"
                    )
                ],
                unlinked: [.musicBrainz]
            ),
            sections: person.sections.map(pageSection),
            shownText: BridgePersonShownText(
                bio: person.bio.isEmpty
                    ? nil
                    : BridgePersonBio(text: person.bio, source: .wikipedia),
                links: person.links.isEmpty ? nil : person.webLinks
            ),
            albums: { kind in
                onAlbums()
                return tiles.first { $0.kind == kind }?.albums ?? []
            },
            members: person.sections.flatMap { $0.members }
                .map { member in
                    BridgePersonMember(
                        personId: member.name,
                        name: member.name,
                        picture: member.hasPicture ? cover(member.name) : nil,
                        instruments: [member.plays]
                    )
                },
            works: workRows(person)
        )
    }

    private static func pageSection(
        _ section: BoardPerson.Section
    ) -> BridgePersonSection {
        let shown = UInt64(
            section.kind.isWorks
                ? section.works.count
                : section.kind.isMembers
                    ? section.members.count : section.tiles.count
        )
        return BridgePersonSection(
            kind: section.kind,
            count: section.count,
            shown: shown,
            showsSeeAll: section.count > shown
        )
    }

    private static func workRows(_ person: BoardPerson)
        -> [BridgePersonWork]
    {
        person.sections.flatMap { $0.works }
            .enumerated()
            .map { index, work in
                BridgePersonWork(
                    id: Int64(index),
                    work: BridgeWorkSummary(
                        workId: "work-\(index)",
                        title: work.title,
                        composerNames: work.composers ?? person.name,
                        representativeCover: cover(work.art)
                    ),
                    part: work.part,
                    pageWorkId: "work-\(index)"
                )
            }
    }
}
