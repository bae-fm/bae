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
    static let oldestFirst = [
        BridgeSortCriterion(field: .dateAdded, direction: .ascending)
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

    private static func isCredited(_ artist: String, on albumId: String)
        -> Bool
    {
        guard let artists = creditsByAlbum[albumId] else {
            preconditionFailure(
                "The grid fixture has no credits for \(albumId)."
            )
        }
        return artists.contains(artist)
    }

    private static let covers = Result {
        try covers(of: albums, pixels: 64)
    }

    /// Each album's cover, a square of `pixels` a side in the album's colour.
    private static func covers(
        of albums: [FakeAlbumPage],
        pixels: Int
    ) throws -> [String: Data] {
        try Dictionary(
            uniqueKeysWithValues: albums.map { page in
                guard let cover = page.album.cover,
                    let color = GridMotionChecks.fixtureColour(
                        ofTitle: page.album.title
                    )
                else {
                    preconditionFailure(
                        "A grid fixture album needs a cover color."
                    )
                }
                let picture = CGColor(
                    srgbRed: CGFloat(color[0]) / 255,
                    green: CGFloat(color[1]) / 255,
                    blue: CGFloat(color[2]) / 255,
                    alpha: 1
                )
                return (
                    cover.id,
                    try PngFixture.bytes(
                        width: pixels,
                        height: pixels,
                        color: picture
                    )
                )
            }
        )
    }

    static func handle(
        albums: [FakeAlbumPage],
        change: FakeAlbumChange? = nil,
        albumRange: [String]? = nil,
        orderedReleaseIds: [String]? = nil,
        albumTrackIds: [String]? = nil,
        playAnswer: BridgePlaybackValues? = nil,
        browseFailure: (@Sendable (BridgeAlbumsList) -> BridgeError?)? = nil,
        coverPixels: Int? = nil
    ) throws -> FakeAppHandle {
        let rows = albums.map(\.appearance)
        let (grouped, sections) = artistGroups(rows)
        var people = FakePeopleState.runLibrary(
            albums: albums.filter { isCredited("Artist", on: $0.album.id) }
        )
        people.persons += sections.filter { $0.title != "Artist" }
            .map { section in
                FakePeopleState.albumArtist(
                    section.title,
                    albums: rows.filter {
                        isCredited(section.title, on: $0.album.id)
                    }
                )
            }
        people.artists = sections.map { section in
            guard
                let person = people.persons.first(where: {
                    $0.personId == section.id
                })
            else { preconditionFailure("\(section.title) has no page.") }
            return FakePeopleState.summary(
                of: person,
                key: "core.library.album_count",
                count: section.albumCount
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
            browseFailure: browseFailure,
            people: people,
            playAnswer: playAnswer,
            coversById: try coverPixels.map {
                try covers(of: albums, pixels: $0)
            } ?? covers.get(),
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
            let id = FakePeopleState.personId(artist)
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

    /// `rows`, newest first, in the order core gives a sort led by artist:
    /// albums of one artist line go newest first when the sort then says so,
    /// and by id otherwise.
    nonisolated private static func sortedByArtist(
        _ rows: [BridgeAlbumAppearance],
        criteria: [BridgeSortCriterion]
    ) -> [BridgeAlbumAppearance] {
        let ascending = criteria.first?.direction == .ascending
        let then = criteria.dropFirst().first
        let ties =
            then?.field == .dateAdded && then?.direction == .descending
            ? rows : rows.sorted { $0.album.id < $1.album.id }
        return ties.enumerated()
            .sorted { one, other in
                let oneLine = one.element.album.artistLine.text
                let otherLine = other.element.album.artistLine.text
                if oneLine == otherLine { return one.offset < other.offset }
                return ascending ? oneLine < otherLine : oneLine > otherLine
            }
            .map(\.element)
    }

    /// The row answers used by the sort and grouping interactions.
    private static func browseRows(
        _ rows: [BridgeAlbumAppearance],
        grouped: [BridgeAlbumAppearance],
        artists: [BridgeArtistSummary],
        composers: [BridgeComposerSummary]
    ) -> @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows {
        let artistsByCountAscending = artists.sorted {
            $0.countLine.count < $1.countLine.count
        }
        let artistsByCountDescending = artists.sorted {
            $0.countLine.count > $1.countLine.count
        }
        return { list in
            switch list {
            case .albumGrid(let criteria, let byArtist):
                if byArtist { return .albums(rows: grouped) }
                if criteria.first?.field == .artist {
                    return .albums(
                        rows: sortedByArtist(rows, criteria: criteria)
                    )
                }
                return .albums(
                    rows: criteria.first?.direction == .ascending
                        ? Array(rows.reversed()) : rows
                )
            case .artists(let criteria):
                if criteria.first?.field == .albumCount {
                    return .artists(
                        rows: criteria.first?.direction == .descending
                            ? artistsByCountDescending : artistsByCountAscending
                    )
                }
                return .artists(
                    rows: criteria.first?.direction == .descending
                        ? Array(artists.reversed()) : artists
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
