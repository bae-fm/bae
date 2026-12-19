import BaeKit

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    static let iosPlaylistHeaderScenes: [ShotScene] = [
        playlistHeader("ios.component.playlist-header.default", sharing: nil),
        playlistHeader("ios.component.playlist-header.everyone", sharing: .household),
        playlistHeader("ios.component.playlist-header.only-me", sharing: .private),
    ]

    private static func playlistHeader(_ id: String, sharing: BridgeSharing?) -> ShotScene {
        pictured(id) {
            let summary = BoardPlaylists.lateNightHead.summary
            IosPlaylistHeader(
                name: summary.card.name,
                cover: summary.card.cover,
                owner: summary.owner,
                play: {}
            ) {
                IosPlaylistFacts(line: "12 tracks · 57 min", sharing: sharing)
            }
        }
    }
}
