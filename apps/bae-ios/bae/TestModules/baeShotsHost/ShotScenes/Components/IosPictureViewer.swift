import SwiftUI

@testable import IosLibrary
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPictureViewer`, as a person's pictures sheet opens a picture over
    /// Juno Vale's page: one of Discogs', one of Wikimedia Commons', one
    /// kept from Discogs, the main one, and a source's picture the library
    /// already keeps.
    static let iosPictureViewerScenes: [ShotScene] = [
        ShotScene(id: "ios.component.picture-viewer.source-picture") {
            pictures(.sources, viewed: discogsViewed(1))
        },
        ShotScene(id: "ios.component.picture-viewer.commons-picture") {
            pictures(
                .sources,
                viewed: .source(.commons, url: address(.commons, 1), discogsPage: nil)
            )
        },
        ShotScene(id: "ios.component.picture-viewer.kept-picture") {
            pictures(.sources, viewed: .kept(pictureId: "2"), discogsCopy: "2")
        },
        ShotScene(id: "ios.component.picture-viewer.main-picture") {
            pictures(.sources, viewed: .kept(pictureId: "1"))
        },
        ShotScene(id: "ios.component.picture-viewer.copy-already-kept") {
            pictures(.sources, viewed: discogsViewed(3))
        },
    ]
}
