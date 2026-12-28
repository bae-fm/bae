import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// What the candidate list's menu shows.
struct CandidateListMenuState: Equatable {
    /// Every watched root with where its scan stands and whether it is on a
    /// network volume, from core's folder scans. Core checks network volumes
    /// on a schedule, so the menu shows a change at the next check, not the
    /// moment it happens. The folders are `nil` until core sends the first
    /// folder scans, and until then the menu says it is reading them.
    let folders: [BridgeWatchedFolderScanStatus]?
    /// Whether any root's last scan failed or left it not watched, which
    /// also marks the trigger.
    let hasScanProblem: Bool
    /// Roots with a refresh in flight; their Refresh entry is disabled.
    let refreshingFolders: Set<Data>
    /// Whether the queue has folder groups; without any, Expand all and
    /// Collapse all are disabled.
    let hasGroups: Bool
    let sortOrder: BridgeImportListOrder
    /// The entry Found's rows are narrowed to.
    let pendingFilter: BridgePendingFilter
    /// Every entry of Found's filter, in core's order, with how many rows
    /// each holds. The entries are `nil` until core first sends them, and
    /// until then the menu says it is reading them.
    let pendingFilterEntries: [BridgePendingFilterEntry]?
    /// Whether the tab on show is Found, the one tab the filter applies to.
    let pendingFilterApplies: Bool
}

/// What choosing each of the menu's items does.
struct CandidateListMenuActions {
    let onSetSortOrder: (BridgeImportListOrder) -> Void
    let onSetPendingFilter: (BridgePendingFilter) -> Void
    let onAddFolder: () -> Void
    /// Fold every folder group in the queue open (`true`) or shut (`false`).
    let onSetAllGroupsExpanded: (_ expanded: Bool) -> Void
    let onRefreshFolder: (_ folder: BridgeWatchedFolderScanStatus) -> Void
    /// Show the folder at `path` in Finder.
    let onRevealFolder: (_ path: Data) -> Void
    /// Stop watching `path`.
    let onRemoveFolder: (_ path: Data) -> Void
}

/// The candidate list's menu: sort order, Found's filter, watched folders,
/// and expanding or collapsing every folder group.
///
/// Drawn by bae's menu, built from the state as it stands. While it is open,
/// a change of the state shows in its lines where they stand, and the menu and
/// the folder's submenu the person opened stay open under the pointer.
@MainActor
final class CandidateListMenuController {
    private(set) var state: CandidateListMenuState
    private let actions: CandidateListMenuActions
    /// How far each scanning folder's scan has got, which its line's ring
    /// follows.
    private let scanShares: LatestStream<Double>
    private var handle: MacMenuHandle?

    init(
        state: CandidateListMenuState,
        actions: CandidateListMenuActions,
        scanShares: LatestStream<Double>
    ) {
        self.state = state
        self.actions = actions
        self.scanShares = scanShares
    }

    /// Show `state`, which an open menu takes at once.
    func show(_ state: CandidateListMenuState) {
        guard state != self.state else { return }
        self.state = state
        guard let handle, handle.isOpen else { return }
        handle.update(entries)
    }

    /// Takes the menu that opened with `entries`, to change its lines while
    /// it is open.
    func opened(_ handle: MacMenuHandle) {
        self.handle = handle
    }

    // MARK: Building

    /// The menu's lines as the state stands now.
    var entries: [MacMenuEntry] {
        var lines: [MacMenuEntry] = [.header(String(localized: "Sort"))]
        for (title, order) in Self.sortOrders {
            lines.append(
                .item(
                    MacMenuItem(
                        verbatim: title,
                        checked: order == state.sortOrder
                    ) { [weak self] in
                        self?.actions.onSetSortOrder(order)
                    }
                )
            )
        }
        lines.append(.divider)
        lines.append(.header(String(localized: "Filter")))
        if let filterEntries = state.pendingFilterEntries {
            lines.append(contentsOf: filterEntries.map(filterLine))
        }
        else {
            lines.append(.reading)
        }
        lines.append(.divider)
        lines.append(.header(String(localized: "Folders")))
        lines.append(
            .item(
                MacMenuItem(verbatim: String(localized: "Add a folder\u{2026}"))
                { [weak self] in
                    self?.actions.onAddFolder()
                }
            )
        )
        if let folders = state.folders {
            lines.append(contentsOf: folders.map(folderLine))
        }
        else {
            lines.append(.reading)
        }
        lines.append(.divider)
        lines.append(.header(String(localized: "Groups")))
        for (title, expanded) in [
            (String(localized: "Expand all"), true),
            (String(localized: "Collapse all"), false),
        ] {
            lines.append(
                .item(
                    MacMenuItem(verbatim: title, disabled: !state.hasGroups) {
                        [weak self] in
                        self?.actions.onSetAllGroupsExpanded(expanded)
                    }
                )
            )
        }
        return lines
    }

