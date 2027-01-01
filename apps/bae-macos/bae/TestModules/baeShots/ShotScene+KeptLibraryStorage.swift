import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Storage Manager over a library that one of the person's computers
    /// keeps (`mac.storage.window.kept-*`, `mac.storage.release-menu.kept-*`):
    /// on that computer, and on a Mac that uses Ana's.
    static let keptLibraryStorageScenes: [ShotScene] = [
        ShotScene(
            id: "mac.storage.window.kept-here",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            keptHereStorageStage()
        },
        ShotScene(
            id: "mac.storage.window.kept-on",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            keptOnStorageStage()
        },
        ShotScene(
            id: "mac.storage.window.original-missing",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            keptHereStorageStage(selected: "rel-row-5")
        },
        ShotScene(
            id: "mac.storage.release-menu.kept-here",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            keptHereStorageStage(menu: true)
        },
        ShotScene(
            id: "mac.storage.release-menu.kept-on",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            keptOnStorageStage(menu: true)
        },
    ]

    /// The Mac that keeps the library, which queues no transfer, with the
    /// release `selected` in the inspector, or the menu of its first release
    /// open when `menu`.
    private static func keptHereStorageStage(
        selected: String? = nil,
        menu: Bool = false
    ) -> ShotStage {
        storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            selected: menu ? "rel-row-1" : selected,
            inspector: menu || selected != nil,
            rows: keptHereRows,
            inspectors: [
                "rel-row-1": blueRoomInspector,
                "rel-row-5": missingGlassHarbor,
            ],
            contextMenu: menu ? firstReleaseMenu : nil,
            storage: .ownComputer(computer: nil),
            queues: PreviewData.PreviewStorageQueues(
                uploads: nil,
                downloads: nil,
                outputs: nil
            )
        )
    }

    /// A Mac that uses the library on Ana's Mac, with the menu of its first
    /// release open when `menu`.
    private static func keptOnStorageStage(menu: Bool = false) -> ShotStage {
        storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            selected: menu ? "rel-row-1" : nil,
            inspector: menu,
            rows: keptOnRows,
            inspectors: ["rel-row-1": blueRoomInspector],
            contextMenu: menu ? firstReleaseMenu : nil,
            storage: .ownComputer(computer: "Ana’s Mac")
        )
    }

    private static var firstReleaseMenu: StorageContextMenu {
        StorageContextMenu(row: 0, origin: CGPoint(x: 300, y: 90))
    }

    /// The boards' releases on the Mac that keeps them: one that Ben's MacBook
    /// has not sent yet, and one each whose original is missing or changed.
    private static let keptHereRows = boardStorageRows.map { row in
        var row = row
        row.cancelOnly = false
        row.status =
            switch row.id {
            case "rel-row-4": onlyOnBensMacBook
            case "rel-row-5":
                .onThisComputer(unavailable: missingHarborLights)
            case "rel-row-10":
                .onThisComputer(
                    unavailable: BridgeUnavailableOriginals(
                        problem: .changed,
                        fileName: "01 Paper Lanterns.flac",
                        files: 1
                    )
                )
            default: .onThisComputer(unavailable: nil)
            }
        return row
    }

    private static let missingHarborLights = BridgeUnavailableOriginals(
        problem: .missing,
        fileName: "01 Harbor Lights.flac",
        files: 1
    )

    /// Glass Harbor's inspector, whose first original is missing.
    private static var missingGlassHarbor: BridgeStorageInspector {
        BridgeStorageInspector(
            releaseId: "rel-row-5",
            transfers: [],
            waitingFile: nil,
            unavailable: missingHarborLights,
            hasFiles: true,
            files: [
                inspectorFile(
                    missingHarborLights.fileName,
                    34_100_000,
                    problem: .unavailable(problem: .missing)
                ),
                inspectorFile("02 The Long Way Home.flac", 38_900_000),
                inspectorFile("03 Second Floor.flac", 28_200_000),
                inspectorFile("04 Low Tide Hours.flac", 37_600_000),
                inspectorFile("05 Salt Glass.flac", 71_400_000),
                inspectorFile("06 Harbor Wall.flac", 68_300_000),
                inspectorFile("07 Breakwater.flac", 76_300_000),
                inspectorFile("cover.jpg", 1_200_000),
                inspectorFile("Glass Harbor.cue", 2_000),
            ]
        )
    }

    /// The boards' releases on a Mac that uses the library on Ana's, one of
    /// them on Ben's MacBook alone.
    private static let keptOnRows = boardStorageRows.map { row in
        var row = row
        if row.id == "rel-row-1" { row.release.storageActions = [.pin] }
        if row.id == "rel-row-9" { row.status = onlyOnBensMacBook }
        return row
    }

    private static let onlyOnBensMacBook = BridgeStorageRowStatus.onOtherDevice(
        device: .active(name: "Ben’s MacBook")
    )
}
