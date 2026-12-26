import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import OSLog
import ReleaseEditing
import SwiftUI

private let logger = Logger.bae("ImportCandidateTable")

/// What the person can do from a row of the import list.
struct ImportListEntryActions {
    /// Fold `group` open (`true`) or shut.
    let onSetGroupExpanded:
        (_ group: BridgeTriageGroup, _ expanded: Bool) ->
            Void
    /// Read every release below the header's folder as one.
    let onCombineFolder: (_ key: BridgeFolderReleaseDecisionKey) -> Void
    /// Read the release at `key` as the folders it is made of.
    let onSeparate: (_ key: Data) -> Void
    /// Show the folder at `path` in Finder.
    let onRevealFolder: (_ path: Data) -> Void
    /// Open the release this device imported from a Done row's files.
    let onShowInLibrary: (_ release: BridgeImportedRelease) -> Void
    /// Run one action a row's menu offers, for the row or the selection.
    let onPerform: (ImportCandidateActionOffer) -> Void
    /// Tell the person why a row's menu could not open.
    let onShowError: (DisplayError) -> Void
    /// What a candidate row's menu offers, asked when the menu opens.
    let menuOffers: (_ row: BridgeTriageRow) -> CandidateActionMenu
}

/// What the list's rows read from the window around the list. A table cell
/// hosts its row apart from the SwiftUI tree the list sits in, so the row
/// inherits none of it; the table hands it this.
struct ImportListRowEnvironment {
    let imageStore: ImageStore
    /// `nil` in a shot or a test with no bridge behind it.
    let importer: Importer?
    /// `nil` in a shot or a test with no import list behind it.
    let importPercents: LatestStream<UInt32>?
    /// The upload streams a Done row's line reads while its release uploads.
    let outboxStore: OutboxStore
    /// The window's modal stack, look and installations. A row whose menu
    /// cannot open shows an alert on the stack.
    let hosted: HostedEnvironment
    /// Where a row reports a bug.
    let bugReports: BugReports?
}

/// One row of the import list, with what it is drawn with.
struct ImportListEntry {
    let item: BridgeImportListItem
    /// The cover a candidate's row draws; `nil` for any other row.
    let coverContent: ImageContent?
    let actions: ImportListEntryActions
    let environment: ImportListRowEnvironment

    /// The lines of the row's menu, none for a row that offers nothing: what
    /// a right click on the row opens, and VoiceOver's command on the row.
    @MainActor
    @MacMenuBuilder
    var menu: [MacMenuEntry] {
        switch item {
        case .groupHeader(let header):
            // A header that only names a shared path component offers
            // nothing.
            if header.group.combinable {
                MacMenuItem("Combine as one release") {
                    actions.onCombineFolder(header.group.key)
                }
            }
        case .candidate(_, let row, _):
            // A Done row offers the release imported from it.
            if let release = row.importedRelease {
                MacMenuItem("Show in library") {
                    actions.onShowInLibrary(release)
                }
                MacMenuItem.divider
            }
            CandidateActionMenuItems(
                menu: { actions.menuOffers(row) },
                onPerform: actions.onPerform
            )
        case .invalid(_, let invalid):
            MacMenuItem("Reveal in Finder") {
                actions.onRevealFolder(invalid.folderPath)
            }
            // An unreadable combined folder can only be separated from here.
            if invalid.separable {
                MacMenuItem("Keep as separate releases") {
                    actions.onSeparate(invalid.candidateKey)
                }
            }
        }
    }

    /// Opens `menu` under `view`, the cell that draws the row, and answers
    /// whether a menu opened.
    @MainActor
    func openMenu(under view: NSView) -> Bool {
        guard let window = view.window else {
            let error = logger.reportBug(
                operation: "Open a context menu",
                detail: "The row has no window to open its menu over",
                to: environment.bugReports
            )
            if let shown = DisplayError(error) { actions.onShowError(shown) }
            return false
        }
        return MacMenus.present(
            menu,
            over: window,
            at: .below(view),
            appearance: environment.hosted.appearance,
            layoutDirection: environment.hosted.layoutDirection
        ) != nil
    }
}

/// One row of the import list as a table cell hosts it: a folder group's
/// header, a candidate's row, or a broken folder's row.
struct ImportListEntryView: View {
    @CountsBody(ImportListEntryView.self)
    private var countsBody

    let entry: ImportListEntry

    var body: some View {
        entry.environment.hosted
            .install(
                on: AnyView(
                    content
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .environment(entry.environment.imageStore)
                        .environment(entry.environment.importer)
                        .environment(
                            \.importPercents,
                            entry.environment.importPercents
                        )
                        .environment(entry.environment.outboxStore)
                        .environment(entry.environment.bugReports)
                )
            )
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        let actions = entry.actions
        switch entry.item {
        case .groupHeader(let header):
            MacImportGroupHeader(
                group: header.group,
                expanded: header.expanded,
                onSetExpanded: {
                    actions.onSetGroupExpanded(header.group, $0)
                },
                menu: { entry.menu }
            )
        case .candidate(_, let row, let group):
            // Every tab's row, drawn the same: a Done row is the row it was
            // in Found.
            MacImportRow(
                row: row,
                coverContent: entry.coverContent,
                isGroupMember: group != nil,
                menu: { entry.menu }
            )
        case .invalid(_, let invalid):
            InvalidCandidateRow(invalid: invalid, menu: { entry.menu })
        }
    }
}

extension BridgeImportListItem {
    /// The candidate key selecting the row selects: `nil` for a group
    /// header, which is never selected.
    var selectionKey: Data? {
        switch self {
        case .groupHeader:
            nil
        case .candidate(_, let row, _):
            row.candidateKey
        case .invalid(_, let invalid):
            invalid.candidateKey
        }
    }
}
