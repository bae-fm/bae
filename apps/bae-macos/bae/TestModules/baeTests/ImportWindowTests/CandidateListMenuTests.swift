import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import Foundation
import SwiftUI
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import baeTestSupport

/// The candidate list's menu: its lines and what choosing each does, the
/// filter's counts moving in the lines of the menu on screen while what else
/// changes waits for the next opening, and the mark on its button.
@MainActor
@Suite("Candidate list menu")
struct CandidateListMenuTests {
    private func state(
        entries: [BridgePendingFilterEntry]?,
        scanStatus: BridgeFolderScanStatus = .complete(onNetworkVolume: false),
        refreshingFolders: Set<Data> = [],
        hasGroups: Bool = false
    ) -> CandidateListMenuState {
        CandidateListMenuState(
            folders: [
                BridgeWatchedFolderScanStatus(
                    folder: BridgeWatchedFolder(
                        path: Self.imports,
                        pathText: "/Imports",
                        name: "Imports"
                    ),
                    status: scanStatus
                )
            ],
            hasScanProblem: {
                switch scanStatus {
                case .failed, .notWatched: true
                case .notScanned, .scanning, .complete: false
                }
            }(),
            refreshingFolders: refreshingFolders,
            hasGroups: hasGroups,
            sortOrder: .newestFirst,
            pendingFilter: .all,
            pendingFilterEntries: entries,
            pendingFilterApplies: true
        )
    }

    private static let imports = Data("/Imports".utf8)

    private func actions(
        onAddFolder: @escaping () -> Void = {},
        onSetAllGroupsExpanded: @escaping (Bool) -> Void = { _ in },
        onRevealFolder: @escaping (Data) -> Void = { _ in }
    ) -> CandidateListMenuActions {
        CandidateListMenuActions(
            onSetSortOrder: { _ in },
            onSetPendingFilter: { _ in },
            onAddFolder: onAddFolder,
            onSetAllGroupsExpanded: onSetAllGroupsExpanded,
            onRefreshFolder: { _ in },
            onRevealFolder: onRevealFolder,
            onRemoveFolder: { _ in }
        )
    }

    /// The item titled `title` among `lines`.
    private func item(titled title: String, in lines: [MacMenuEntry])
        -> MacMenuItem?
    {
        for case .item(let item) in lines where item.title == title {
            return item
        }
        return nil
    }

    /// The lines of the folder Imports' submenu, and its accessory.
    private func importsSubmenu(of controller: CandidateListMenuController)
        -> (lines: [MacMenuEntry], accessory: MacMenuAccessory?)?
    {
        for case .submenu(let folder) in controller.entries
        where folder.title == "Imports" {
            return (folder.content, folder.accessory)
        }
        return nil
    }

    private func entries(inProgress: UInt32) -> [BridgePendingFilterEntry] {
        [
            BridgePendingFilterEntry(filter: .all, count: 3, selectable: true),
            BridgePendingFilterEntry(
                filter: .inProgress,
                count: inProgress,
                selectable: inProgress > 0
            ),
            BridgePendingFilterEntry(
                filter: .notLookedUp,
                count: 3 - inProgress,
                selectable: inProgress < 3
            ),
        ]
    }

    /// The item titled with `entry`'s label and count.
    private func item(
        _ entry: BridgePendingFilterEntry,
        in lines: [MacMenuEntry]
    ) -> MacMenuItem? {
        item(titled: entry.filter.label(count: entry.count), in: lines)
    }

    /// Before core sends the first folder scans, the Folders section says it
    /// is reading them, under Add a folder, and lists no folder.
    @Test("the Folders section shows Reading… until core sends the folders")
    func foldersSectionShowsReadingUntilCoreSendsTheFolders() throws {
        let loaded = state(entries: [])
        let controller = CandidateListMenuController(
            state: CandidateListMenuState(
                folders: nil,
                hasScanProblem: false,
                refreshingFolders: [],
                hasGroups: loaded.hasGroups,
                sortOrder: loaded.sortOrder,
                pendingFilter: loaded.pendingFilter,
                pendingFilterEntries: [],
                pendingFilterApplies: true
            ),
            actions: actions(),
            scanShares: .folderScanShares()
        )
        let titles = controller.entries.compactMap { entry -> String? in
            if case .header(let title) = entry { return title }
            return entry.title
        }
        let header = try #require(titles.firstIndex(of: "Folders"))
        #expect(titles[header + 2] == "Reading…")
        #expect(!titles.contains("Imports"))
        for case .item(let item) in controller.entries
        where item.title == "Reading…" {
            #expect(item.isDisabled)
        }
    }

