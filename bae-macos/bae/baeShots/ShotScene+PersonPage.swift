import BaeKit
import SwiftUI

@testable import bae

/// A person's page in the artists and composers views, as the boards draw
/// it: an artist with albums, works and a role, the same with sections long
/// enough for See all, and a composer with works, parts and roles.
extension ShotScene {
    static let personPageScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.artists",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140)
        },
        ShotScene(
            id: "mac.library.person.long",
            // The board's window is 1500 points tall; the shots' free area is
            // 1170.
            size: CGSize(width: 1200, height: 1170),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.mara, height: 1170)
        },
        ShotScene(
            id: "mac.library.person-edit",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.plain))
        },
        ShotScene(
            id: "mac.library.person-edit.loading",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.loading))
        },
        ShotScene(
            id: "mac.library.person-edit.sources",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.sources))
        },
        ShotScene(
            id: "mac.library.person-edit.offline",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.offline))
        },
        ShotScene(
            id: "mac.library.person-edit.svenska",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.svenska))
        },
        ShotScene(
            id: "mac.library.person-edit.other-names",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.otherNames))
        },
        ShotScene(
            id: "mac.library.person.link",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .link)
        },
        ShotScene(
            id: "mac.library.person-pictures",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.sources))
        },
        ShotScene(
            id: "mac.library.person-pictures.kept",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.kept))
        },
        ShotScene(
            id: "mac.library.person-pictures.fetching",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.fetching))
        },
        ShotScene(
            id: "mac.library.person-pictures.offline",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.offline))
        },
        ShotScene(
            id: "mac.library.person-pictures.added",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.added))
        },
        ShotScene(
            id: "mac.library.person.merge",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.mara, height: 1140, modal: .merge)
        },
        ShotScene(
            id: "mac.library.person.merge-confirm",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.mara, height: 1140, modal: .mergeConfirm)
        },
        ShotScene(
            id: "mac.library.person.composer",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.ada, height: 1140)
        },
    ]
}

/// What a board's person page shows: the person, the people the board's list
/// names, and the sections with the rows the board draws of each.
private struct BoardPerson {
    struct Section {
        let kind: BridgePersonSectionKind
        /// The count the heading shows.
        let count: UInt64
        /// The tiles the board draws: title, artist line and year.
        var tiles: [Tile] = []
        /// The rows the board draws: title, cover and whether a part.
        var works: [Work] = []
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

        init(_ title: String, _ art: String, _ part: Bool) {
            self.title = title
            self.art = art
            self.part = part
        }
    }

    let name: String
    let bio: String
    let links: [String]
    let composer: Bool
    let list: [String]
    let sections: [Section]
}

