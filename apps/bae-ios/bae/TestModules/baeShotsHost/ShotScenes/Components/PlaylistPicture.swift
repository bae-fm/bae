import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `PlaylistPicture`: four releases' covers, fewer than four, and none.
    static var playlistPictureScenes: [ShotScene] {
        [
            pictured("ios.component.playlist-picture.four-releases") {
                playlistPicture(
                    .grid(
                        covers: ["Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"]
                            .map { BoardArtwork.ref($0) }
                    )
                )
            },
            pictured("ios.component.playlist-picture.fewer-than-four") {
                playlistPicture(.single(cover: BoardArtwork.ref("Low Tide Hours")))
            },
            pictured("ios.component.playlist-picture.empty") {
                playlistPicture(.single(cover: nil))
            },
        ]
    }

    private static func playlistPicture(_ cover: BridgePlaylistCover) -> some View {
        PlaylistPicture(cover).frame(width: 120, height: 120)
    }
}
