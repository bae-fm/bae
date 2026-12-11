import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosAlbumTile`: with its cover, with none, and dimmed for an album
    /// only another device holds.
    static let iosAlbumTileScenes: [ShotScene] = [
        tile("ios.component.album-tile.default"),
        tile("ios.component.album-tile.no-cover", cover: false),
        tile("ios.component.album-tile.unplayable", unplayable: true),
    ]

    private static func tile(
        _ id: String,
        cover: Bool = true,
        unplayable: Bool = false
    ) -> ShotScene {
        pictured(id) {
            IosAlbumTile(
                title: "Low Tide Hours",
                line: "Mara Quill",
                cover: cover ? picture("Low Tide Hours") : nil,
                unplayable: unplayable
            ) {}
        }
    }
}
