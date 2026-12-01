import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosArtistOtherNames` with two names.
    static let iosArtistOtherNamesScenes: [ShotScene] = [
        component("ios.component.artist-other-names.default") {
            IosArtistOtherNames(["Cold Assassins", "The Cold Assassins Band"])
        }
    ]
}
