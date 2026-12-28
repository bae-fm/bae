import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// `MacTitleBar` over the library, 1100pt wide as the main window's
    /// preview draws it.
    public static let macTitleBarScenes: [ShotScene] = [
        titleBar("mac.component.title-bar.library", section: .library),
        titleBar("mac.component.title-bar.import", section: .importing),
        titleBar(
            "mac.component.title-bar.moving",
            section: .library,
            activity: movingActivity
        ),
        titleBar(
            "mac.component.title-bar.attention",
            section: .library,
            activity: attentionActivity
        ),
        titleBar(
            "mac.component.title-bar.paused",
            section: .library,
            activity: pausedActivity
        ),
        titleBar(
            "mac.component.title-bar.searching",
            section: .library,
            search: "harbor"
        ),
        titleBar(
            "mac.component.title-bar.picture",
            section: .library,
            picture: true
        ),
    ]

    /// A store whose main window shows `section`.
    @MainActor
    static func storeShowing(_ section: MainSection) -> UiStore {
        let store = UiStore()
        store.activeSection = section
        return store
    }

    private static func titleBar(
        _ id: String,
        section: MainSection,
        activity: ActivityShot? = nil,
        search: String = "",
        picture: Bool = false
    ) -> ShotScene {
        // A bar holding typed words has the keyboard in its search field, as
        // the board draws it.
        let focus = SearchFocus()
        let drawn: @MainActor (NSView) -> Bool = { host in
            guard !search.isEmpty else { return true }
            focus.requests.send()
            return focus.fieldHasKeyboard(in: host)
        }
        return component(
            id,
            width: 1_100,
            height: 56,
            images: picture ? anaPictureStore : nil,
            isDrawn: drawn
        ) {
            let uiStore = storeShowing(section)
            let backing = boardLibraryBacking(uiStore: uiStore)
            let measurements = TitleBarMeasurements()
            MacTitleBar(
                search: TitleBarSearch(text: search),
                measurements: measurements
            )
            .environment(focus.requests)
            .environment(uiStore)
            .environment(backing.projectionStore())
            .environment(
                activityStore(activity, bars: [.uploads: 0.49])
            )
            .environment(SubsonicStore())
            .environment(SettingsNavigation())
            // Ana, whose picture ends the bar.
            .environment(
                MembershipStore.stub(
                    people: members(withPicture: picture),
                    selfIsAdmin: true
                )
            )
            .environment(PreviewData.syncStatus(hasCloudHome: true))
        }
    }
}
