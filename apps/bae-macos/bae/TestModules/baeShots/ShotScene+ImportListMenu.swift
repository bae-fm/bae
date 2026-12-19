import BaeKit
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The import list's menu over the import window, open on a watched
    /// folder the system will not watch, with that folder's submenu.
    static let importListMenuScenes: [ShotScene] = [
        ShotScene(
            id: "mac.import.list.folder-not-watched",
            size: CGSize(width: 1_400, height: 1_100),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            try folderNotWatchedStage()
        }
    ]

    @MainActor
    private static func folderNotWatchedStage() throws -> ShotStage {
        let size = CGSize(width: 1_400, height: 1_100)
        let images = PreviewData.artImageStore()
        let window = try importWindow(
            .found(northbound: .identified, opening: .northbound),
            uiStore: UiStore(),
            images: images,
            size: size
        )
        let lines = notWatchedMenu.entries
        // The Downloads line, after the Music line that ends the Folders
        // heading's first two lines.
        let downloads = 17
        guard case .submenu(_, let folderLines, _) = lines[downloads] else {
            preconditionFailure("the menu's line \(downloads) is a folder's")
        }
        return ShotStage(
            ZStack(alignment: .topLeading) {
                window
                MacMenuInPlace({ lines }, highlighted: downloads)
                    .padding(.leading, 250)
                    .padding(.top, 132)
                MacMenuInPlace({ folderLines })
                    .padding(.leading, 474)
                    .padding(.top, 508)
            },
            images: images
        )
    }

    /// The menu of a list watching Music, and Downloads past the system's
    /// limit on watched folders.
    @MainActor
    private static var notWatchedMenu: CandidateListMenuController {
        let counts: [(BridgePendingFilter, UInt32)] = [
            (.all, 10), (.needsYou, 5), (.inProgress, 3), (.identified, 2),
            (.unmatched, 0), (.notLookedUp, 0),
        ]
        return CandidateListMenuController(
            state: CandidateListMenuState(
                folders: [
                    watchedFolder(
                        "Music",
                        status: .complete(onNetworkVolume: false)
                    ),
                    watchedFolder(
                        "Downloads",
                        status: .notWatched(
                            reason: BridgeUnwatchedReason(
                                directory: Data(
                                    "/Users/ana/Downloads/Albums/2024".utf8
                                ),
                                shownDirectory: "Downloads/Albums/2024",
                                cause: .limitReached,
                                message: ""
                            ),
                            onNetworkVolume: false
                        )
                    ),
                ],
                hasScanProblem: true,
                refreshingFolders: [],
                hasGroups: true,
                sortOrder: .newestFirst,
                pendingFilter: .all,
                pendingFilterEntries: counts.map { filter, count in
                    BridgePendingFilterEntry(
                        filter: filter,
                        count: count,
                        selectable: count > 0
                    )
                },
                pendingFilterApplies: true
            ),
            actions: CandidateListMenuActions(
                onSetSortOrder: { _ in },
                onSetPendingFilter: { _ in },
                onAddFolder: {},
                onSetAllGroupsExpanded: { _ in },
                onRefreshFolder: { _ in },
                onRemoveFolder: { _ in }
            )
        )
    }

    private static func watchedFolder(
        _ name: String,
        status: BridgeFolderScanStatus
    ) -> BridgeWatchedFolderScanStatus {
        let path = "/Users/ana/\(name)"
        return BridgeWatchedFolderScanStatus(
            folder: BridgeWatchedFolder(
                path: Data(path.utf8),
                pathText: path,
                name: name
            ),
            status: status
        )
    }
}
