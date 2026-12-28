import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import PictureGallery
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPictureViewer`, one shot for each row of its preview.
    public static let macPictureViewerScenes: [ShotScene] = [
        pictureViewer("mac.component.picture-viewer.source-picture", .sources),
        pictureViewer("mac.component.picture-viewer.commons-picture", .commons),
        pictureViewer("mac.component.picture-viewer.kept-picture", .kept),
        pictureViewer("mac.component.picture-viewer.main-picture", .main),
        pictureViewer(
            "mac.component.picture-viewer.copy-already-kept",
            .copyAlreadyKept
        ),
    ]

    /// Juno Vale's picked picture in the state `shot`, in the sheet's height
    /// of 660 points as the preview draws it.
    private static func pictureViewer(_ id: String, _ shot: PicturesShot)
        -> ShotScene
    {
        let person = "Juno Vale"
        let kept = PicturesShot.keptPictures(
            of: person,
            count: shot.keptCount,
            discogsCopy: shot.discogsCopy
        )
        let answers = UnansweredCount()
        let isReady: @MainActor () -> Bool = { answers.value == 0 }
        // The source picture spins until its bytes are drawn.
        let isDrawn: @MainActor (NSView) -> Bool = { host in
            spinnerCount(under: host) == 0
        }
        return component(
            id,
            width: 449,
            height: 660,
            images: coverGalleryImages(),
            isReady: isReady,
            isDrawn: isDrawn
        ) {
            MacPictureViewer(
                personId: person,
                personName: person,
                pick: .constant(shot.pick(among: kept))
            )
            .frame(height: 660)
            .environment(
                PersonEditorReads.fixed(
                    editText: { _ in nil },
                    pictures: kept,
                    keptSources: shot.keptSources,
                    merge: (candidates: [], preview: nil),
                    answers: answers
                )
            )
            .environment(
                PersonSources.fixed(
                    menus: emptySourceMenus,
                    pictures: shot.sections,
                    search: .searching(musicbrainzBusy: false),
                    bytes: { try PicturesShot.bytes(of: person, at: $0) }
                )
            )
            .environment(PersonWrites())
            .environment(UiStore())
        }
    }
}
