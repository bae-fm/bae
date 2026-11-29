import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosAlbumHeader` with the preview's slot for its actions: with its
    /// cover, with none, and for an album only another device holds.
    static let iosAlbumHeaderScenes: [ShotScene] = [
        header("ios.component.album-header.default"),
        header("ios.component.album-header.unplayable", unplayable: true),
        header("ios.component.album-header.no-cover", cover: false),
    ]

    private static func header(
        _ id: String,
        cover: Bool = true,
        unplayable: Bool = false
    ) -> ShotScene {
        pictured(id) {
            IosAlbumHeader(
                title: "Low Tide Hours",
                artist: "Mara Quill",
                year: "1992",
                edition: "Harbor Records · HR-1042 · US",
                copy: "CD · 52 min",
                cover: cover ? picture("Low Tide Hours") : nil,
                unplayable: unplayable
            ) {
                PreviewSlot("Actions")
            }
        }
    }
}
