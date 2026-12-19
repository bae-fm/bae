import SwiftUI

@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPictureSections`, as a person's pictures sheet draws them over
    /// Juno Vale's page: her kept pictures and two sources' with a copy kept,
    /// while the sources are asked, when they cannot be reached, and after a
    /// picture from this iPhone was added.
    static let iosPictureSectionsScenes: [ShotScene] = [
        ShotScene(id: "ios.component.picture-sections.kept-and-two-sources") {
            pictures(.sources)
        },
        ShotScene(id: "ios.component.picture-sections.fetching") {
            pictures(.fetching)
        },
        ShotScene(id: "ios.component.picture-sections.offline") {
            pictures(.offline)
        },
        ShotScene(id: "ios.component.picture-sections.picture-added") {
            pictures(.sources, keptCount: 3, copied: nil)
        },
    ]
}
