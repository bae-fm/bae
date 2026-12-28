import BaeKit

/// The pages the boards of the catalogs' lists draw: Odile Fen, whose lists
/// name albums and works the library lacks, and Tomas Brell, of whom no
/// catalog has a record.
extension BoardPerson {
    /// Odile Fen's page with each list saved whole.
    static let odile = page("Odile Fen", odileWholeContent())

    /// The same page where Discogs named an album the library lacks among the
    /// ones it shows.
    static let odileDiscogs = page("Odile Fen", odileWholeContent(albumsFromDiscogs: true))

    static let odileFetching = page("Odile Fen", odileContent(notice: .fetching(share: 0.4)))

    static let odileUnreachable = page(
        "Odile Fen",
        odileContent(lackedAlbums: [], notice: .unreachable)
    )

    static let tomas = page(
        "Tomas Brell",
        Content(
            albums: [
                BoardLibrary.album("Night Crossing", "Tomas Brell", 1982),
                BoardLibrary.album("Tin Roof", "Tomas Brell", 1985),
            ],
            notice: .noRecord,
            noPicture: true
        )
    )

    /// Odile's lists saved whole.
    private static func odileWholeContent(albumsFromDiscogs: Bool = false) -> Content {
        odileContent(
            lackedAlbums: [
                Lacked(title: "Lantern Year", year: 1968),
                Lacked(title: "Quiet Machinery", year: 1975),
                Lacked(title: "North Window", year: 1978),
            ],
            albumCount: 9,
            workCount: 12,
            lackedWorks: [
                Lacked(title: "Paper Weather", credit: "Odile Fen"),
                Lacked(title: "Second Harbor", credit: "Odile Fen"),
            ],
            vocals: true,
            albumsFromDiscogs: albumsFromDiscogs
        )
    }

    /// Odile's bio and links, the albums and works the library holds, and the
    /// ones it lacks.
    private static func odileContent(
        lackedAlbums: [Lacked] = [
            Lacked(title: "Lantern Year", year: 1968),
            Lacked(title: "Quiet Machinery", year: 1975),
        ],
        albumCount: Int? = nil,
        workCount: Int? = nil,
        lackedWorks: [Lacked] = [],
        vocals: Bool = false,
        albumsFromDiscogs: Bool = false,
        notice: BridgeListsNotice? = nil
    ) -> Content {
        Content(
            bio:
                "Odile Fen is a singer and pedal steel player who has made nine albums of slow country songs, most of them recorded at home. She sings on records by other bands, writes for radio plays, and tours each summer with a borrowed van.",
            links: [junoSites[0], junoSites[1], junoSites[3], junoSites[4]],
            albums: [
                BoardLibrary.album("Winter Kitchen", "Odile Fen", 1971),
                BoardLibrary.album("Copper Sky", "Odile Fen", 1972),
            ],
            works: [
                Work(title: "Copper Sky", cover: "Copper Sky"),
                Work(title: "Copper Wire", cover: "Copper Sky"),
                Work(title: "Margins", cover: "Winter Kitchen"),
            ],
            albumCount: albumCount,
            workCount: workCount,
            roleCounts: vocals ? ["Vocals": 3] : [:],
            lackedAlbums: lackedAlbums,
            lackedWorks: lackedWorks,
            lackedRoles: vocals
                ? [
                    "Vocals": [
                        Lacked(title: "Wire Songs", year: 1980, credit: "Tomas Brell"),
                        Lacked(title: "Glass Orchard", year: 1991, credit: "Ines Varga Trio"),
                    ]
                ] : [:],
            albumsFromDiscogs: albumsFromDiscogs,
            notice: notice,
            roles: vocals
                ? [("Vocals", [BoardLibrary.album("Glass Harbor", "Ines Varga Trio", 1959)])] : []
        )
    }
}
