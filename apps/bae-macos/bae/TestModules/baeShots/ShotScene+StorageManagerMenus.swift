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
    @ObservationIgnored
    let highlighted: Int
    private(set) var entries: [MacMenuEntry]?

    init(row: Int, origin: CGPoint, highlighted: Int) {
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
            let read = coordinator.contextEntries(forRow: row)
            if !read.isEmpty { entries = read }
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
            inspector: true,
            rows: rows,
            contextMenu: StorageContextMenu(
                row: 0,
                origin: CGPoint(x: 300, y: 90),
                highlighted: 3
            )
        )
    }

    /// The menu of the eighth release, whose move failed, with Cancel under
    /// the pointer.
    private static func moveFailedMenuStage() -> ShotStage {
        let rows = boardStorageRows.map { row in
            var row = row
            if row.id == "rel-row-8" {
                row.status = .moveFailed(fileName: "01 Northbound.flac")
                row.cancelOnly = true
            }
            return row
        }
        return storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            inspector: true,
            rows: rows,
            contextMenu: StorageContextMenu(
                row: 7,
                origin: CGPoint(x: 190, y: 304),
                highlighted: 2
            )
        )
    }
}
