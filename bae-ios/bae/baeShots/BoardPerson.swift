import BaeKit
import Foundation

/// The people whose pages the person boards draw: Juno Vale, a singer with
/// albums, works and one role; Mara Quill, whose sections are long; Ada
/// Lindqvist, a composer; and Northlight String Quartet, a band.
enum BoardPerson {
    /// The sites the Juno Vale board links, in the board's order.
    private static let junoSites: [(url: String, site: BridgeLinkSite)] = [
        ("https://en.wikipedia.org/wiki/Juno_Vale", .wikipedia),
        ("https://junovale.example/", .website),
        ("https://junovale.bandcamp.com/", .bandcamp),
        ("https://www.discogs.com/artist/1", .discogs),
        ("https://musicbrainz.org/artist/1", .musicBrainz),
        ("https://www.youtube.com/@junovale", .youTube),
        ("https://www.instagram.com/junovale/", .instagram),
        ("https://soundcloud.com/junovale", .soundCloud),
        ("https://www.allmusic.com/artist/1", .allMusic),
        ("https://www.wikidata.org/wiki/Q1", .wikidata),
        ("https://www.facebook.com/junovale", .facebook),
    ]

    /// What a person's page lists besides the person's name.
    private struct Content {
        let bio: String
        let links: [(url: String, site: BridgeLinkSite)]
        let albums: [BridgeAlbumAppearance]
        let works: [(title: String, part: Bool)]
        var members: [BridgePersonMember] = []
        var memberOf: [BridgePersonMember] = []
        let roles: [(role: String, albums: [BridgeAlbumAppearance])]
    }

