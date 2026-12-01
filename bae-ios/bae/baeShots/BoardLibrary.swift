import BaeKit
import Foundation

/// What the library boards draw: the albums and artists they list, the
/// person, and this iPhone's libraries. Each cover and picture is named by
/// the title the board draws it for (`BoardArtwork.ref`).
enum BoardLibrary {
    // MARK: The album grid

    /// The albums of the boards' grid, in its order, each tile's line naming
    /// its artist.
    static let albums: [BridgeAlbumAppearance] = [
        album("Low Tide Hours", "Mara Quill", 1992),
        album("Paper Lanterns", "The Cold Assassins", 1971),
        album("Glass Harbor", "Ines Varga Trio", 1959),
        album("Copper Sky", "Odile Fen", 1972),
        album("Long Weekend", "The Cold Assassins", 1976),
        album("Field Recordings", "Mara Quill", 1979),
        album("Winter Kitchen", "Odile Fen", 1971),
        album("Small Hours", "Tomas Brell", 1965),
        album("Late Arrivals", "The Cold Assassins", 1974),
        album("Northbound", "Mara Quill", 1974),
    ]

    /// An album of the grid, its tile's line naming `artist`.
    static func album(
        _ title: String,
        _ artist: String,
        _ year: Int32,
        cover: Bool = true,
        unplayable: Bool = false
    ) -> BridgeAlbumAppearance {
        BridgeAlbumAppearance(
            album: bridgeAlbum(title, artist, year, cover: cover),
            primaryReleaseUnplayable: unplayable,
            displayArtistLine: .named(artist)
        )
    }

    /// An album of a grid grouped by artist, whose tile's line is its year.
    static func groupedAlbum(
        _ title: String,
        _ artist: String,
        _ year: Int32
    ) -> BridgeAlbumAppearance {
        BridgeAlbumAppearance(
            album: bridgeAlbum(title, artist, year, cover: true),
            primaryReleaseUnplayable: false,
            displayArtistLine: nil
        )
    }

    /// An artist's group of `albums`, starting at grid position `first`.
    static func group(
        _ artist: String,
        first: Int,
        albums: Int
    ) -> BridgeLibraryBrowseSection {
        BridgeLibraryBrowseSection(
            id: id(artist),
            title: artist,
            image: BoardArtwork.ref(artist, type: .artist),
            firstPosition: UInt64(first),
            albumCount: UInt64(albums),
            artistLines: Array(repeating: false, count: albums),
            countLine: albumCount(albums)
        )
    }

    // MARK: Artists

    /// The artists the Artists view lists, by name.
    static let artists = [
        artist("Ada Lindqvist", albums: 2),
        artist("Juno Vale", albums: 3),
        artist("Mara Quill", albums: 24),
        artist("Northlight String Quartet", albums: 1),
        artist("Odile Fen", albums: 2),
        artist("Tomas Brell", albums: 1),
    ]

    /// The artists the merge board's field finds for "Mara": every artist
    /// whose name holds it but Mara Quill, whose page the merge started on.
    static let maraMergeCandidates = [
        artist("Mara Quil", albums: 1),
        artist("Mara Quill Quartet", albums: 2),
    ]

    /// Mara Quill's page: four albums, and no other name.
    static let maraQuill = BridgeArtistDetail(
        artist: artist("Mara Quill", albums: 4),
        creditNames: [],
        albums: [
            album("Driftwood", "Mara Quill", 1972),
            album("Northbound", "Mara Quill", 1974),
            album("Field Recordings", "Mara Quill", 1979),
            album("Low Tide Hours", "Mara Quill", 1992),
        ],
        creditNameCount: 0,
        albumCount: 4
    )

    /// The Cold Assassins' page: three albums, and the two other names their
    /// tracks credit them by.
    static let coldAssassins = BridgeArtistDetail(
        artist: artist("The Cold Assassins", albums: 3),
        creditNames: ["Cold Assassins", "The Cold Assassins Band"]
            .map {
                BridgeArtistCreditName(
                    artistId: id("The Cold Assassins"),
                    credit: BridgeCreditName(key: $0, name: $0)
                )
            },
        albums: [
            album("Paper Lanterns", "The Cold Assassins", 1971),
            album("Late Arrivals", "The Cold Assassins", 1974),
            album("Long Weekend", "The Cold Assassins", 1976),
        ],
        creditNameCount: 2,
        albumCount: 3
    )

    // MARK: The person and the libraries

    /// Ana, the person this iPhone's library knows as its own, with no
    /// picture.
    static let ana = BridgePeople(
        own: BridgePerson(
            profile: BridgePersonProfile(
                id: "ana",
                name: "Ana",
                initials: "A",
                historySharing: .household,
                avatarVersion: nil
            ),
            membership: BridgeMember(
                id: "member-ana",
                role: .admin,
                access: nil,
                isSelf: true,
                canRemove: false,
                activeDevices: [],
                formerDevices: [],
                activeDeviceCount: 1,
                formerDeviceCount: 0
            )
        ),
        others: [],
        people: 1,
        devices: 1
    )

    /// This iPhone's libraries: Home music in Dropbox, which is open, and
    /// Odile's records in an S3 bucket.
    static let libraries: [BridgeLibrary] = [
        BridgeLibrary(
            id: "home",
            name: "Home music",
            path: "/libraries/home",
            state: .openable(
                storage: .dropbox(
                    location: .appFolder,
                    accountLabel: "name@example.com",
                    folderLabel: nil
                )
            ),
            isActive: true,
            offersOpen: true
        ),
        BridgeLibrary(
            id: "records",
            name: "Odile’s records",
            path: "/libraries/records",
            state: .openable(
                storage: .s3(
                    bucket: "my-bucket",
                    region: "us-east-1",
                    endpoint: nil,
                    profile: nil
                )
            ),
            isActive: false,
            offersOpen: true
        ),
    ]

    // MARK: Building blocks

    /// A track length as a clock label's fields: `minutes`:`seconds`.
    static func clock(_ minutes: UInt32, _ seconds: UInt32) -> BridgeDurationClock {
        BridgeDurationClock(negative: false, hours: nil, minutes: minutes, seconds: seconds)
    }

    /// The id a fixture gives the thing named `name`.
    static func id(_ name: String) -> String {
        "board-" + name.lowercased().replacingOccurrences(of: " ", with: "-")
    }

    /// The album `title` by `artist`, with the board's cover of it when
    /// `cover`.
    static func bridgeAlbum(
        _ title: String,
        _ artist: String,
        _ year: Int32,
        cover: Bool
    ) -> BridgeAlbum {
        BridgeAlbum(
            id: id(title),
            title: title,
            year: year,
            isCompilation: false,
            artistLine: .named(artist),
            releaseIds: [id("\(title) release")],
            primaryReleaseId: id("\(title) release"),
            cover: cover ? BoardArtwork.ref(title) : nil
        )
    }

    private static func albumCount(_ count: Int) -> BridgeCountLabel {
        BridgeCountLabel(key: "core.library.album_count", count: UInt64(count))
    }

    private static func artist(_ name: String, albums: Int) -> BridgeArtistSummary {
        BridgeArtistSummary(
            artistId: id(name),
            name: name,
            countLine: albumCount(albums),
            image: BoardArtwork.ref(name, type: .artist)
        )
    }
}