extension BoardPerson {
    /// The links as core hands them over: each with the site it classifies
    /// the address as.
    fileprivate var webLinks: [BridgeWebLink] {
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

    fileprivate static let people = [
        "Ada Lindqvist", "Juno Vale", "Mara Quill",
        "Northlight String Quartet", "Odile Fen", "Tomas Brell",
    ]

    fileprivate static let juno = BoardPerson(
        name: "Juno Vale",
        bio:
            "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since.",
        links: [
            "Wikipedia", "Website", "Bandcamp", "Discogs", "MusicBrainz",
            "YouTube", "Instagram", "SoundCloud", "AllMusic", "Wikidata",
            "Facebook",
        ],
        composer: false,
        list: people,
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

    fileprivate static let mara = BoardPerson(
        name: "Mara Quill",
        bio:
            "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, alone, with her quartet and with the Northlight String Quartet.",
        links: ["Wikipedia", "Website", "Discogs", "MusicBrainz", "Wikidata"],
        composer: false,
        list: people,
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
                    Tile("Low Tide Hours", nil, 1992),
                    Tile("Winter Coat", nil, 1995),
                    Tile("Open Water", nil, 1998),
                    Tile("Quiet Hours", nil, 2001),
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

    fileprivate static let ada = BoardPerson(
        name: "Ada Lindqvist",
        bio:
            "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and records with the Northlight String Quartet.",
        links: ["Wikipedia", "Discogs", "MusicBrainz"],
        composer: true,
        list: people,
        sections: [
            Section(
                kind: .works,
                count: 6,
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
    private static func mergePreview(_ person: BoardPerson)
        -> BridgeMergePreview
    {
        func head(_ name: String) -> BridgePersonHead {
            BridgePersonHead(
                artistId: name,
                name: name,
                picture: name == person.name ? cover(name) : nil,
                alsoCreditedAs: nil,
                linked: [],
                unlinked: []
            )
        }
        func counted(_ kinds: [BridgePersonSectionKind], _ counts: [UInt64])
            -> [BridgeMergeSection]
        {
            zip(kinds, counts).map { BridgeMergeSection(kind: $0, count: $1) }
        }
        let own = person.sections.map(\.kind)
        let ownCounts = person.sections.map(\.count)
        let other = [role("Guitar"), role("Producer")]
        return BridgeMergePreview(
            first: BridgeMergePerson(
                head: head(person.name),
                sections: counted(own, ownCounts)
            ),
            second: BridgeMergePerson(
                head: head("Mara Quil"),
                sections: counted(other, [1, 1])
            ),
            merged: BridgeMergedPage(
                picture: cover(person.name),
                sections: counted(own, ownCounts.map { $0 + 1 })
            )
        )
    }

    /// The sources a modal reads: the pictures sheet's, the editor's menus, or
    /// the artists a catalog lists for the link sheet.
    private static func personSources(_ modal: PersonModal?) -> PersonSources {
        let bytes: @Sendable (String) throws -> Data = { _ in
            try BoardArtwork.data(named: "Low Tide Hours")
        }
        let none = BridgeTextMenu(rows: [], unreachable: nil)
        var menus = BridgePersonSourceMenus(
            name: none,
            bio: none,
            links: BridgeLinksMenu(rows: [], unreachable: nil)
        )
        var pictures = BridgePersonSourcePictures(
            sections: [],
            asking: nil,
            unreachable: nil
        )
        var search = BridgeCatalogSearchState.searching
        switch modal {
        case .pictures(let shot): pictures = pictureSections(shot)
        case .link: search = .found(matches: catalogMatches)
        default: menus = sourceMenus(modal?.editorShot ?? .plain)
        }
        return PersonSources.fixed(
            menus: menus,
            pictures: pictures,
            search: search,
            bytes: bytes
        )
    }

    /// The artists MusicBrainz lists under the person's name.
    private static var catalogMatches: [BridgeCatalogArtistMatch] {
        func match(_ name: String, _ says: String, _ id: String)
            -> BridgeCatalogArtistMatch
        {
            BridgeCatalogArtistMatch(
                recordId: id,
                name: name,
                says: .musicBrainz(
                    disambiguation: says,
                    kind: nil,
                    country: nil,
                    begin: nil,
                    end: nil
                )
            )
        }
        return [
            match(
                "Juno Vale",
                "Norwegian singer and pianist, born 1974",
                "7d1c0e52"
            ),
            match("Juno Vale", "Drummer from Leeds", "3a9f21b0"),
            match(
                "Juno Vale & the Low Hours",
                "Band, 2012 to 2016",
                "c48e7d11"
            ),
        ]
    }

    /// What core hands the pictures sheet in a state: Wikimedia Commons has
    /// three pictures and Discogs four.
    private static func pictureSections(_ shot: PicturesShot)
        -> BridgePersonSourcePictures
    {
        let kept = PersonModal.pictures(shot).keptSources
        func section(_ source: BridgeFetchedSource, _ count: Int)
            -> BridgePictureSection
        {
            BridgePictureSection(
                source: source,
                state: .pictures(
                    pictures: (1...count)
                        .map {
                            let address = PicturesShot.address(source, $0)
                            return BridgeSourcePicture(
                                url: address,
                                kept: kept.contains(address)
                            )
                        },
                    count: UInt32(count)
                )
            )
        }
        switch shot {
        case .fetching:
            return BridgePersonSourcePictures(
                sections: [
                    BridgePictureSection(source: .commons, state: .asking),
                    BridgePictureSection(source: .discogs, state: .asking),
                ],
                asking: [.commons, .discogs],
                unreachable: nil
            )
        case .offline:
            return BridgePersonSourcePictures(
                sections: [],
                asking: nil,
                unreachable: [.commons, .discogs]
            )
        default:
            return BridgePersonSourcePictures(
                sections: [section(.commons, 3), section(.discogs, 4)],
                asking: nil,
                unreachable: nil
            )
        }
    }

    /// The menus while the sources ask, and when none can be reached.
    private static func unansweredMenus(_ shot: EditorShot)
        -> BridgePersonSourceMenus
    {
        let sources: [BridgePersonSource] = [
            .wikipedia, .discogs, .musicBrainz,
        ]
        let unreachable: [BridgePersonSource]? =
            shot == .offline ? [.wikipedia, .discogs] : nil
        let rows = shot == .offline ? [] : sources
        let text = BridgeTextMenu(
            rows: rows.map { BridgeTextMenuRow(source: $0, state: .asking) },
            unreachable: unreachable
        )
        let links = BridgeLinksMenu(
            rows: rows.map { BridgeLinksMenuRow(source: $0, state: .asking) },
            unreachable: unreachable
        )
        return BridgePersonSourceMenus(name: text, bio: text, links: links)
    }

    /// What core hands the editor's source menus in a state.
    private static func sourceMenus(_ shot: EditorShot)
        -> BridgePersonSourceMenus
    {
        if shot == .loading || shot == .offline {
            return unansweredMenus(shot)
        }
        func row(_ source: BridgePersonSource, _ state: BridgeTextRowState)
            -> BridgeTextMenuRow
        {
            BridgeTextMenuRow(source: source, state: state)
        }
        func menu(_ rows: [BridgeTextMenuRow]) -> BridgeTextMenu {
            BridgeTextMenu(rows: rows, unreachable: nil)
        }
        return BridgePersonSourceMenus(
            name: menu([
                row(.wikipedia, .nothing),
                row(.discogs, .gives(value: "Juno Vale")),
                row(.musicBrainz, .gives(value: "Juno Vale")),
            ]),
            bio: menu([
                row(
                    .wikipedia,
                    .gives(
                        value:
                            "Juno Vale is a singer and pianist from Bergen who writes slow, close songs for voice and piano. Her fourth record came out in 2009."
                    )
                ),
                row(
                    .discogs,
                    .gives(
                        value:
                            "Singer and pianist from Bergen. Records for Northlight Recordings."
                    )
                ),
                row(.musicBrainz, .nothing),
            ]),
            links: BridgeLinksMenu(
                rows: [
                    BridgeLinksMenuRow(
                        source: .wikipedia,
                        state: .gives(value: ["https://example.com/wiki"])
                    ),
                    BridgeLinksMenuRow(source: .discogs, state: .nothing),
                    BridgeLinksMenuRow(source: .musicBrainz, state: .nothing),
                ],
                unreachable: nil
            )
        )
    }

    /// A section as core delivers it for the board's page: it shows the rows
    /// the board draws and offers See all when it lists more.
    private static func pageSection(
        _ section: BoardPerson.Section
    ) -> BridgePersonSection {
        let shown = UInt64(
            section.kind.isWorks ? section.works.count : section.tiles.count
        )
        return BridgePersonSection(
            kind: section.kind,
            count: section.count,
            shown: shown,
            showsSeeAll: section.count > shown
        )
    }

    /// The bio and links the editor's fields show in a language.
    nonisolated private static func editText(
        _ person: BoardPerson,
        language: String?
    ) -> BridgePersonEditText {
        language == "sv"
            ? BridgePersonEditText(
                nameSource: .discogs,
                linksSource: .discogs,
                language: "sv",
                bio: BridgePersonBio(
                    text:
                        "Juno Vale är en sångerska och pianist som skriver långsamma, nära sånger för röst och piano.",
                    source: .wikipedia
                ),
                links: person.webLinks,
                languages: boardLanguages(selected: "sv")
            )
            : BridgePersonEditText(
                nameSource: .discogs,
                linksSource: .discogs,
                language: "en",
                bio: BridgePersonBio(text: person.bio, source: .wikipedia),
                links: person.webLinks,
                languages: boardLanguages(selected: "en")
            )
    }

    /// The library's two languages, as the editor's language control lists
    /// them, with `selected` showing.
    nonisolated private static func boardLanguages(selected: String)
        -> [BridgeEditLanguage]
    {
        [("en", "English"), ("sv", "Svenska")]
            .map { tag, name in
                BridgeEditLanguage(
                    tag: tag,
                    name: name,
                    selected: tag == selected
                )
            }
    }

    /// The reads of the page the board draws for `person`.
    private static func personPage(
        _ person: BoardPerson,
        edit: EditorShot? = nil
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
                artistId: person.name,
                name: person.name,
                picture: cover(person.name),
                alsoCreditedAs: edit == .otherNames
                    ? [BridgeCreditName(key: "m-quill", name: "M. Quill")]
                    : nil,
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
                bio: BridgePersonBio(text: person.bio, source: .wikipedia),
                links: person.links.isEmpty ? nil : person.webLinks
            ),
            albums: { kind in tiles.first { $0.kind == kind }?.albums ?? [] },
            works: workRows(person)
        )
    }

    /// The reads of the editor, pictures sheet and merge the board draws for
    /// `person`.
    private static func personEditor(
        _ person: BoardPerson,
        keptPictures: Int = 2,
        keptSources: Set<String> = []
    ) -> PersonEditorReads {
        PersonEditorReads.fixed(
            editText: { editText(person, language: $0.language) },
            pictures: keptPicturesRows(person, keptPictures),
            keptSources: keptSources,
            merge: (candidates: mergeCandidates, preview: mergePreview(person))
        )
    }

    /// The pictures kept for `person`, the first of them main.
    private static func keptPicturesRows(
        _ person: BoardPerson,
        _ count: Int
    ) -> [BridgePersonPicture] {
        (1...count)
            .map { index in
                BridgePersonPicture(
                    pictureId: String(index),
                    image: cover(
                        index == 1 ? person.name : "Glass Weather \(index)"
                    ),
                    isMain: index == 1,
                    originUrl: nil
                )
            }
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
                        composerNames: person.name,
                        linkedReleaseCount: 1,
                        representativeCover: cover(work.art)
                    ),
                    part: work.part
                )
            }
    }

    /// What opens over the person's page.
    fileprivate enum PersonModal {
        case editor(EditorShot)
        case merge
        case mergeConfirm
        case link
        case pictures(PicturesShot)

        /// How many pictures the person keeps in the state.
        var keptPictures: Int {
            if case .pictures(.added) = self {
                3
            }
            else {
                2
            }
        }

        /// The source pictures the library keeps a copy of in the state: the
        /// board's third Discogs picture.
        var keptSources: Set<String> {
            if case .pictures = self {
                [PicturesShot.address(.discogs, 3)]
            }
            else {
                []
            }
        }

        /// The editor state the modal shows, when it is the editor.
        var editorShot: EditorShot? {
            if case .editor(let shot) = self {
                shot
            }
            else {
                nil
            }
        }
    }

    /// The pictures sheet's states the boards draw.
    fileprivate enum PicturesShot {
        case sources, kept, fetching, offline, added

        /// The picture the person just added with Add picture…, when the
        /// board shows one.
        var added: String? { self == .added ? "3" : nil }

        /// The picture the board has picked, among the person's `kept`
        /// pictures.
        func pick(among kept: [BridgePersonPicture])
            -> MacPictureGallery.Pick
        {
            switch self {
            case .sources: .source(.discogs, Self.address(.discogs, 1))
            case .kept: .kept(pictureId: kept[1].pictureId)
            case .fetching, .offline: .kept(pictureId: kept[0].pictureId)
            case .added: .kept(pictureId: kept[2].pictureId)
            }
        }

        /// The address of the `index`th picture a source shows.
        static func address(_ source: BridgeFetchedSource, _ index: Int)
            -> String
        {
            "file:///shots/\(source.name)/\(index).png"
        }
    }

    /// The editor's states the boards draw.
    fileprivate enum EditorShot {
        case plain, loading, sources, offline, svenska, otherNames

        /// Whether the state shows the bio's source menu open.
        var opensBioMenu: Bool {
            self == .loading || self == .sources || self == .offline
        }
    }

    fileprivate static func personPageStage(
        _ person: BoardPerson,
        height: CGFloat,
        modal: PersonModal? = nil
    ) -> ShotStage {
        let uiStore = UiStore()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            artists: person.list.map {
                artistSummary($0, albums: 1)
            },
            composers: person.list.map {
                BridgeComposerSummary(
                    artistId: $0,
                    name: $0,
                    countLine: BridgeCountLabel(
                        key: "core.library.work_count",
                        count: 1
                    ),
                    linkedReleaseCount: 1,
                    image: cover($0)
                )
            },
            personReads: personPage(person, edit: modal?.editorShot),
            personEditorReads: personEditor(
                person,
                keptPictures: modal?.keptPictures ?? 2,
                keptSources: modal?.keptSources ?? []
            ),
            personSources: personSources(modal)
        )
        if person.composer {
            uiStore.setLibraryBrowserMode(.composers)
            backing.session.selectComposer(person.name)
        }
        else {
            uiStore.setLibraryBrowserMode(.artists)
            backing.session.selectArtist(person.name)
        }
        if let modal {
            present(modal, over: person, in: uiStore)
        }
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            size: CGSize(width: 1200, height: height)
        )
        return ShotStage(window, images: images) {
            (backing.session.artists.list?.positionCount ?? 0) > 0
                || (backing.session.composers.list?.positionCount ?? 0) > 0
        }
    }

    /// Open `modal` over the page of `person`, as the page's menu opens it.
    private static func present(
        _ modal: PersonModal,
        over person: BoardPerson,
        in uiStore: UiStore
    ) {
        let name = person.name
        switch modal {
        case .editor(let shot):
            uiStore.presentSizedModal { _ in
                MacPersonEditor(
                    artistId: name,
                    language: shot == .svenska ? "sv" : nil,
                    openField: shot.opensBioMenu ? .bio : nil,
                    onClose: {}
                )
                .background(Theme.surfaceElevated)
            }
        case .link:
            uiStore.presentModal {
                MacLinkCatalogSheet(
                    artistId: name,
                    personName: name,
                    catalog: .musicBrainz,
                    onClose: {}
                )
            }
        case .pictures(let shot):
            uiStore.presentSizedModal { _ in
                MacPictureGallery(
                    artistId: name,
                    personName: name,
                    pick: shot.pick(
                        among: keptPicturesRows(
                            person,
                            modal.keptPictures
                        )
                    ),
                    added: shot.added,
                    onClose: {}
                )
                .background(Theme.surfaceElevated)
            }
        case .merge:
            uiStore.presentModal {
                MacPersonMerge(
                    artistId: name,
                    personName: name,
                    text: "Mara",
                    onClose: {}
                )
            }
        case .mergeConfirm:
            uiStore.presentModal {
                MacPersonMerge(
                    artistId: name,
                    personName: name,
                    pickedId: "Mara Quil",
                    onClose: {}
                )
            }
        }
    }

    /// The people the merge board's finder finds.
    private static var mergeCandidates: [BridgeMergeCandidate] {
        [
            mergeCandidate(
                "Mara Quil",
                picture: nil,
                sections: [role("Guitar"), role("Producer")]
            ),
            mergeCandidate(
                "Mara Quill Quartet",
                picture: cover("Mara Quill Quartet"),
                sections: [.albums]
            ),
        ]
    }

    private static func role(_ name: String) -> BridgePersonSectionKind {
        .role(
            heading: .word(name),
            role: BridgePersonRoleKey(
                role: name.lowercased(),
                roleWords: nil
            )
        )
    }

    private static func mergeCandidate(
        _ name: String,
        picture: BridgeImageRef?,
        sections: [BridgePersonSectionKind]
    ) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingArtist(
                    artistId: name,
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: picture,
                matchedCreditName: nil
            ),
            sections: sections
        )
    }
}
