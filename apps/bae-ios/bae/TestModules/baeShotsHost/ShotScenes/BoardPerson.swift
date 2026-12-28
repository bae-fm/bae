import BaeKit
import BaeKitServices
import Foundation

/// The people whose pages the person boards draw: Juno Vale, a singer with
/// albums, works and one role; Mara Quill, whose sections are long; Ada
/// Lindqvist, a composer; and Northlight String Quartet, a band.
enum BoardPerson {
    /// The sites the Juno Vale board links, in the board's order.
    static let junoSites: [(url: String, site: BridgeLinkSite)] = [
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

    /// A work of a Works section, with the cover its board draws on its row.
    struct Work {
        let title: String
        let cover: String
        var part = false
    }

    /// An album or work of a catalog that the library lacks.
    struct Lacked {
        let title: String
        var year: UInt32?
        /// The artists of an album of a role's section, or a work's writers.
        var credit: String?
    }

    /// What a person's page lists besides the person's name.
    struct Content {
        var bio: String?
        var links: [(url: String, site: BridgeLinkSite)] = []
        var albums: [BridgeAlbumAppearance] = []
        var works: [Work] = []
        var members: [BridgePersonMember] = []
        var memberOf: [BridgePersonMember] = []
        /// How many albums and works the person's page lists in all, when it
        /// shows only the first five of them, and how many of those the
        /// library holds, when it lists some the library lacks and these rows
        /// are not all it holds.
        var albumCount: Int?
        var albumsHeld: Int?
        var workCount: Int?
        var worksHeld: Int?
        /// The same for a role section, by role.
        var roleCounts: [String: Int] = [:]
        var rolesHeld: [String: Int] = [:]
        /// The albums, works and role albums the library lacks, which follow
        /// the ones it holds.
        var lackedAlbums: [Lacked] = []
        var lackedWorks: [Lacked] = []
        var lackedRoles: [String: [Lacked]] = [:]
        /// The names the person's credits print besides their own.
        var alsoKnownAs: [BridgeOtherName]?
        /// Whether the person's bio came from Discogs, whose notice the page
        /// shows in place of a source line.
        var bioFromDiscogs = false
        /// Whether Discogs named an album the library lacks, which puts its
        /// notice under the albums.
        var albumsFromDiscogs = false
        /// Whether Discogs named the person's members or bands, which puts its
        /// notice under them.
        var membersFromDiscogs = false
        /// The line the page shows about lists bae has not saved whole.
        var notice: BridgeListsNotice?
        var noPicture = false
        var roles: [(role: String, albums: [BridgeAlbumAppearance])] = []
    }

    /// Everything a person's page reads.
    struct Page {
        var head: BridgePersonHead
        let listing: BridgePersonListing
        let shownText: BridgePersonShownText
        let albums: [BridgeCataloguedSection: [BridgeListedAlbum]]
        let people: [BridgePersonSectionKind: [BridgePersonMember]]
        /// Where the notice under the members or bands leads.
        let membersDiscogs: BridgeMembershipDiscogsPages
        let works: [BridgeListedWork]
    }

    static let juno = page(
        "Juno Vale",
        Content(
            bio:
                "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since. Her songs are recorded live in one room, with the singer and the piano close to the microphones, and she has toured the same small halls every autumn for ten years. Her second record sold out its first pressing in a week, and she still answers every letter she gets. She now writes for other singers as well, and teaches a short course on writing for voice each spring.",
            links: junoSites,
            albums: [
                BoardLibrary.album("Winter Kitchen", "Juno Vale", 1998),
                BoardLibrary.album("Glass Weather", "Juno Vale", 2003),
                BoardLibrary.album("Midnight Circuit", "Juno Vale", 2009),
            ],
            works: [
                Work(title: "Glass Weather", cover: "Glass Weather"),
                Work(title: "Weather Song", cover: "Glass Weather"),
            ],
            roles: [("Piano", [BoardLibrary.album("Low Tide Hours", "Mara Quill", 1992)])]
        )
    )

    static let mara = page(
        "Mara Quill",
        Content(
            bio:
                "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, alone, with her quartet and with the Northlight String Quartet. She writes most of her songs on a guitar she bought second-hand as a student, and records them in a few takes. Her live shows mix new songs with old ones, and she is known for rewriting a verse on the night. She has produced records for younger singers, and she keeps a small label that releases one album a year, always on vinyl first.",
            links: [junoSites[0], junoSites[1], junoSites[3], junoSites[4], junoSites[9]],
            albums: [
                BoardLibrary.album("Driftwood", "Mara Quill", 1972),
                BoardLibrary.album("Northbound", "Mara Quill", 1974),
                BoardLibrary.album("Field Recordings", "Mara Quill", 1979),
                BoardLibrary.album("Tide Table", "Mara Quill", 1983),
                BoardLibrary.album("Slow Harbor", "Mara Quill", 1986),
                BoardLibrary.album("Low Tide Hours", "Mara Quill", 1992),
            ],
            works: [
                Work(title: "Harbor Lights", cover: "Low Tide Hours"),
                Work(title: "Night Ferry", cover: "Low Tide Hours"),
                Work(title: "Field Song", cover: "Field Recordings"),
                Work(title: "Northbound", cover: "Northbound"),
                Work(title: "Salt Road", cover: "Driftwood"),
            ],
            memberOf: [
                member("Mara Quill Quartet", "Guitar and voice"),
                member("Northlight String Quartet", "First violin"),
            ],
            albumCount: 41,
            albumsHeld: 24,
            workCount: 58,
            worksHeld: 31
        )
    )

    static let band = page(
        "Northlight String Quartet",
        Content(
            bio:
                "Northlight String Quartet is a string quartet that plays new music and records with singers. Its members met as students and have kept the same line-up since their first concert. They rehearse four days a week in a converted schoolroom, and they play from memory whenever the music allows it. Their records of new music have been commissioned by festivals across the country, and they give one open rehearsal each month. They also teach young quartets, and several of their students now play in orchestras and chamber groups of their own.",
            links: Array(junoSites.prefix(2)) + [junoSites[3]],
            albums: [BoardLibrary.album("Bowed Light", "Northlight String Quartet", 2001)],
            works: [],
            members: [
                member("Mara Quill", "First violin"),
                member("Elin Sand", "Second violin", picture: false),
                member("Petter Holm", "Viola", picture: false),
                member("Saga Lind", "Cello", picture: false),
            ],
            membersFromDiscogs: true,
            roles: [("Strings", [BoardLibrary.album("Glass Weather", "Juno Vale", 2003)])]
        )
    )

    static let ada = page(
        "Ada Lindqvist",
        Content(
            bio:
                "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and records with the Northlight String Quartet. Her scores are known for their long, slow lines and for leaving room for the players to breathe. She wrote her first quartet for a friend's wedding, and the piece has since been played in more than thirty countries. She also arranges folk songs for strings, and spends part of each year as a guest teacher at a small conservatory by the sea.",
            links: [junoSites[0], junoSites[3], junoSites[4]],
            albums: [],
            works: [
                Work(title: "Low Tide Suite", cover: "Blue Room Sessions"),
                Work(title: "I. Ebb", cover: "Blue Room Sessions", part: true),
                Work(title: "II. Slack Water", cover: "Blue Room Sessions", part: true),
                Work(title: "III. Flood", cover: "Blue Room Sessions", part: true),
                Work(title: "Harbor Waltz", cover: "Glass Harbor"),
                Work(title: "Nocturne for Two Pianos", cover: "Small Hours"),
            ],
            bioFromDiscogs: true,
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
            personId: BoardLibrary.id(name),
            name: name,
            picture: picture ? BoardArtwork.ref(name, type: .artist) : nil,
            instruments: [plays]
        )
    }
}
