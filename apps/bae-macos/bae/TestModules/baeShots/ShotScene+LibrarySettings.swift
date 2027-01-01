import BaeKit
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// The Settings window on the Library pane as the boards draw it: for an
    /// admin (`mac.settings.library`), whose Ratings rows are pop-ups, and for
    /// a member (`mac.settings.library.member`), whose Ratings rows are plain
    /// values. A library with no storage, whose creator is its admin, draws
    /// its Sync row with Set up sync… above its Ratings
    /// (`mac.settings.library.not-synced`). Renaming the library shows the
    /// Rename library sheet over the pane (`mac.settings.library.rename`), then
    /// the new name (`mac.settings.library.renamed`), and the change this Mac
    /// asked for while it waits to sync or once it is done. The pane's Sync row
    /// and the sidebar state a problem (`mac.settings.library.sync-problem`).
    static var librarySettingsScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.settings.library",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        page: libraryPane(libraryFixture(admin: true))
                    )
                )
            },
            ShotScene(
                id: "mac.settings.library.member",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        page: libraryPane(libraryFixture(admin: false))
                    )
                )
            },
            ShotScene(
                id: "mac.settings.library.not-synced",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        shown: .fixtureNotSynced,
                        page: libraryPane(
                            MacSettingsLibraryPreviewFixture(
                                storage: nil,
                                libraryName: "Home music",
                                ratingSystems: BridgeRatingSystems(
                                    albums: .stars,
                                    tracks: .heart,
                                    canChange: true
                                )
                            )
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.settings.library.rename",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.attachedSheet(
                        MacSettingsLibraryRename(
                            state: RenameLibrarySheetState(
                                id: "home",
                                newName: "Our music"
                            ),
                            isPresented: { true },
                            onCancel: {},
                            onCommit: { _ in }
                        ),
                        over: SettingsWindowShot(
                            page: libraryPane(libraryFixture(admin: true))
                        )
                    )
                )
                .awaitingSheet()
            },
            ShotScene(
                id: "mac.settings.library.renamed",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        page: libraryPane(
                            libraryFixture(admin: true, name: "Our music")
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.settings.library.rename-waiting",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        page: libraryPane(
                            libraryFixture(
                                admin: true,
                                changes: [renameChange(state: .waiting)]
                            )
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.settings.library.rename-done",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        page: libraryPane(
                            libraryFixture(
                                admin: true,
                                name: "Our music",
                                changes: [renameChange(state: .done)]
                            )
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.settings.library.sync-problem",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        shown: .fixtureStorageFull,
                        page: libraryPane(libraryFixture(admin: true))
                    )
                )
            },
        ]
    }

    @MainActor
    private static func libraryFixture(
        admin: Bool,
        name: String = "Home music",
        changes: [BridgeAdminChange] = []
    ) -> MacSettingsLibraryPreviewFixture {
        MacSettingsLibraryPreviewFixture(
            storage: PreviewData.previewDropboxStorage,
            selfIsAdmin: admin,
            libraryName: name,
            ratingSystems: BridgeRatingSystems(
                albums: .stars,
                tracks: .heart,
                canChange: admin
            ),
            changes: changes
        )
    }

    /// The change that renames the library to "Our music", as it stands.
    private static func renameChange(state: BridgeAdminChangeState)
        -> BridgeAdminChange
    {
        BridgeAdminChange(
            operation: 1,
            change: .renameLibrary(name: "Our music"),
            state: state
        )
    }
}

extension BridgeSyncShown {
    /// A library whose storage is full.
    static let fixtureStorageFull = BridgeSyncShown(
        status: BridgeMessage(key: "core.sync.status.storage_full", args: []),
        shortStatus: BridgeMessage(
            key: "core.sync.status.storage_full",
            args: []
        ),
        tone: .danger,
        cause: nil,
        fix: nil,
        lastSynced: nil
    )
}
