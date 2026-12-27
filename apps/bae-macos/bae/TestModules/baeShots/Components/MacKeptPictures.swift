import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import LibraryBrowse
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacKeptPictures`, one shot for each row of its preview.
    public static let macKeptPicturesScenes: [ShotScene] = [
        keptPictures("mac.component.kept-pictures.one-picture", count: 1),
        keptPictures("mac.component.kept-pictures.two-pictures", count: 2),
        keptPictures(
            "mac.component.kept-pictures.second-is-main",
            count: 2,
            main: 2
        ),
    ]

    /// Juno Vale's `count` kept pictures, the one at `main` the main one.
    private static func keptPictures(
        _ id: String,
        count: Int,
        main: Int = 1
    ) -> ShotScene {
        component(id, width: 842, height: 90, images: coverStore()) {
            MacKeptPictures(
                personId: "Juno Vale",
                pictures: (1...count)
                    .map { index in
                        BridgePersonPicture(
                            pictureId: String(index),
                            image: BoardArtwork.keptPicture(
                                of: "Juno Vale",
                                index: index
                            ),
                            isMain: index == main,
                            originUrl: nil,
                            discogsPage: nil
                        )
                    },
                onBrowse: {}
            )
            .environment(PersonWrites())
            .environment(UiStore())
        }
    }
}
