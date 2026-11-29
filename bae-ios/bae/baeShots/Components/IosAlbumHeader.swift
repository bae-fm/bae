import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosAlbumHeader` with the preview's slot for its actions: with its
    /// cover; with four stars, a heart, and a library that rates no albums;
    /// for an album only another device holds; and with no cover.
    static let iosAlbumHeaderScenes: [ShotScene] = [
        header("ios.component.album-header.default"),
        header("ios.component.album-header.rating", rating: .stars(mine: .four, raters: nil)),
        header(
            "ios.component.album-header.heart",
            rating: .heart(hearted: true, hearters: nil)
        ),
        header("ios.component.album-header.no-rating-system", rating: .hidden),
        pictured("ios.component.album-header.unplayable") {
            IosAlbumHeader(
                title: "Low Tide Hours",
                artist: "Mara Quill",
                year: "1992",
                edition: "Harbor Records · HR-1042 · US",
                copy: "CD · 52 min",
                rating: .stars(mine: nil, raters: nil),
                cover: picture("Low Tide Hours"),
                unplayable: {}
            ) {
                EmptyView()
            }
        },
        header("ios.component.album-header.no-cover", cover: false),
    ]

    private static func header(
        _ id: String,
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        cover: Bool = true
    ) -> ShotScene {
        pictured(id) {
            IosAlbumHeader(
                title: "Low Tide Hours",
                artist: "Mara Quill",
                year: "1992",
                edition: "Harbor Records · HR-1042 · US",
                copy: "CD · 52 min",
                rating: rating,
                cover: cover ? picture("Low Tide Hours") : nil
            ) {
                PreviewSlot("Actions")
            }
        }
    }
}
