import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSettingsSidebar`, one shot for each row of its preview.
    public static let macSettingsSidebarScenes: [ShotScene] = [
        sidebar(
            "mac.component.settings-sidebar.open-pane",
            on: .library,
            shown: .fixtureSynced
        ),
        sidebar(
            "mac.component.settings-sidebar.with-a-status",
            on: .library,
            shown: .fixtureOffline
        ),
        sidebar(
            "mac.component.settings-sidebar.status-on-another-pane",
            on: .appearance,
            shown: .fixtureOffline
        ),
        sidebar(
            "mac.component.settings-sidebar.status-tone-danger",
            on: .library,
            shown: BridgeSyncShown(
                status: BridgeMessage(key: "core.sync.offline", args: []),
                shortStatus: BridgeMessage(key: "core.sync.offline", args: []),
                tone: .danger,
                cause: nil,
                fix: nil,
                lastSynced: ShotClock.moment(secondsAgo: 2 * 3_600)
            )
        ),
    ]

    private static func sidebar(
        _ id: String,
        on page: SettingsPage,
        shown: BridgeSyncShown
    ) -> ShotScene {
        component(id, width: 220, height: 400) {
            SettingsSidebarShot(on: page, shown: shown)
        }
    }
}

/// The Settings window's sidebar on `page`, with the sync state its Library
/// row's chip reads.
private struct SettingsSidebarShot: View {
    let shown: BridgeSyncShown

    @State
    private var navigation = SettingsNavigation()

    init(on page: SettingsPage, shown: BridgeSyncShown) {
        self.shown = shown
        let navigation = SettingsNavigation()
        navigation.selectedPage = page
        _navigation = State(initialValue: navigation)
    }

    var body: some View {
        MacSettingsSidebar(navigation: navigation)
            .environment(DownloadStore())
            .environment(OutboxStore(uploadsPaused: false))
            .environment(SubsonicStore())
            .environment(
                SyncStatusStore(
                    snapshot: BridgeSyncStatusSnapshot(
                        shown: shown,
                        setupRunning: false,
                        cloudHome: .recorded(
                            location: PreviewData.previewDropboxStorage
                        ),
                        undoneSetup: nil
                    )
                )
            )
            .windowBackground()
    }
}
