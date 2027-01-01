import BaeKit
import BaeKitServices
import ScratchDefaults
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Appearance pane over the Settings window
    /// (`mac.settings.appearance`): System theme, Midnight tone, the Pink
    /// accent named before its swatches, and Detail at Less. The same pane
    /// with the sidebar's Library status Offline
    /// (`mac.settings.window.library-offline`) and in danger
    /// (`mac.settings.window.sync-problem`). Then the About pane
    /// (`mac.settings.about`).
    static let settingsAppearanceScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.appearance",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            appearancePane()
        },
        ShotScene(
            id: "mac.settings.window.library-offline",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            appearancePane(
                shown: BridgeSyncShown(
                    status: BridgeMessage(key: "core.sync.offline", args: []),
                    shortStatus: BridgeMessage(
                        key: "core.sync.offline",
                        args: []
                    ),
                    tone: .warning,
                    cause: nil,
                    fix: nil,
                    lastSynced: nil
                )
            )
        },
        ShotScene(
            id: "mac.settings.window.sync-problem",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            appearancePane(shown: .fixtureStorageFull)
        },
        ShotScene(
            id: "mac.settings.about",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                SettingsWindowShot(
                    on: .about,
                    page: MacSettingsAbout(
                        canCheckForUpdates: true,
                        onCheckForUpdates: {},
                        build: BuildStamp(version: "0.0-dev", commit: nil)
                    )
                )
            )
        },
    ]

    /// The Settings window on the Appearance pane, its sync as `shown`
    /// says.
    @MainActor
    private static func appearancePane(
        shown: BridgeSyncShown = .fixtureSynced
    ) -> ShotStage {
        let defaults = ScratchDefaults()
        defaults.set(
            SurfaceTone.midnight.rawValue,
            forKey: "appearance.tone"
        )
        defaults.set(
            AccentChoice.pink.rawValue,
            forKey: "appearance.accent"
        )
        defaults.set(
            AppearanceMode.system.rawValue,
            forKey: "appearance.mode"
        )
        return ShotStage(
            SettingsWindowShot(
                on: .appearance,
                shown: shown,
                page: MacSettingsAppearance()
                    .defaultAppStorage(defaults)
                    .environment(
                        PreviewData.makeConfigStore(
                            libraryFullWidth: false,
                            albumHeadDetail: .less
                        )
                    )
                    .environment(Library())
                    .environment(UiStore())
            )
        )
    }
}