    private static let sortOrders: [(String, BridgeImportListOrder)] = [
        (String(localized: "Newest first"), .newestFirst),
        (String(localized: "Oldest first"), .oldestFirst),
        (String(localized: "Folder name (A–Z)"), .pathAscending),
        (String(localized: "Folder name (Z–A)"), .pathDescending),
    ]

    /// One entry of Found's filter, checked when it is the chosen one: an
    /// entry holding no row cannot be chosen, one already chosen stays
    /// checked, none can be chosen off Found, and choosing the chosen entry
    /// again changes nothing.
    private func filterLine(_ entry: BridgePendingFilterEntry) -> MacMenuEntry {
        let filter = entry.filter
        return .item(
            MacMenuItem(
                verbatim: filter.label(count: entry.count),
                id: filter,
                checked: filter == state.pendingFilter,
                disabled: !(state.pendingFilterApplies && entry.selectable)
            ) { [weak self] in
                guard let self, filter != state.pendingFilter else { return }
                actions.onSetPendingFilter(filter)
            }
        )
    }

    /// The glyph of a root with a problem, with `problem`'s lines as its
    /// words.
    private func problemAccessory(
        _ problem: [String?],
        onNetwork: Bool
    ) -> MacMenuAccessory {
        MacMenuAccessory(
            symbol: "exclamationmark.circle",
            tone: .danger,
            words: (problem + [onNetwork ? Self.networkLine() : nil])
                .compactMap { $0 }
                .joined(separator: "\n")
        )
    }

    /// The mark of `folder`'s scan state: a failed scan's line and causes or
    /// the words on a folder that is not watched are its tooltip, which a
    /// screen reader hears too.
    private func scanAccessory(of folder: BridgeWatchedFolderScanStatus)
        -> MacMenuAccessory?
    {
        switch folder.status {
        case .scanning(let onNetwork):
            let share = scanShares.source(for: folder.folder.path)
            return .progress(
                localizedCoreString("ui.import.scan.activity"),
                id: folder.folder.path,
                help: onNetwork ? Self.networkLine() : nil
            ) { highlighted in
                MacProgressRing(
                    .followed(share, turnsWithoutShare: true),
                    tint: highlighted ? Theme.onFill : nil
                )
            }
        case .failed(let error, let onNetwork):
            let failure = DisplayError(error)
            return problemAccessory(
                [failure?.line, failure?.detail],
                onNetwork: onNetwork
            )
        case .notWatched(let reason, let onNetwork):
            return problemAccessory(
                [reason.words(folder: folder.folder.name)],
                onNetwork: onNetwork
            )
        case .complete(let onNetwork):
            return onNetwork
                ? MacMenuAccessory(
                    symbol: "network",
                    tone: .secondary,
                    words: Self.networkLine()
                ) : nil
        case .notScanned:
            return nil
        }
    }

    /// One root's line, with the mark of its scan state.
    private func folderLine(_ folder: BridgeWatchedFolderScanStatus)
        -> MacMenuEntry
    {
        let refreshing = state.refreshingFolders.contains(
            folder.folder.path
        )
        let submenu = MacMenuSubmenu(
            verbatim: folder.folder.name,
            id: folder.folder.path,
            accessory: scanAccessory(of: folder)
        ) {
            MacMenuItem(
                verbatim: refreshing
                    ? String(localized: "Refreshing\u{2026}")
                    : String(localized: "Refresh"),
                disabled: refreshing
            ) { [weak self] in
                self?.actions.onRefreshFolder(folder)
            }
            MacMenuItem("Reveal in Finder") { [weak self] in
                self?.actions.onRevealFolder(folder.folder.path)
            }
            MacMenuItem.divider
            MacMenuItem("Remove folder") { [weak self] in
                self?.actions.onRemoveFolder(folder.folder.path)
            }
        }
        return .submenu(submenu)
    }

    /// The tooltip line saying how a network folder is checked.
    private static func networkLine() -> String {
        localizedCoreString(
            bridgeNetworkFolderWatchKey(),
            Int(bridgeNetworkFolderCheckMinutes())
        )
    }
}
