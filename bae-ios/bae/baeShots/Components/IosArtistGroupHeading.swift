import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosArtistGroupHeading`, with the artist's picture and without.
    static let iosArtistGroupHeadingScenes: [ShotScene] = [
        heading("ios.component.artist-group-heading.default", picture: true),
        heading("ios.component.artist-group-heading.no-picture", picture: false),
    ]

    private static func heading(_ id: String, picture hasPicture: Bool) -> ShotScene {
        pictured(id) {
            IosArtistGroupHeading(
                name: "Mara Quill",
                count: "3 albums",
                picture: hasPicture ? picture("Mara Quill") : nil
            ) {}
        }
    }
}
