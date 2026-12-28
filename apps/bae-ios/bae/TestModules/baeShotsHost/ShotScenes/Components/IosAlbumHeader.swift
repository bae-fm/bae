import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosAlbumHeader` with the preview's slot for its actions: with its
    /// cover; with four stars, a heart, and a library that rates no albums;
    /// for an album only another device holds; for an album the library lacks;
    /// with no cover; with two releases; and with long words.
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
                rating: .stars(mine: nil, raters: nil),
                cover: picture("Low Tide Hours"),
                onCover: {},
                unplayable: {}
            ) {
                EmptyView()
            }
        },
        pictured("ios.component.album-header.not-in-library") {
            IosAlbumHeader(
                notInLibraryTitle: "Low Tide Hours",
                artist: "Mara Quill",
                year: "1992",
                cover: picture("Low Tide Hours"),
                onViewInLibrary: nil
            )
        },
        header("ios.component.album-header.no-cover", cover: false),
        header(
            "ios.component.album-header.two-releases",
            releases: releases(["CD", "LP · 2014 reissue"])
        ),
        header(
            "ios.component.album-header.long-words",
            title: "Low Tide Hours and Other Songs from the Harbor",
            artist: "Mara Quill and the Saltmarsh Brass Ensemble",
            releases: releases(["LP · 2014 reissue", "CD"])
        ),
    ]

    private static func header(
        _ id: String,
        title: String = "Low Tide Hours",
        artist: String = "Mara Quill",
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        releases: IosReleasePicker? = nil,
        cover: Bool = true
    ) -> ShotScene {
        pictured(id) {
            IosAlbumHeader(
                title: title,
                artist: artist,
                year: "1992",
                rating: rating,
                cover: cover ? picture("Low Tide Hours") : nil,
                releases: releases,
                onCover: cover ? { @MainActor in } : nil
            ) {
                PreviewSlot("Actions")
            }
        }
    }

    private static func releases(_ names: [String]) -> IosReleasePicker {
        IosReleasePicker(names: names, shown: 0, pick: { _ in })
    }
}