    /// A count moving retitles and re-enables the filter's lines.
    @Test("the filter's counts move in the menu's lines")
    func theCountsMoveInTheMenu() throws {
        let idle = entries(inProgress: 0)
        let controller = CandidateListMenuController(
            state: state(entries: idle),
            actions: actions(),
            scanShares: .folderScanShares()
        )
        let inProgress = try #require(item(idle[1], in: controller.entries))
        #expect(inProgress.isDisabled)

        let running = entries(inProgress: 1)
        controller.show(state(entries: running))

        let moved = try #require(item(running[1], in: controller.entries))
        #expect(!moved.isDisabled)
        #expect(item(running[2], in: controller.entries) != nil)
    }

    /// Before core sends the filter's entries, the Filter section says it is
    /// reading them; the first delivery's entries take that line's place,
    /// after the header.
    @Test("the Filter section shows Reading… until core sends the entries")
    func filterSectionShowsReadingUntilCoreSendsTheEntries() throws {
        let controller = CandidateListMenuController(
            state: state(entries: nil),
            actions: actions(),
            scanShares: .folderScanShares()
        )
        var titles: [String] {
            controller.entries.compactMap { entry -> String? in
                if case .header(let title) = entry { return title }
                return entry.title
            }
        }
        let unread = try #require(titles.firstIndex(of: "Filter"))
        #expect(titles[unread + 1] == "Reading…")
        for case .item(let item) in controller.entries
        where item.title == "Reading…" {
            #expect(item.isDisabled)
        }

        let delivered = entries(inProgress: 0)
        controller.show(state(entries: delivered))

        #expect(!titles.contains("Reading…"))
        let header = try #require(titles.firstIndex(of: "Filter"))
        #expect(
            Array(titles[(header + 1)...(header + delivered.count)])
                == delivered.map { $0.filter.label(count: $0.count) }
        )
    }

    /// A folder's scan state is drawn as the menu opens.
    @Test("a scan's state reaches the folder's line")
    func aScanStateReachesTheFoldersLine() throws {
        let controller = CandidateListMenuController(
            state: state(entries: entries(inProgress: 0)),
            actions: actions(),
            scanShares: .folderScanShares()
        )
        #expect(try #require(importsSubmenu(of: controller)).accessory == nil)

        let detail = "Permission denied (os error 13)"
        controller.show(
            state(
                entries: entries(inProgress: 0),
                scanStatus: .failed(
                    error: .Diagnostic(category: .folderScan, detail: detail),
                    onNetworkVolume: false
                )
            )
        )

        #expect(
            importsSubmenu(of: controller)?.accessory?.help
                == "\(BridgeErrorCategory.folderScan.localizedLine)\n\(detail)"
        )
    }

    @Test("a network folder's line says it is scanning and how it is watched")
    func aScanningNetworkFoldersLineSaysBoth() throws {
        let controller = CandidateListMenuController(
            state: state(
                entries: [],
                scanStatus: .scanning(onNetworkVolume: true)
            ),
            actions: actions(),
            scanShares: .folderScanShares()
        )

        #expect(
            importsSubmenu(of: controller)?.accessory?.spokenText
                == "Scanning folders\nNetwork folder. Changes made on other "
                + "computers are checked every 15 minutes."
        )
    }

    @Test("a folder being refreshed says so and cannot be refreshed again")
    func aFolderBeingRefreshedCannotBeRefreshedAgain() throws {
        let controller = CandidateListMenuController(
            state: state(entries: [], refreshingFolders: [Self.imports]),
            actions: actions(),
            scanShares: .folderScanShares()
        )

        let lines = try #require(importsSubmenu(of: controller)).lines
        #expect(
            try #require(item(titled: "Refreshing\u{2026}", in: lines))
                .isDisabled
        )
        #expect(item(titled: "Refresh", in: lines) == nil)
    }
}

/// What choosing the menu's lines does.
extension CandidateListMenuTests {
    @Test("Add a folder asks for one")
    func addAFolderAsksForOne() throws {
        var asked = 0
        let controller = CandidateListMenuController(
            state: state(entries: []),
            actions: actions(onAddFolder: { asked += 1 }),
            scanShares: .folderScanShares()
        )

        try #require(
            item(titled: "Add a folder\u{2026}", in: controller.entries)
        )
        .action()

