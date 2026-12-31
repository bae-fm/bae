import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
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
        /// How many of the counted the library holds, where the section
        /// lists some it lacks.
        var held: UInt64?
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
        /// Whether the library lacks the album.
        var lacked = false

        init(
            _ title: String,
            _ artist: String?,
            _ year: Int32,
            lacked: Bool = false
        ) {
            self.title = title
            self.artist = artist
            self.year = year
            self.lacked = lacked
        }
    }

    struct Work {
        let title: String
        let art: String
        let part: Bool
        /// The composers the row names, when they are not the person alone.
        let composers: String?
        /// Whether the library lacks the work, which shows no cover.
        var lacked = false

        init(
            _ title: String,
            _ art: String,
            _ part: Bool,
            composers: String? = nil,
            lacked: Bool = false
        ) {
            self.title = title
            self.art = art
            self.part = part
            self.composers = composers
            self.lacked = lacked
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
    /// Whether the person's bio came from Discogs, whose notice the page
    /// shows in its place of a source line.
    var bioFromDiscogs = false
    /// Whether the person's main picture came from Discogs, whose notice the
    /// page's head then has.
    var pictureFromDiscogs = false
    /// Whether Discogs named the person's members or bands, which puts its
    /// notice under them.
    var membersFromDiscogs = false
    /// The line the page shows about lists bae has not saved whole.
    var notice: BridgeListsNotice?
    /// Whether the albums the catalogs added came from Discogs, whose notice
    /// then ends the Albums section.
    var albumsFromDiscogs = false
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
                count: 41,
                tiles: [
                    Tile("Driftwood", nil, 1972), Tile("Northbound", nil, 1974),
                    Tile("Field Recordings", nil, 1979),
                    Tile("Tide Table", nil, 1983),
                    Tile("Slow Harbor", nil, 1986),
                    Tile("Kitchen Light", nil, 1989),
                ],
                held: 24
            ),
            Section(
                kind: .works,
                count: 58,
                works: [
                    Work("Harbor Lights", "Low Tide Hours", false),
                    Work("Night Ferry", "Low Tide Hours", false),
                    Work("Field Song", "Field Recordings", false),
                    Work("Northbound", "Northbound", false),
                    Work("Salt Road", "Driftwood", false),
                ],
                held: 31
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
                kind: .role(
                    heading: .word("Guitar"),
                    role: BridgePersonRoleKey(role: "guitar", roleWords: nil)
                ),
                count: 22,
                tiles: [
                    Tile("Harbor Bells", "Ines Varga Trio", 1988),
                    Tile("Copper Sky", "Odile Fen", 1972),
                    Tile("Glass Harbor", "Ines Varga Trio", 1959),
                    Tile("Paper Lanterns", "The Cold Assassins", 1971),
                    Tile("Late Arrivals", "The Cold Assassins", 1974),
                    Tile("Long Weekend", "The Cold Assassins", 1976),
                ],
                held: 14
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

    /// Odile's page, whose sections list albums and works the library lacks.
    static let odile = BoardPerson(
        name: "Odile Fen",
        bio:
            "Odile Fen is a singer and pedal steel player who has made nine albums of slow country songs, most of them recorded at home. She sings on records by other bands, writes for radio plays, and tours each summer with a borrowed van.",
        links: ["Wikipedia", "Website", "Discogs", "MusicBrainz"],
        composer: false,
        list: artists,
        sections: [
            Section(
                kind: .albums,
                count: 9,
                tiles: [
                    Tile("Winter Kitchen", nil, 1971),
                    Tile("Copper Sky", nil, 1972),
                    Tile("Lantern Year", nil, 1968, lacked: true),
                    Tile("Quiet Machinery", nil, 1975, lacked: true),
                    Tile("North Window", nil, 1978, lacked: true),
                    Tile("Slow Orchard", nil, 1983, lacked: true),
                    Tile("Low Fires", nil, 1987, lacked: true),
                    Tile("Ferry Lights", nil, 1994, lacked: true),
                ],
                held: 2
            ),
            Section(
                kind: .works,
                count: 12,
                works: [
                    Work("Copper Sky", "Copper Sky", false),
                    Work("Copper Wire", "Copper Sky", false),
                    Work("Margins", "Winter Kitchen", false),
                    Work("Paper Weather", "", false, lacked: true),
                    Work("Second Harbor", "", false, lacked: true),
                ],
                held: 3
            ),
            Section(
                kind: .role(
                    heading: .word("Vocals"),
                    role: BridgePersonRoleKey(role: "vocals", roleWords: nil)
                ),
                count: 3,
                tiles: [
                    Tile("Glass Harbor", "Ines Varga Trio", 1959),
                    Tile("Wire Songs", "Tomas Brell", 1980, lacked: true),
                    Tile(
                        "Glass Orchard",
                        "Ines Varga Trio",
                        1991,
                        lacked: true
                    ),
                ],
                held: 1
            ),
        ]
    )

    /// Odile's page while her lists are not saved whole: the albums and works
    /// the library holds, and the albums of `lacked` after its own.
    private static func odileLists(lacked: [Tile] = []) -> BoardPerson {
        let held = [
            Tile("Winter Kitchen", nil, 1971), Tile("Copper Sky", nil, 1972),
        ]
        return BoardPerson(
            name: odile.name,
            bio: odile.bio,
            links: odile.links,
            composer: false,
            list: artists,
            sections: [
                Section(
                    kind: .albums,
                    count: UInt64(held.count + lacked.count),
                    tiles: held + lacked,
                    held: UInt64(held.count)
                ),
                Section(
                    kind: .works,
                    count: 3,
                    works: [
                        Work("Copper Sky", "Copper Sky", false),
                        Work("Copper Wire", "Copper Sky", false),
                        Work("Margins", "Winter Kitchen", false),
                    ]
                ),
            ]
        )
    }

    /// The albums the catalogs have answered with so far.
    private static let odileAnswered = [
        Tile("Lantern Year", nil, 1968, lacked: true),
        Tile("Quiet Machinery", nil, 1975, lacked: true),
    ]

    /// Odile's page while the catalogs have more to answer.
    static var odileFetching: BoardPerson {
        var person = odileLists(lacked: odileAnswered)
        person.notice = .fetching(share: 0.4)
        return person
    }

    /// Odile's page while bae cannot reach the catalogs.
    static var odileUnreachable: BoardPerson {
        var person = odileLists()
        person.notice = .unreachable
        return person
    }

    /// Odile's page with albums that Discogs listed.
    static var odileFromDiscogs: BoardPerson {
        var person = odile
        person.albumsFromDiscogs = true
        return person
    }

    /// Tomas's page, of whom neither catalog has a record.
    static let tomasUnrecorded = BoardPerson(
        name: "Tomas Brell",
        bio: "",
        links: [],
        composer: false,
        list: artists,
        sections: [
            Section(
                kind: .albums,
                count: 2,
                tiles: [
                    Tile("Night Crossing", nil, 1982),
                    Tile("Tin Roof", nil, 1985),
                ]
            )
        ],
        hasPicture: false,
        notice: .noRecord
    )

    /// Tomas with a linked record, whose sources show no picture of
    /// them.
    static var tomas: BoardPerson {
        BoardPerson(
            name: tomasUnrecorded.name,
            bio: "",
            links: ["MusicBrainz"],
            composer: false,
            list: artists,
            sections: tomasUnrecorded.sections,
            hasPicture: false
        )
    }

    /// Juno's page with no sections under the bio.
    static var junoWithoutSections: BoardPerson {
        BoardPerson(
            name: juno.name,
            bio: juno.bio,
            links: juno.links,
            composer: juno.composer,
            list: juno.list,
            sections: []
        )
    }

    /// The quartet's page, with the people who play in it.
    static let quartet = BoardPerson(
        name: "Northlight String Quartet",
        bio:
            "Northlight String Quartet is a string quartet that plays new music and records with singers. Its members met as students and have kept the same line-up since their first concert. They rehearse four days a week in a converted schoolroom, and they play from memory whenever the music allows it. Their records of new music have been commissioned by festivals across the country, and they give one open rehearsal each month. They also teach young quartets, and several of their students now play in orchestras and chamber groups of their own.",
        links: ["Wikipedia", "Website", "Discogs"],
        composer: false,
        list: artists,
        sections: [
            Section(
                kind: .members,
                count: 4,
                members: [
                    Member("Mara Quill", "First violin"),
                    Member("Elin Sand", "Second violin", hasPicture: false),
                    Member("Petter Holm", "Viola", hasPicture: false),
                    Member("Saga Lind", "Cello", hasPicture: false),
                ]
            ),
            Section(
                kind: .albums,
                count: 1,
                tiles: [Tile("Bowed Light", nil, 2001)]
            ),
            Section(
                kind: .role(
                    heading: .word("Strings"),
                    role: BridgePersonRoleKey(role: "strings", roleWords: nil)
                ),
                count: 1,
                tiles: [Tile("Glass Weather", "Juno Vale", 2003)]
            ),
        ],
        membersFromDiscogs: true
    )

    /// Mara's page after the other spelling of the name merged into it: one
    /// more guitar credit and a production credit, and no bands.
    static var maraMerged: BoardPerson {
        var shown: [Section] = mara.sections.compactMap { section in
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
                return Section(
                    kind: section.kind,
                    count: 23,
                    tiles: section.tiles,
                    held: 15
                )
            }
            return section
        }
        shown.append(
            Section(
                kind: .role(
                    heading: .word("Producer"),
                    role: BridgePersonRoleKey(role: "producer", roleWords: nil)
                ),
                count: 1,
                tiles: [Tile("Harbor Bells", "Ines Varga Trio", 1988)]
            )
        )
        return BoardPerson(
            name: mara.name,
            bio: mara.bio,
            links: [
                "Wikipedia", "Website", "Discogs", "MusicBrainz", "Wikidata",
            ],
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
        ],
        bioFromDiscogs: true
    )
}

