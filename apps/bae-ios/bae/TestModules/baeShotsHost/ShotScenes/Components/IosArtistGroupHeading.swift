import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosArtistGroupHeading`, with the artist's picture and without, and pinned.
    static let iosArtistGroupHeadingScenes: [ShotScene] = [
        heading("ios.component.artist-group-heading.default", picture: true),
        heading("ios.component.artist-group-heading.no-picture", picture: false),
        heading("ios.component.artist-group-heading.pinned", picture: true, pinned: true),
    ]

    private static func heading(_ id: String, picture hasPicture: Bool, pinned: Bool = false)
        -> ShotScene
    {
        pictured(id) {
            IosArtistGroupHeading(
                name: "Mara Quill",
                picture: hasPicture ? picture("Mara Quill") : nil,
                pinned: pinned
            ) {}
        }
    }
}
