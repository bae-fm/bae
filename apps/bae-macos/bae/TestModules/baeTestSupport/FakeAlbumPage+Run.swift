import BaeKit
import FakeCore
import Foundation

@testable import Fixtures
@testable import MacServices

extension FakeAlbumPage {
    /// The title of the run library's album of twelve discs and 147 tracks,
    /// which is the library's oldest and so the last card of the grid.
    static let twelveDiscAlbum = "Album 40"

    /// The library that the Mac window tests run on: albums 01 to 39 of eight
    /// tracks and album 00 of sixty, each of one artist, albums 41 to 49 of four tracks, and the
    /// twelve-disc album, "Album 40", as the oldest. The grid lists the newest
    /// first, so the album of twelve discs is its last card. Each album has
    /// one release with a cover.
    static func runLibrary() -> [FakeAlbumPage] {
        let counts =
            (0..<40).reversed().map { (number: $0, tracks: $0 == 0 ? 60 : 8) }
            + (41..<50).reversed().map { (number: $0, tracks: 4) }
        return counts.map {
            album(number: $0.number, tracks: $0.tracks)
        } + [twelveDisc()]
    }

    /// The one picture that every cover read of the run library answers with,
    /// a black square.
    static var runCover: Data {
        do { return try PngFixture.bytes(width: 64, height: 64) }
        catch {
            preconditionFailure("the cover picture was not made: \(error)")
        }
    }

    private static func name(_ number: Int) -> String {
        number < 10 ? "Album 0\(number)" : "Album \(number)"
    }

    static func album(
        number: Int,
        tracks count: Int,
        hasCover: Bool = true,
        artist: String = "Artist Name"
    ) -> FakeAlbumPage {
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
                    secondColumnStart: PreviewData.secondColumnStart(tracks)
                )
            ],
            hasCover: hasCover,
            artist: artist
        )
    }

    private static func twelveDisc() -> FakeAlbumPage {
        let groups = twelveDiscTrackCounts.enumerated()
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
                    secondColumnStart: PreviewData.secondColumnStart(tracks)
                )
            }
        return page(number: 40, groups: groups)
    }

    private static func page(
        number: Int,
        groups: [BridgeTrackGroup],
        hasCover: Bool = true,
        artist: String = "Artist Name"
    ) -> FakeAlbumPage {
        let cover =
            hasCover
            ? BridgeImageRef(
                id: "album-\(number)",
                version: "1",
                imageType: .cover
            )
            : nil
        let album = makeBridgeAlbum(
            id: "album-\(number)",
            title: name(number),
            artistNames: artist,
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

    static let runTrackDurationMs: UInt64 = 180_000

    /// The fixture track in the form used by search and playback.
    func listedTrack(
        _ track: BridgeTrack,
        durationMs: UInt64 = FakeAlbumPage.runTrackDurationMs
    ) -> BridgeListedTrack {
        BridgeListedTrack(
            trackId: track.id,
            display: BridgeTrackDisplay(
                title: track.title,
                artistLine: album.artistLine,
                albumId: album.id,
                releaseId: release.id,
                albumTitle: album.title,
                coverImage: release.cover
            ),
            durationClock: track.durationClock,
            durationMs: durationMs,
            rating: track.rating
        )
    }

    private static func track(id: String, title: String, position: String)
        -> BridgeTrack
    {
        BridgeTrack(
            id: id,
            title: title,
            durationClock: .length(ms: runTrackDurationMs),
            displayArtist: nil,
            positionText: position,
            rating: .stars(mine: nil),
            current: nil
        )
    }
}