        #expect(asked == 1)
    }

    @Test("Expand all and Collapse all need folder groups")
    func expandAllAndCollapseAllNeedGroups() throws {
        var asked: [Bool] = []
        let controller = CandidateListMenuController(
            state: state(entries: []),
            actions: actions(onSetAllGroupsExpanded: { asked.append($0) }),
            scanShares: .folderScanShares()
        )
        for title in ["Expand all", "Collapse all"] {
            #expect(
                try #require(item(titled: title, in: controller.entries))
                    .isDisabled
            )
        }

        controller.show(state(entries: [], hasGroups: true))

        let collapse = try #require(
            item(titled: "Collapse all", in: controller.entries)
        )
        #expect(!collapse.isDisabled)
        collapse.action()
        #expect(asked == [false])
    }

    @Test("Reveal in Finder reveals the folder")
    func showInFileManagerRevealsTheFolder() throws {
        var revealed: [Data] = []
        let controller = CandidateListMenuController(
            state: state(entries: []),
            actions: actions(onRevealFolder: { revealed.append($0) }),
            scanShares: .folderScanShares()
        )

        let lines = try #require(importsSubmenu(of: controller)).lines
        try #require(item(titled: "Reveal in Finder", in: lines)).action()

        #expect(revealed == [Self.imports])
    }
}

/// The mark on the menu's button.
extension CandidateListMenuTests {
    @Test("a filter that hides rows marks the button")
    func aFilterThatHidesRowsMarksTheButton() throws {
        let plain = try drawing()
        let dot = try mark(try drawing(filter: .inProgress), over: plain)

        // Six points across, five in from the button's top and right edges.
        let side = ImportFilterBarLayout.controlHitSize
        #expect(dot == CGRect(x: side - 11, y: 5, width: 6, height: 6))
    }

    @Test("in Hebrew the filter's dot is at the button's left corner")
    func theFiltersDotIsAtTheLeftCornerInHebrew() throws {
        try expectMirrored(filter: .inProgress)
    }

    @Test("in Hebrew a failed scan's badge is at the button's left corner")
    func theScanProblemsBadgeIsAtTheLeftCornerInHebrew() throws {
        try expectMirrored(hasScanProblem: true)
    }

    /// Checks that the mark of `filter` and `hasScanProblem`, which English
    /// puts on the right half of the button, is where Hebrew mirrors it.
    private func expectMirrored(
        filter: BridgePendingFilter = .all,
        hasScanProblem: Bool = false
    ) throws {
        let english = try mark(
            try drawing(filter: filter, hasScanProblem: hasScanProblem),
            over: try drawing()
        )
        let hebrew = try mark(
            try drawing(
                filter: filter,
                hasScanProblem: hasScanProblem,
                direction: .rightToLeft
            ),
            over: try drawing(direction: .rightToLeft)
        )

        let side = ImportFilterBarLayout.controlHitSize
        #expect(english.midX > side / 2)
        // The badge lands up to a point from the exact mirror. An offset that
        // did not mirror would put it 6 points away.
        #expect(
            abs(hebrew.minX - (side - english.maxX)) <= 1
                && abs(hebrew.width - english.width) <= 1,
            "the mark is at \(hebrew) in Hebrew and \(english) in English"
        )
    }

    /// The room around the button in its drawing, where a mark that pokes
    /// out of the button shows too.
    private static let margin: CGFloat = 8

    /// What the menu's button draws.
    private func drawing(
        filter: BridgePendingFilter = .all,
        hasScanProblem: Bool = false,
        direction: LayoutDirection = .leftToRight
    ) throws -> NSBitmapImageRep {
        let store = ImportStore()
        store.applyFolderScans(
            BridgeFolderScans(
                statuses: [],
                hasProblem: hasScanProblem,
                scanning: false
            )
        )
        let host = NSHostingView(
            rootView: CandidateListMenu(
                refreshingFolders: [],
                hasGroups: false,
                sortOrder: .newestFirst,
                pendingFilter: filter,
                importStore: store,
                pendingFilterApplies: true,
                actions: actions()
            )
            .padding(Self.margin)
            .environment(\.layoutDirection, direction)
        )
        host.frame = NSRect(origin: .zero, size: host.fittingSize)
        host.layoutSubtreeIfNeeded()
        return try SnapshotTestSupport.bitmap(of: host)
    }

    /// The rectangle in which `marked` differs from `plain`, in points from
    /// the button's top left.
    private func mark(
        _ marked: NSBitmapImageRep,
        over plain: NSBitmapImageRep
    ) throws -> CGRect {
        try #require(marked.size == plain.size)
        var found = CGRect.null
        for x in 0..<marked.pixelsWide {
            for y in 0..<marked.pixelsHigh
            where marked.colorAt(x: x, y: y) != plain.colorAt(x: x, y: y) {
                found = found.union(CGRect(x: x, y: y, width: 1, height: 1))
            }
        }
        try #require(!found.isNull, "the button draws no mark")
        let scale = CGFloat(marked.pixelsWide) / marked.size.width
        return
            found
            .applying(CGAffineTransform(scaleX: 1 / scale, y: 1 / scale))
            .offsetBy(dx: -Self.margin, dy: -Self.margin)
    }
}
