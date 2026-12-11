import BaeKit
import BaeKitServices
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Appearance pane over the Settings window
    /// (`mac.settings.appearance`): System theme, Midnight tone, the Pink
    /// accent named before its swatches, and Detail at Less.
    static let settingsAppearanceScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.appearance",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            guard
                let defaults = UserDefaults(
                    suiteName: "fm.bae.shots.settings-appearance"
                )
            else {
                preconditionFailure("a named defaults suite always opens")
            }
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
                    tab: .appearance,
                    page: AppearanceSettingsTab()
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
    ]
}
