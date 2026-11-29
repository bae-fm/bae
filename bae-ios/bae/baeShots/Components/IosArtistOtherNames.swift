import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosArtistOtherNames` with two names.
    static let iosArtistOtherNamesScenes: [ShotScene] = [
        component("ios.component.artist-other-names.default") {
            IosArtistOtherNames(["Slow Orchards", "The Slow Orchards Band"])
        }
    ]
}