    /// Everything a person's page reads.
    struct Page {
        let head: BridgePersonHead
        let sections: BridgePersonSections
        let shownText: BridgePersonShownText
        let albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]]
        let people: [BridgePersonSectionKind: [BridgePersonMember]]
        let works: [BridgePersonWork]
    }

    static let juno = page(
        "Juno Vale",
        Content(
            bio:
                "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since.",
            links: junoSites,
            albums: [
                BoardLibrary.album("Winter Kitchen", "Juno Vale", 1998),
                BoardLibrary.album("Glass Weather", "Juno Vale", 2003),
                BoardLibrary.album("Midnight Circuit", "Juno Vale", 2009),
            ],
            works: [("Glass Weather", false), ("Weather Song", false)],
            roles: [("Piano", [BoardLibrary.album("Low Tide Hours", "Mara Quill", 1992)])]
        )
    )

    static let mara = page(
        "Mara Quill",
        Content(
            bio:
                "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, alone, with her quartet and with the Northlight String Quartet.",
            links: Array(junoSites.prefix(4)) + [junoSites[9]],
            albums: [
                BoardLibrary.album("Driftwood", "Mara Quill", 1972),
                BoardLibrary.album("Northbound", "Mara Quill", 1974),
                BoardLibrary.album("Field Recordings", "Mara Quill", 1979),
                BoardLibrary.album("Tide Table", "Mara Quill", 1983),
                BoardLibrary.album("Slow Harbor", "Mara Quill", 1986),
                BoardLibrary.album("Low Tide Hours", "Mara Quill", 1992),
            ],
            works: [
                ("Harbor Lights", false), ("Night Ferry", false), ("Field Song", false),
                ("Northbound", false), ("Salt Road", false),
            ],
            memberOf: [
                member("Mara Quill Quartet", "Guitar and voice"),
                member("Northlight String Quartet", "First violin"),
            ],
            roles: []
        )
    )

    static let band = page(
        "Northlight String Quartet",
        Content(
            bio:
                "Northlight String Quartet is a string quartet that plays new music and records with singers. Its members met as students and have kept the same line-up since their first concert.",
            links: Array(junoSites.prefix(2)) + [junoSites[3]],
            albums: [BoardLibrary.album("Bowed Light", "Northlight String Quartet", 2001)],
            works: [],
            members: [
                member("Mara Quill", "First violin"),
                member("Elin Sand", "Second violin", picture: false),
                member("Petter Holm", "Viola", picture: false),
                member("Saga Lind", "Cello", picture: false),
            ],
            roles: [("Strings", [BoardLibrary.album("Glass Weather", "Juno Vale", 2003)])]
        )
    )

    static let ada = page(
        "Ada Lindqvist",
        Content(
            bio:
                "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and records with the Northlight String Quartet.",
            links: [junoSites[0], junoSites[3], junoSites[4]],
            albums: [],
            works: [
                ("Low Tide Suite", false), ("I. Ebb", true), ("II. Slack Water", true),
                ("III. Flood", true), ("Harbor Waltz", false),
                ("Nocturne for Two Pianos", false),
            ],
            roles: [
                ("Arranger", [BoardLibrary.album("Paper Lanterns", "The Cold Assassins", 1971)]),
                ("Orchestrator", [BoardLibrary.album("Late Arrivals", "The Cold Assassins", 1974)]),
            ]
        )
    )

    /// A person of a Members or Member of section, who plays `plays`.
    private static func member(_ name: String, _ plays: String, picture: Bool = true)
        -> BridgePersonMember
    {
        BridgePersonMember(
            artistId: BoardLibrary.id(name),
            name: name,
            picture: picture ? BoardArtwork.ref(name, type: .artist) : nil,
            instruments: [plays]
        )
    }

    /// The page of `name`: its header, the sections its albums, works and
    /// roles make, and its bio and links in English.
    private static func page(_ name: String, _ content: Content) -> Page {
        let (bio, links, albums) = (content.bio, content.links, content.albums)
        let (works, roles) = (content.works, content.roles)
        var sections: [BridgePersonSection] = []
        var people: [BridgePersonSectionKind: [BridgePersonMember]] = [:]
        if !content.members.isEmpty {
            sections.append(section(.members, count: content.members.count))
            people[.members] = content.members
        }
        var albumRows: [BridgePersonSectionKind: [BridgeAlbumAppearance]] = [:]
        if !albums.isEmpty {
            sections.append(section(.albums, count: albums.count))
            albumRows[.albums] = albums
        }
        if !content.memberOf.isEmpty {
            sections.append(section(.memberOf, count: content.memberOf.count))
            people[.memberOf] = content.memberOf
        }
        if !works.isEmpty {
            // Core counts the works, and shows the rows of the first five of
            // them, the parts beneath each included.
            let heads = works.indices.filter { !works[$0].part }
            sections.append(
                section(
                    .works,
                    count: heads.count,
                    shown: heads.count > 5 ? heads[5] : works.count
                )
            )
        }
        for (role, rows) in roles {
            let kind = BridgePersonSectionKind.role(
                heading: BridgeCreditRole.word(role),
                role: BridgePersonRoleKey(role: role.lowercased(), roleWords: nil)
            )
            sections.append(section(kind, count: rows.count))
            albumRows[kind] = rows
        }
        return Page(
            head: BridgePersonHead(
                artistId: BoardLibrary.id(name),
                name: name,
                picture: BoardArtwork.ref(name, type: .artist),
                alsoCreditedAs: nil,
                linked: [],
                unlinked: []
            ),
            sections: BridgePersonSections(sections: sections),
            shownText: BridgePersonShownText(
                bio: BridgePersonBio(text: bio, source: .wikipedia),
                links: links.map(link)
            ),
            albums: albumRows,
            people: people,
            works: workRows(works, by: name)
        )
    }

    /// The rows of a Works section: each work by `composer`, a part set in
    /// under its work.
    private static func workRows(
        _ works: [(title: String, part: Bool)],
        by composer: String
    ) -> [BridgePersonWork] {
        works.enumerated()
            .map { index, work in
                BridgePersonWork(
                    id: Int64(index),
                    work: BridgeWorkSummary(
                        workId: BoardLibrary.id(work.title),
                        title: work.title,
                        composerNames: composer,
                        linkedReleaseCount: 1,
                        representativeCover: BoardArtwork.ref("Low Tide Hours")
                    ),
                    part: work.part
                )
            }
    }

    /// A section of `count` rows that shows the first five before See all, as
    /// core hands it over.
    private static func section(
        _ kind: BridgePersonSectionKind,
        count: Int,
        shown: Int? = nil
    ) -> BridgePersonSection {
        BridgePersonSection(
            kind: kind,
            count: UInt64(count),
            shown: UInt64(shown ?? min(count, 5)),
            showsSeeAll: count > 5
        )
    }

    /// A link to `url`, which opens at once for the sites core opens at
    /// once.
    private static func link(_ link: (url: String, site: BridgeLinkSite)) -> BridgeWebLink {
        let atOnce: Bool
        switch link.site {
        case .wikipedia, .wikidata, .discogs, .musicBrainz: atOnce = true
        default: atOnce = false
        }
        return BridgeWebLink(url: link.url, site: link.site, opensAtOnce: atOnce)
    }
}
