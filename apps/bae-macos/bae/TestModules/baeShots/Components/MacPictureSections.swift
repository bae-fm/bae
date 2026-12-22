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
    /// `MacPictureGallery`, one shot for each row of its preview.
    public static let macPictureGalleryScenes: [ShotScene] = [
        pictureGallery(
            "mac.component.picture-gallery.source-picture-picked",
            .sources
        ),
        pictureGallery(
            "mac.component.picture-gallery.kept-picture-picked",
            .kept
        ),
        pictureGallery(
            "mac.component.picture-gallery.main-picture-picked",
            .main
        ),
        pictureGallery(
            "mac.component.picture-gallery.copy-already-kept",
            .copyAlreadyKept
        ),
        pictureGallery("mac.component.picture-gallery.fetching", .fetching),
        pictureGallery("mac.component.picture-gallery.offline", .offline),
        pictureGallery("mac.component.picture-gallery.picture-added", .added),
    ]

    /// Juno Vale's pictures sheet in the state `shot`, 1100 by 660 points
    /// as the preview draws it.
    private static func pictureGallery(_ id: String, _ shot: PicturesShot)
        -> ShotScene
    {
        let person = "Juno Vale"
        let kept = PicturesShot.keptPictures(
            of: person,
            count: shot.keptCount
        )
        let asked = AskedReads()
        let answers = UnansweredCount()
        let isReady: @MainActor () -> Bool = {
            asked.hasRows && answers.value == 0
        }
        // Each source picture spins until its bytes are drawn, so the sheet
        // is drawn once the only spinner left is the one that names the
        // sources still asked.
        let spinners = shot == .fetching ? 1 : 0
        let isDrawn: @MainActor (NSView) -> Bool = { host in
            spinnerCount(under: host) == spinners
        }
        return component(
            id,
            width: 842,
            height: 660,
            images: coverGalleryImages(),
            isReady: isReady,
            isDrawn: isDrawn
        ) {
            MacPictureGallery(
                personId: person,
                personName: person,
                pick: shot.pick(among: kept),
                added: shot.added,
                onClose: {}
            )
            // The preview's row is 842 points wide, and the sheet runs past
            // its right edge.
            .frame(width: 1100, height: 660)
            .frame(width: 842, height: 660, alignment: .leading)
            .environment(
                PersonEditorReads.fixed(
                    editText: { _ in nil },
                    pictures: kept,
                    keptSources: shot.keptSources,
                    merge: (candidates: [], preview: nil),
                    answers: answers,
                    onPictures: { asked.mark() }
                )
            )
            .environment(
                PersonSources.fixed(
                    menus: emptySourceMenus,
                    pictures: shot.sections,
                    search: .searching,
                    bytes: { try PicturesShot.bytes(of: person, at: $0) }
                )
            )
            .environment(PersonWrites())
            .environment(UiStore())
        }
    }

    private static func spinnerCount(under view: NSView) -> Int {
        view.subviews.reduce(view is NSProgressIndicator ? 1 : 0) {
            $0 + spinnerCount(under: $1)
        }
    }

    /// The menus of the person editor's sources, which the sheet never
    /// reads.
    private static var emptySourceMenus: BridgePersonSourceMenus {
        let text = BridgeTextMenu(rows: [], unreachable: nil)
        return BridgePersonSourceMenus(
            name: text,
            bio: text,
            links: BridgeLinksMenu(rows: [], unreachable: nil)
        )
    }
}
