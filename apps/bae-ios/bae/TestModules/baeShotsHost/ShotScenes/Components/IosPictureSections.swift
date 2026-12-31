import SwiftUI

@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPictureSections`, as a person's pictures sheet draws them for
    /// Juno Vale: her kept pictures and Wikimedia Commons' with a copy kept, while
    /// the sources are asked, while a busy MusicBrainz keeps them asked, when
    /// they cannot be reached, and after a picture from this iPhone was added.
    static let iosPictureSectionsScenes: [ShotScene] = [
        ShotScene(id: "ios.component.picture-sections.kept-and-a-source", frame: .component) {
            pictureSections(.sources)
        },
        ShotScene(id: "ios.component.picture-sections.fetching", frame: .component) {
            pictureSections(.fetching)
        },
        ShotScene(
            id: "ios.component.picture-sections.waiting-on-musicbrainz",
            frame: .component
        ) {
            pictureSections(.busy)
        },
        ShotScene(id: "ios.component.picture-sections.offline", frame: .component) {
            pictureSections(.offline)
        },
        ShotScene(id: "ios.component.picture-sections.picture-added", frame: .component) {
            pictureSections(.sources, keptCount: 3, copied: nil)
        },
    ]
}
