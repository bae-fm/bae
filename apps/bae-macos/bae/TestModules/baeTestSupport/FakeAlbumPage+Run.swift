import BaeKit
import FakeCore
import Foundation

extension FakeAlbumPage {
    /// The title of the run library's album of twelve discs and 147 tracks,
    /// which is the library's oldest and so the last card of the grid.
    static let twelveDiscAlbum = "Album 40"

    /// The library that the Mac window tests run on: albums 00 to 39 of eight
    /// tracks, each of one artist, albums 41 to 49 of four tracks, and the
    /// twelve-disc album, "Album 40", as the oldest. The grid lists the newest
    /// first, so the album of twelve discs is its last card. Each album has
    /// one release with a cover.
    static func runLibrary() -> [FakeAlbumPage] {
        let counts =
            (0..<40).reversed().map { (number: $0, tracks: $0 == 0 ? 60 : 8) }
            + (41..<50).reversed().map { (number: $0, tracks: 4) }
        return counts.map { album(number: $0.number, tracks: $0.tracks) }
            + [twelveDisc()]
    }

    /// The one picture that every cover read of the run library answers with,
    /// a black square.
    static var runCover: Data {
        do { return try makePngBytes(width: 64, height: 64) }
        catch {
            preconditionFailure("the cover picture was not made: \(error)")
        }
    }

    /// The discs' track counts of the twelve-disc album.
    private static let discs = [16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13]

    private static func name(_ number: Int) -> String {
        number < 10 ? "Album 0\(number)" : "Album \(number)"
    }

    private static func album(number: Int, tracks count: Int) -> FakeAlbumPage {
        let title = name(number)
        let tracks = (1...count)
            .map { index in
                track(
                    id: "track-\(number)-\(index)",
                    title: "\(title) Track \(index)",
                    position: "\(index)"
                )
            }
        return page(
            number: number,
            groups: [
                BridgeTrackGroup(
                    heading: nil,
                    tracks: tracks,
                    totalDuration: nil,
                    secondColumnStart: secondColumnStart(tracks)
                )
            ]
        )
    }

    private static func twelveDisc() -> FakeAlbumPage {
        let groups = discs.enumerated()
            .map { disc, count in
                let tracks = (1...count)
                    .map { index in
                        let position = index < 10 ? "0\(index)" : "\(index)"
                        return track(
                            id: "track-40-\(disc + 1)-\(index)",
                            title:
                                "\(twelveDiscAlbum) Track \(disc + 1)-\(position)",
                            position: "\(index)"
                        )
                    }
                return BridgeTrackGroup(
                    heading: .disc(disc: UInt32(disc + 1)),
                    tracks: tracks,
                    totalDuration: nil,
                    secondColumnStart: secondColumnStart(tracks)
                )
            }
        return page(number: 40, groups: groups)
    }

    private static func page(number: Int, groups: [BridgeTrackGroup])
        -> FakeAlbumPage
    {
        let cover = BridgeImageRef(
            id: "album-\(number)",
            version: "1",
            imageType: .cover
        )
        let album = makeBridgeAlbum(
            id: "album-\(number)",
            title: name(number),
            primaryReleaseId: "release-\(number)",
            cover: cover
        )
        let release = makeBridgeRelease(
            id: "release-\(number)",
            albumId: album.id,
            cover: cover
        )
        return FakeAlbumPage(
            album: album,
            release: release,
            trackGroups: groups
        )
    }

    private static func track(id: String, title: String, position: String)
        -> BridgeTrack
    {
        BridgeTrack(
            id: id,
            title: title,
            durationClock: .length(ms: 180_000),
            displayArtist: nil,
            positionText: position,
            rating: .stars(mine: nil)
        )
    }

    /// Where core starts a group's second column: after half its tracks,
    /// rounded up, when it has more than eight.
    private static func secondColumnStart(_ tracks: [BridgeTrack]) -> UInt32? {
        tracks.count > 8 ? UInt32((tracks.count + 1) / 2) : nil
    }
}
