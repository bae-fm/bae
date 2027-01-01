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
    /// menu of its first release open when `menu`.
    private static func keptHereStorageStage(menu: Bool = false) -> ShotStage {
        storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            selected: menu ? "rel-row-1" : nil,
            inspector: menu,
            rows: keptHereRows,
            inspectors: ["rel-row-1": blueRoomInspector],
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
                .onThisComputer(
                    unavailable: BridgeUnavailableOriginals(
                        problem: .missing,
                        fileName: "01 Harbor Lights.flac",
                        files: 1
                    )
                )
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
