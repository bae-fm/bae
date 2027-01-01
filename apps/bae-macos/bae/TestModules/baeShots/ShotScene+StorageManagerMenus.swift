import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

/// The menu a right click on row `row` of the storage table opens, its
/// lines read from the table once it is on screen.
@MainActor
@Observable
final class StorageContextMenu {
    @ObservationIgnored
    let row: Int
    /// The menu's top-left, from the window's.
    @ObservationIgnored
    let origin: CGPoint
    /// The line under the pointer, when it is over one.
    @ObservationIgnored
    let highlighted: Int?
    private(set) var entries: [MacMenuEntry]?

    init(row: Int, origin: CGPoint, highlighted: Int? = nil) {
        self.row = row
        self.origin = origin
        self.highlighted = highlighted
    }

    /// Reads the menu's lines from the table under `host`, and returns
    /// whether the menu already has them.
    func open(over host: NSView) -> Bool {
        if entries != nil { return true }
        var views = [host]
        while let view = views.popLast() {
            views.append(contentsOf: view.subviews)
            guard
                let table = view as? NSTableView,
                let coordinator = table.delegate as? MacTable.Coordinator,
                table.numberOfRows > row
            else { continue }
            entries = coordinator.rowMenu(forRow: row)?.entries
        }
        return false
    }
}

struct StorageContextMenuFace: View {
    let menu: StorageContextMenu

    var body: some View {
        if let entries = menu.entries {
            MacMenuInPlace({ entries }, highlighted: menu.highlighted)
        }
    }
}

extension ShotScene {
    /// The Storage Manager with a release's menu open
    /// (`mac.storage.release-menu*`).
    static let storageManagerMenuScenes: [ShotScene] = [
        ShotScene(
            id: "mac.storage.release-menu",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            releaseMenuStage()
        },
        ShotScene(
            id: "mac.storage.release-menu.move-failed",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            moveFailedMenuStage()
        },
    ]

    /// The first release's inspector, which no transfer moves.
    static var blueRoomInspector: BridgeStorageInspector {
        BridgeStorageInspector(
            releaseId: "rel-row-1",
            transfers: [],
            waitingFile: nil,
            hasFiles: true,
            files: [
                inspectorFile("01 Blue Room.flac", 34_100_000),
                inspectorFile("02 Window Seat.flac", 36_800_000),
                inspectorFile("03 Last Set.flac", 31_500_000),
                inspectorFile("04 Quarter Past.flac", 39_400_000),
                inspectorFile("05 Side Door.flac", 37_200_000),
                inspectorFile("06 Coat Check.flac", 40_100_000),
                inspectorFile("07 Slow Ferry.flac", 42_600_000),
                inspectorFile("08 Upstairs.flac", 35_800_000),
                inspectorFile("09 Two Lamps.flac", 38_300_000),
                inspectorFile("10 Closing Time.flac", 36_900_000),
                inspectorFile(
                    "11 Blue Room (Late Take).flac",
                    38_100_000
                ),
                inspectorFile("cover.jpg", 1_200_000),
            ]
        )
    }

    /// The menu of the first release, in the cloud, with Move to This Mac
    /// under the pointer.
    private static func releaseMenuStage() -> ShotStage {
        let rows = boardStorageRows.map { row in
            var row = row
            if row.id == "rel-row-1" {
                row.release.storageActions = [.pin, .moveToThisDevice]
            }
            return row
        }
        return storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            selected: "rel-row-1",
            inspector: true,
            rows: rows,
            inspectors: [
                "rel-row-1": blueRoomInspector
            ],
            contextMenu: StorageContextMenu(
                row: 0,
                origin: CGPoint(x: 300, y: 90),
                highlighted: 3
            )
        )
    }

    /// Northbound's inspector, over the move that failed because its first
    /// file's original changed.
    private static var failedNorthbound: BridgeStorageInspector {
        let changed = "01 Northbound.flac"
        return BridgeStorageInspector(
            releaseId: "rel-row-9",
            transfers: [
                .moveFailed(
                    release: BridgeInspectedRelease(
                        id: "rel-row-9",
                        title: "Northbound",
                        fileCount: 12,
                        totalSize: 415_000_000
                    ),
                    failure: BridgeMoveFailure(changed: changed, detail: nil)
                )
            ],
            waitingFile: nil,
            hasFiles: true,
            files: [
                inspectorFile(changed, 38_200_000, problem: .originalChanged),
                inspectorFile("02 Signal Fires.flac", 41_000_000),
                inspectorFile("03 Mile Marker.flac", 36_400_000),
                inspectorFile("04 Frost Line.flac", 39_100_000),
                inspectorFile("05 Night Freight.flac", 35_700_000),
                inspectorFile("06 Switchyard.flac", 37_900_000),
                inspectorFile("07 Open Sidings.flac", 34_800_000),
                inspectorFile("08 Last Platform.flac", 40_300_000),
                inspectorFile("09 Cold Start.flac", 36_200_000),
                inspectorFile("10 Headlamps.flac", 38_600_000),
                inspectorFile("11 Terminus.flac", 35_600_000),
                inspectorFile("cover.jpg", 1_200_000),
            ]
        )
    }

    /// The menu of the ninth release, whose move failed, with Cancel under
    /// the pointer.
    private static func moveFailedMenuStage() -> ShotStage {
        let rows = boardStorageRows.map { row in
            var row = row
            if row.id == "rel-row-9" {
                row.status = .moveFailed(fileName: "01 Northbound.flac")
                row.cancelOnly = true
            }
            return row
        }
        return storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            selected: "rel-row-9",
            inspector: true,
            rows: rows,
            inspectors: ["rel-row-9": failedNorthbound],
            contextMenu: StorageContextMenu(
                row: 8,
                origin: CGPoint(x: 190, y: 332),
                highlighted: 2
            )
        )
    }
}