extension ShotScene {
    /// The tiles of each section of the page, in the sections' order.
    private static func libraryTiles(
        _ person: BoardPerson
    ) -> [(kind: BridgePersonSectionKind, albums: [BridgeAlbumAppearance])] {
        person.sections.map { section in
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
    }

    /// The reads of the page the board draws for `person`.
    static func personPage(
        _ person: BoardPerson,
        otherNames: [BridgeOtherName]? = nil,
        onAlbums: @escaping @Sendable () -> Void = {}
    ) -> PersonReads {
        let tiles = libraryTiles(person)
        return PersonReads.fixed(
            head: BridgePersonHead(
                personId: person.name,
                name: person.name,
                picture: person.hasPicture ? cover(person.name) : nil,
                alsoKnownAs: otherNames,
                linked: person.notice == .noRecord
                    ? []
                    : [
                        BridgeLinkedRecord(
                            catalog: .discogs,
                            recordId: "284731",
                            url: "https://example.com/discogs/284731"
                        )
                    ],
                unlinked: person.notice == .noRecord
                    ? [.musicBrainz, .discogs] : [.musicBrainz]
            ),
            sections: person.sections.map(pageSection),
            shownText: BridgePersonShownText(
                bio: person.bio.isEmpty
                    ? nil
                    : BridgePersonBio(
                        text: person.bio,
                        source: person.bioFromDiscogs ? .discogs : .wikipedia
                    ),
                links: person.links.isEmpty ? nil : person.webLinks,
                discogsPage: person.bioFromDiscogs || person.pictureFromDiscogs
                    ? boardDiscogsPage : nil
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
            membersDiscogs: BridgeMembershipDiscogsPages(
                personPage: person.membersFromDiscogs ? boardDiscogsPage : nil,
                seeAll: person.membersFromDiscogs ? boardDiscogsPage : nil
            ),
            works: workRows(person),
            listing: BridgePersonListing(
                sections: person.sections.map {
                    listedSection($0, discogsPage: albumsDiscogsPage(person))
                },
                notice: person.notice
            ),
            listedAlbums: listedAlbums(person, tiles: tiles),
            listedWorks: listedWorks(person),
            wholeListDiscogsPage: albumsDiscogsPage(person)
        )
    }

    private static func albumsDiscogsPage(_ person: BoardPerson) -> URL? {
        person.albumsFromDiscogs ? boardDiscogsPage : nil
    }

    private static func listedSection(
        _ section: BoardPerson.Section,
        discogsPage: URL?
    ) -> BridgeListedSection {
        let page = pageSection(section)
        return BridgeListedSection(
            kind: page.kind,
            count: page.count,
            held: section.held ?? page.count,
            shown: page.shown,
            most: page.most,
            showsSeeAll: page.showsSeeAll,
            discogsPage: section.kind == .albums ? discogsPage : nil
        )
    }

    /// The albums of each section that lists some the library lacks, in the
    /// board's order.
    private static func listedAlbums(
        _ person: BoardPerson,
        tiles: [(
            kind: BridgePersonSectionKind, albums: [BridgeAlbumAppearance]
        )]
    ) -> [BridgePersonSectionKind: [BridgeListedAlbum]] {
        var rows: [BridgePersonSectionKind: [BridgeListedAlbum]] = [:]
        for (section, held) in zip(person.sections, tiles)
        where section.tiles.contains(where: \.lacked) {
            rows[section.kind] = zip(section.tiles, held.albums)
                .map { tile, album in
                    tile.lacked
                        ? .lacked(
                            item: BridgeLackedItem(
                                id: tile.title,
                                title: tile.title,
                                year: UInt32(tile.year),
                                credit: tile.artist,
                                coverUrl: tile.title
                            )
                        )
                        : .held(album: album)
                }
        }
        return rows
    }

    /// The Works section's rows where it lists some the library lacks, in
    /// the board's order.
    private static func listedWorks(_ person: BoardPerson)
        -> [BridgeListedWork]?
    {
        let works = person.sections.flatMap { $0.works }
        guard works.contains(where: \.lacked) else { return nil }
        return zip(works, workRows(person))
            .map { work, row in
                work.lacked
                    ? .lacked(
                        item: BridgeLackedItem(
                            id: work.title,
                            title: work.title,
                            year: nil,
                            credit: person.name,
                            coverUrl: nil
                        )
                    )
                    : .credited(work: row)
            }
    }

    private static func pageSection(
        _ section: BoardPerson.Section
    ) -> BridgeListedSection {
        let rows =
            switch section.kind.source {
            case .catalogued(.works): section.works.count
            case .catalogued: section.tiles.count
            case .membership: section.members.count
            }
        let shown = UInt64(rows)
        return BridgeListedSection.ofLibrary(
            kind: section.kind,
            count: section.count,
            shown: shown,
            most: shown,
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
