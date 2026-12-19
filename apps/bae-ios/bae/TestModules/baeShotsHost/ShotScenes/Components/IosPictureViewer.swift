import SwiftUI

@testable import IosLibrary
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPictureViewer`, as a person's pictures sheet opens a picture over
    /// Juno Vale's page: one of a source's, a kept one, the main one, and a
    /// source's picture the library already keeps.
    static let iosPictureViewerScenes: [ShotScene] = [
        ShotScene(id: "ios.component.picture-viewer.source-picture") {
            pictures(.sources, viewed: .source(.discogs, url: address(.discogs, 1)))
        },
        ShotScene(id: "ios.component.picture-viewer.kept-picture") {
            pictures(.sources, viewed: .kept(pictureId: "2"))
        },
        ShotScene(id: "ios.component.picture-viewer.main-picture") {
            pictures(.sources, viewed: .kept(pictureId: "1"))
        },
        ShotScene(id: "ios.component.picture-viewer.copy-already-kept") {
            pictures(.sources, viewed: .source(.discogs, url: address(.discogs, 3)))
        },
    ]
}
