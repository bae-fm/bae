import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// Import settings with no Discogs key and automatic import off.
    static let importSettingsScene = ShotScene(
        id: "mac.settings.import",
        size: CGSize(width: 690, height: 600),
        frame: .window(title: "Settings", titleBar: .hidden)
    ) {
        ShotStage(
            SettingsWindowShot(
                tab: .importing,
                page: ImportSettingsTab()
                    .environment(
                        PreviewData.makeConfigStore(
                            libraryFullWidth: false,
                            discogsUsable: false,
                            discogs: .off,
                            storage: PreviewData.previewStorage
                        )
                    )
                    .environment(Discogs.stub())
                    .environment(Importer.stub())
                    .environment(UiStore())
            )
        )
    }

    /// Import settings with Discogs on, no key saved and automatic import off.
    static let importNoKeyScene = ShotScene(
        id: "mac.settings.import.no-key",
        size: CGSize(width: 690, height: 600),
        frame: .window(title: "Settings", titleBar: .hidden)
    ) {
        ShotStage(
            SettingsWindowShot(
                tab: .importing,
                page: ImportSettingsTab()
                    .environment(
                        PreviewData.makeConfigStore(
                            libraryFullWidth: false,
                            discogsUsable: false,
                            discogs: .on,
                            storage: PreviewData.previewStorage
                        )
                    )
                    .environment(Discogs.stub())
                    .environment(Importer.stub())
                    .environment(UiStore())
            )
        )
    }

    /// Import settings with Discogs on and its key saved, so no key field
    /// shows, and importing when identified on.
    static let importDiscogsConnectedScene = ShotScene(
        id: "mac.settings.import.discogs-connected",
        size: CGSize(width: 690, height: 600),
        frame: .window(title: "Settings", titleBar: .hidden)
    ) {
        ShotStage(
            SettingsWindowShot(
                tab: .importing,
                page: ImportSettingsTab()
                    .environment(
                        PreviewData.makeConfigStore(
                            libraryFullWidth: false,
                            importWhenIdentified: true,
                            storage: PreviewData.previewStorage
                        )
                    )
                    .environment(Discogs.stub())
                    .environment(Importer.stub())
                    .environment(UiStore())
            )
        )
    }

    /// Import settings while Discogs checks the key just saved: the check
    /// never answers.
    static let importSettingsCheckingKeyScene = ShotScene(
        id: "mac.settings.import.checking-key",
        size: CGSize(width: 690, height: 600),
        frame: .window(title: "Settings", titleBar: .hidden)
    ) {
        ShotStage(
            SettingsWindowShot(
                tab: .importing,
                page: ImportSettingsTab()
                    .environment(
                        PreviewData.makeConfigStore(
                            libraryFullWidth: false,
                            discogsUsable: false,
                            discogs: .on,
                            discogsTokenStatus: .unvalidated,
                            storage: PreviewData.previewStorage
                        )
                    )
                    .environment(
                        Discogs(
                            revalidateDiscogsToken: {
                                try await Task.sleep(for: .seconds(86_400))
                            },
                            getDiscogsToken: { "3f9c0d1e7a2b45c8" }
                        )
                    )
                    .environment(Importer.stub())
                    .environment(UiStore())
            )
        )
    }
}
