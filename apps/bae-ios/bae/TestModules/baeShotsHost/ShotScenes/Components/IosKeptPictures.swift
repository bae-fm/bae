import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosKeptPictures`: a person's two kept pictures with the first the
    /// main one, and with the second.
    static var iosKeptPicturesScenes: [ShotScene] {
        [
            pictured("ios.component.kept-pictures.two-pictures") {
                keptPictures(main: 1)
            },
            pictured("ios.component.kept-pictures.second-is-main") {
                keptPictures(main: 2)
            },
        ]
    }

    private static func keptPictures(main: Int) -> some View {
        IosKeptPictures(
            pictures: (1...2)
                .map { number in
                    BridgePersonPicture(
                        pictureId: String(number),
                        image: BoardArtwork.keptPicture(of: "Juno Vale", index: number),
                        isMain: number == main,
                        originUrl: nil,
                        discogsPage: nil
                    )
                },
            browse: {},
            add: { IosButton(Text("Add picture…"), kind: .tinted) {} }
        )
    }
}
