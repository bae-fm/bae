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
    /// `MacPictureSections`, one shot for each row of its preview.
    public static let macPictureSectionsScenes: [ShotScene] = [
        pictureSections(
            "mac.component.picture-sections.source-picture-picked",
            .sources
        ),
        pictureSections(
            "mac.component.picture-sections.kept-picture-picked",
            .kept
        ),
        pictureSections(
            "mac.component.picture-sections.main-picture-picked",
            .main
        ),
        pictureSections(
            "mac.component.picture-sections.copy-already-kept",
            .copyAlreadyKept
        ),
        pictureSections("mac.component.picture-sections.fetching", .fetching),
        pictureSections(
            "mac.component.picture-sections.waiting-on-musicbrainz",
            .busy
        ),
        pictureSections("mac.component.picture-sections.offline", .offline),
        pictureSections("mac.component.picture-sections.picture-added", .added),
    ]

    /// Juno Vale's pictures sheet in the state `shot`, 1100 by 660 points
    /// as the preview draws it.
    private static func pictureSections(_ id: String, _ shot: PicturesShot)
        -> ShotScene
    {
        let person = "Juno Vale"
        let kept = PicturesShot.keptPictures(
            of: person,
            count: shot.keptCount,
            discogsCopy: shot.discogsCopy
        )
        let asked = AskedReads()
        let answers = UnansweredCount()
        let isReady: @MainActor () -> Bool = {
            asked.hasRows && answers.value == 0
        }
        // Each source picture spins until its bytes are drawn, so the sheet
        // is drawn once the only spinner left is the one that names the
        // sources still asked.
        let spinners = shot == .fetching || shot == .busy ? 1 : 0
        let isDrawn: @MainActor (NSView) -> Bool = { host in
            spinnerCount(under: host) == spinners
        }
        return component(
            id,
            width: 1100,
            height: 660,
            images: coverGalleryImages(),
            isReady: isReady,
            isDrawn: isDrawn
        ) {
            MacPictureSections(
                personId: person,
                personName: person,
                pick: shot.pick(among: kept),
                added: shot.added,
                onClose: {}
            )
            .frame(width: 1100, height: 660)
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
                    search: .searching(musicbrainzBusy: false),
                    bytes: { try PicturesShot.bytes(of: person, at: $0) }
                )
            )
            .environment(PersonWrites())
            .environment(UiStore())
        }
    }

    static func spinnerCount(under view: NSView) -> Int {
        view.subviews.reduce(view is NSProgressIndicator ? 1 : 0) {
            $0 + spinnerCount(under: $1)
        }
    }

    /// The menus of the person editor's sources, which the sheet never
    /// reads.
    static var emptySourceMenus: BridgePersonSourceMenus {
        let text = BridgeTextMenu(
            rows: [],
            unreachable: nil,
            musicbrainzBusy: false,
            discogsPage: nil
        )
        return .linked(
            menus: BridgeLinkedSourceMenus(
                name: text,
                bio: text,
                links: BridgeLinksMenu(
                    rows: [],
                    unreachable: nil,
                    musicbrainzBusy: false,
                    discogsPage: nil
                )
            )
        )
    }
}
