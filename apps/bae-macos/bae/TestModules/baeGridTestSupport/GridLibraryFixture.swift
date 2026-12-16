import AppKit
import BaeKit
import FakeCore

@testable import baeTestSupport

/// Bridge answers for the grid window's albums, their artist groups, and the
/// artist and composer lists. The latest album comes first in `albums`.
@MainActor
enum GridLibraryFixture {
    static let newestFirst = [
        BridgeSortCriterion(field: .dateAdded, direction: .descending)
    ]

    private static let pages = (0..<40).reversed()
        .map { number in
            let artists = credits(number)
            let page = FakeAlbumPage.album(
                number: number,
                tracks: number == 0 ? 60 : 8,
                artist: artists.joined(separator: ", ")
            )
            return (page: page, artists: artists)
        }
    static let albums = pages.map(\.page)
    static let shortAlbums = Array(albums.suffix(6))
    private static let creditsByAlbum = Dictionary(
        uniqueKeysWithValues: pages.map { ($0.page.album.id, $0.artists) }
    )

    private static func credits(_ number: Int) -> [String] {
        switch number {
        case 1...4: ["Singer"]
        case 20: ["Guest One", "Guest Three", "Guest Two"]
        default: ["Artist"]
        }
    }

    static let covers: [String: Data] = Dictionary(
        uniqueKeysWithValues: albums.map { page in
            guard let cover = page.album.cover,
                let color = GridMotionChecks.fixtureColour(
                    ofTitle: page.album.title
                )
            else {
                preconditionFailure("A grid fixture album needs a cover color.")
            }
            let picture = CGColor(
                srgbRed: CGFloat(color[0]) / 255,
                green: CGFloat(color[1]) / 255,
                blue: CGFloat(color[2]) / 255,
                alpha: 1
            )
            do {
                return (
                    cover.id,
                    try makePngBytes(width: 64, height: 64, color: picture)
                )
            }
            catch {
                preconditionFailure("The test could not make a cover: \(error)")
            }
        }
    )

    static func handle(
        albums: [FakeAlbumPage],
        change: FakeAlbumChange? = nil,
        albumRange: [String]? = nil,
        orderedReleaseIds: [String]? = nil,
        albumTrackIds: [String]? = nil,
        playAnswer: BridgePlaybackValues? = nil
    ) -> FakeAppHandle {
        let rows = albums.map(\.appearance)
        let (grouped, sections) = artistGroups(rows)
        var people = FakePeopleState.runLibrary(albums: albums)
        people.artists = sections.map {
            BridgeArtistSummary(
                personId: $0.id,
                name: $0.title,
                countLine: .init(
                    key: "core.library.album_count",
                    count: $0.albumCount
                ),
                image: nil
            )
        }
        return FakeAppHandle(
            albumRows: rows,
            albumPages: albums,
            browseRows: browseRows(
                rows,
                grouped: grouped,
                artists: people.artists,
                composers: people.composers
            ),
            albumSections: sections,
            people: people,
            playAnswer: playAnswer,
            coversById: covers,
            albumTrackIds: albumTrackIds,
            albumRange: albumRange,
            orderedReleaseIds: orderedReleaseIds,
            albumChange: change
        )
    }

    private static func artistGroups(
        _ rows: [BridgeAlbumAppearance]
    ) -> ([BridgeAlbumAppearance], [BridgeLibraryBrowseSection]) {
        let groups = Dictionary(
            grouping: rows.flatMap { row in
                guard let artists = creditsByAlbum[row.album.id] else {
                    preconditionFailure(
                        "The grid fixture has no credits for \(row.album.id)."
                    )
                }
                return artists.map { artist in
                    (
                        artist,
                        BridgeAlbumAppearance(
                            album: row.album,
                            primaryReleaseUnplayable: row
                                .primaryReleaseUnplayable,
                            displayArtistLine: artists.count == 1
                                ? nil
                                : .named(
                                    artists.filter { $0 != artist }
                                        .joined(separator: ", ")
                                )
                        )
                    )
                }
            },
            by: { $0.0 }
        )
        .mapValues { $0.map(\.1) }
        var sections: [BridgeLibraryBrowseSection] = []
        var grouped: [BridgeAlbumAppearance] = []
        for (artist, group) in groups.sorted(by: { $0.key < $1.key }) {
            let id =
                "person-"
                + artist.lowercased().replacingOccurrences(of: " ", with: "-")
            sections.append(
                .fixture(
                    id,
                    title: artist,
                    firstPosition: UInt64(grouped.count),
                    albumCount: UInt64(group.count),
                    artistLines: group.map { $0.displayArtistLine != nil }
                )
            )
            grouped.append(contentsOf: group)
        }

        return (grouped, sections)
    }

    /// The row answers used by the sort and grouping interactions.
    private static func browseRows(
        _ rows: [BridgeAlbumAppearance],
        grouped: [BridgeAlbumAppearance],
        artists: [BridgeArtistSummary],
        composers: [BridgeComposerSummary]
    ) -> @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows {
        let byCount = [
            "Guest One", "Guest Three", "Guest Two", "Singer", "Artist",
        ]
        .compactMap { name in artists.first { $0.name == name } }
        let artistDescending = [
            "Singer", "Guest Two", "Guest Three", "Guest One", "Artist",
        ]
        .compactMap { name in artists.first { $0.name == name } }
        let singerFirst =
            rows.filter { $0.album.artistLine == .named("Singer") }
            + rows.filter { $0.album.artistLine != .named("Singer") }
        return { list in
            switch list {
            case .albumGrid(let criteria, let byArtist):
                if byArtist { return .albums(rows: grouped) }
                if criteria.first?.field == .artist {
                    return .albums(rows: singerFirst)
                }
                return .albums(
                    rows: criteria.first?.direction == .ascending
                        ? Array(rows.reversed()) : rows
                )
            case .artists(let criteria):
                if criteria.first?.field == .albumCount {
                    return .artists(rows: byCount)
                }
                return .artists(
                    rows: criteria.first?.direction == .descending
                        ? artistDescending : artists
                )
            case .composers(let criteria):
                return .composers(
                    rows: criteria.first?.direction == .descending
                        ? Array(composers.reversed()) : composers
                )
            }
        }
    }
}
