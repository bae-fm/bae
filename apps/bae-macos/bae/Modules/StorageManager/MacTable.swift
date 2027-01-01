import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import OSLog
import StorageCells
import SwiftUI

private let logger = Logger.bae("StorageTable")

// MARK: - Representable

/// An `NSTableView`-backed storage table: AppKit handles the table
/// mechanics (resizable / reorderable columns, header sort indicators) with
/// SwiftUI-hosted cell content so covers and the storage badge reuse
/// `Artwork` / `Theme`. The columns' order, widths and which are hidden are
/// `layout`, which the table applies and writes back.
///
/// Releases load a page at a time, each page held while a row of it is in
/// view. When releases come or go above the rows in view, the release on top
/// stays where it is. Their files belong to the selected-release inspector, not to child
/// rows in this table. The selection is the release ids the view keeps, which
/// each row in view draws its highlight from; column sorting maps to
/// `BridgeStorageSort`.
struct MacTable: NSViewRepresentable {
    let list: StorageList
    @Binding
    var selection: StorageListSelection
    @Binding
    var sort: BridgeStorageSort
    @Binding
    var inspectorPresented: Bool
    @Binding
    var layout: StorageTableLayout
    let runner: StorageActionRunner

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(DownloadStore.self)
    private var downloadStore
    @Environment(OutboxStore.self)
    private var outboxStore
    @Environment(StorageManagerStore.self)
    private var storageManagerStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.surfaceTone)
    private var tone
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.layoutDirection)
    private var layoutDirection
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.libraryHome)
    private var home

    func makeCoordinator() -> Coordinator {
        Coordinator(
            list: list,
            selection: $selection,
            sort: $sort,
            inspectorPresented: $inspectorPresented,
            layout: $layout,
            storageManagerStore: storageManagerStore,
            runner: runner,
            imageStore: imageStore,
            downloadStore: downloadStore,
            outboxStore: outboxStore,
            bugReports: bugReports,
            appearance: appearance,
            home: home,
            layoutDirection: layoutDirection,
            counting: commandCount
        )
    }

    private var appearance: HostedAppearance {
        HostedAppearance(tone: tone, accent: accent)
    }

    func makeNSView(context: Context) -> NSScrollView {
        let coordinator = context.coordinator
        let tableView = coordinator.table
        tableView.menus = coordinator
        tableView.onSelectAll = { [weak coordinator] in
            coordinator?.selectAllShown()
        }
        tableView.onPointerPress = { [weak coordinator] in
            coordinator?.keyStep.drop()
        }
        tableView.onArrow = { [weak coordinator] in
            coordinator?.pressArrow($0)
        }
        tableView.dataSource = coordinator
        tableView.delegate = coordinator
        tableView.target = coordinator
        tableView.doubleAction = #selector(
            Coordinator.handleInspectorDoubleClick(_:)
        )
        tableView.allowsMultipleSelection = true
        tableView.allowsColumnReordering = true
        tableView.allowsColumnResizing = true
        // The rows give no text to match, and AppKit's selection by typing
        // proposes rows before it asks for their text.
        tableView.allowsTypeSelect = false
        // The release column takes the width the others leave, wherever the
        // person moves it; the others keep theirs.
        tableView.columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        // The style first: choosing it sets the spacing between cells. The
        // plain style puts no inset in front of the first column's cells,
        // whose 10-point inset from the pane is the pane's padding.
        tableView.style = .plain
        tableView.rowHeight = 28
        // Each cell holds its own side padding, so the columns touch and
        // each column is as wide as its layout says.
        tableView.intercellSpacing = .zero
        tableView.backgroundColor = .clear

        for column in StorageTableColumn.allCases {
            let tableColumn = NSTableColumn(
                identifier: NSUserInterfaceItemIdentifier(column.rawValue)
            )
            tableColumn.title = column.title
            let headerCell = MacTableHeaderCell(textCell: column.title)
            headerCell.alignment =
                cellAlignment(column) == .trailing ? .right : .left
            headerCell.sortKey = column.rawValue
            tableColumn.headerCell = headerCell
            tableColumn.width = column.width
            tableColumn.minWidth = column.minWidth
            tableColumn.resizingMask =
                column == .release
                ? [.autoresizingMask, .userResizingMask] : .userResizingMask
            tableColumn.isEditable = false
            tableColumn.sortDescriptorPrototype = NSSortDescriptor(
                key: column.rawValue,
                ascending: true
            )
            tableView.addTableColumn(tableColumn)
        }
        let header = StorageTableHeader()
        header.menus = coordinator
        tableView.headerView = header
        coordinator.applySortIndicator(to: tableView, sort: sort)

        let scrollView = tableView.themedScrollView()
        // Applied in the scroll view, whose width the release column fills.
        coordinator.applyLayout(layout)
        coordinator.observeScrolling(of: scrollView)
        return scrollView
    }

    func updateNSView(_: NSScrollView, context: Context) {
        let coordinator = context.coordinator
        let tableView = coordinator.table
        // Reading these `@Observable` fields here is what makes SwiftUI
        // re-invoke `updateNSView` when the list grows, changes, or is swapped
        // for a fresh instance on a sort/filter change.
        // No rows before the count answers. After that, the count's rows, and
        // through the last row delivered while that is past them, so that the
        // table is long enough for the release it keeps when the rows answer
        // before their count.
        let rowCount = list.count == nil ? 0 : list.stackPositionCount
        // A delivery can bring a selected release into the rows in view,
        // which `applySelection` below then highlights.
        _ = list.delivered
        let epoch = list.loadEpoch
        coordinator.update(
            list: list,
            imageStore: imageStore,
            downloadStore: downloadStore,
            outboxStore: outboxStore,
        )
        let appearanceChanged = coordinator.updateAppearance(
            appearance,
            home: home
        )
        coordinator.layoutDirection = layoutDirection

        // A new generation or changed length means the rows changed identity or
        // length, so the table must reload from the list; each cell follows
        // the row at its position on its own. A changed tone, accent or home
        // of the library redraws
        // the cells, which host their content apart from the window and so
        // don't follow it on their own.
        let rowsChanged = coordinator.syncRows(
            totalCount: rowCount,
            epoch: epoch
        )
        coordinator.keepingTopRow(movedBy: list.topRowMovedBy) {
            if rowsChanged || appearanceChanged {
                tableView.reloadData()
            }
        }
        coordinator.holdRowsInView()

        coordinator.applyLayout(layout)
        coordinator.applySortIndicator(to: tableView, sort: sort)
        coordinator.applySelection(selection.ids)
    }

    static func dismantleNSView(
        _ scrollView: NSScrollView,
        coordinator: Coordinator
    ) {
        coordinator.pageHolds.releaseAll()
        coordinator.cancelSelectionRead()
        coordinator.keyStep.drop()
    }
}

// MARK: - Coordinator

extension MacTable {
    @MainActor
    final class Coordinator: NSObject, NSTableViewDataSource,
        NSTableViewDelegate
    {
        private(set) var list: StorageList
        /// The selection the view keeps, whose ids each row in view draws
        /// its highlight from.
        let selection: Binding<StorageListSelection>
        private let sort: Binding<BridgeStorageSort>
        private let inspectorPresented: Binding<Bool>
        /// The column layout the table shows, which column changes write.
        let layout: Binding<StorageTableLayout>
        /// The layout the table last took from `layout`, or wrote to it after
        /// a drag, a move or a fit, which its columns hold but for the release
        /// column's width: that follows the window.
        var appliedLayout: StorageTableLayout?
        /// True while `applyLayout` moves and resizes the table's columns,
        /// whose notifications then carry no change of the person's.
        var applyingLayout = false
        /// The column whose edge the person drags or double-clicks, from
        /// its first resize until they let go.
        var edgeColumn: NSTableColumn?
        /// The store that narrows the selection to the releases the list
        /// holds and answers with each one's row, so nothing here acts on or
        /// counts a selected release the list no longer shows. The
        /// coordinator also asks the store for the releases a Shift gesture
        /// selects and for every release Select All selects.
        let storageManagerStore: StorageManagerStore
        private let runner: StorageActionRunner
        /// Where the reads of ids that a person's gesture asks for count.
        let commandCount: UnansweredCount?
        private var imageStore: ImageStore
        private var downloadStore: DownloadStore
        private var outboxStore: OutboxStore
        private let bugReports: BugReports
        /// The tone and accent of the window the table is in, which its
        /// hosted cells draw in.
        private(set) var appearance: HostedAppearance
        /// Where the library is kept, which the cells and the menus name.
        private(set) var home: LibraryHome
        /// The layout direction of the window the table is in, which its
        /// menus open in.
        var layoutDirection: LayoutDirection
        /// The table the coordinator serves, for as long as the coordinator
        /// lives.
        let table: StorageTable

        private var rootEpoch: LoadEpoch?
        private(set) var rootCount = 0
        /// The holds on the pages of the rows in view.
        let pageHolds = PageHolds<BridgeStorageRow>()
        /// How far core had moved the release on top when the table last
        /// scrolled for it.
        private var followedMoves: Int

        /// True while the coordinator sets the table's highlight, which is
        /// no person's change to the selection.
        var applyingSelection = false
        /// Runs the read of core's ids that the last Shift gesture or Select
        /// All started. A later gesture cancels it.
        let selectionRead = CancellableTaskSlot()
        /// Runs the arrow presses one at a time.
        let keyStep: KeyStep<ArrowPress>

        init(
            list: StorageList,
            selection: Binding<StorageListSelection>,
            sort: Binding<BridgeStorageSort>,
            inspectorPresented: Binding<Bool>,
            layout: Binding<StorageTableLayout>,
            storageManagerStore: StorageManagerStore,
            runner: StorageActionRunner,
            imageStore: ImageStore,
            downloadStore: DownloadStore,
            outboxStore: OutboxStore,
            bugReports: BugReports,
            appearance: HostedAppearance,
            home: LibraryHome,
            layoutDirection: LayoutDirection,
            counting commandCount: UnansweredCount?
        ) {
            self.commandCount = commandCount
            keyStep = KeyStep(counting: commandCount)
            self.list = list
            followedMoves = list.topRowMovedBy
            self.selection = selection
            self.sort = sort
            self.inspectorPresented = inspectorPresented
            self.layout = layout
            self.storageManagerStore = storageManagerStore
            self.runner = runner
            self.imageStore = imageStore
            self.downloadStore = downloadStore
            self.outboxStore = outboxStore
            self.bugReports = bugReports
            self.appearance = appearance
            self.home = home
            self.layoutDirection = layoutDirection
            table = StorageTable()
        }

        func update(
            list: StorageList,
            imageStore: ImageStore,
            downloadStore: DownloadStore,
            outboxStore: OutboxStore,
        ) {
            // A new list drops the arrow presses, which step through the old
            // list's order. The store drops the answers that a new list makes
            // stale.
            if list !== self.list {
                keyStep.drop()
                // Another order or filter keeps no row of the last one.
                followedMoves = list.topRowMovedBy
            }
            self.list = list
            // At its top too: a release that arrives above the first one
            // stays out of view.
            list.keepsTopRow = true
            self.imageStore = imageStore
            self.downloadStore = downloadStore
            self.outboxStore = outboxStore
        }

        /// Take the window's tone and accent and the library's home. Returns
        /// whether one of them changed, which the drawn cells must be redrawn
        /// for.
        func updateAppearance(
            _ appearance: HostedAppearance,
            home: LibraryHome
        ) -> Bool {
            let changed = appearance != self.appearance || home != self.home
            self.appearance = appearance
            self.home = home
            return changed
        }

        /// Makes `change` to the table's rows and keeps the release on top
        /// where it was, as releases come or go above it: `total` is how far
        /// core has moved that release in all. Core moves a release that is
        /// gone nowhere, so the table then keeps its scroll.
        func keepingTopRow(movedBy total: Int, _ change: () -> Void) {
            let top = table.uncoveredRect.minY
            let row = table.row(at: NSPoint(x: 0, y: top))
            // No row is on top of an empty table.
            let offset = row < 0 ? 0 : table.rect(ofRow: row).minY - top
            change()
            let moved = total - followedMoves
            followedMoves = total
            guard row >= 0, moved != 0,
                let clipView = table.enclosingScrollView?.contentView
            else { return }
            table.enclosingScrollView?
                .scrollVertically(
                    to: clipView.bounds.minY
                        + table.rect(ofRow: row + moved).minY
                        - offset - table.uncoveredRect.minY
                )
        }

        /// Detect a changed list generation or row count. Returns whether the
        /// table must reload.
        func syncRows(totalCount: Int, epoch: LoadEpoch) -> Bool {
            guard rootEpoch != epoch || rootCount != totalCount else {
                return false
            }
            rootEpoch = epoch
            rootCount = totalCount
            return true
        }

        func numberOfRows(in tableView: NSTableView) -> Int {
            rootCount
        }

        // MARK: Page holds

        /// Hold the pages of the rows in view as the table scrolls or is
        /// resized.
        func observeScrolling(of scrollView: NSScrollView) {
            scrollView.observeClipViewChanges(
                self,
                selector: #selector(clipViewMoved)
            )
            // Only the person's scrolls post this, not the table's own.
            NotificationCenter.default.addObserver(
                self,
                selector: #selector(personScrolled),
                name: NSScrollView.didLiveScrollNotification,
                object: scrollView
            )
        }

        @objc
        private func personScrolled() {
            keyStep.drop()
        }

        /// A scroll brings other rows into view, each highlighted when the
        /// kept ids name its release.
        @objc
        private func clipViewMoved() {
            holdRowsInView()
            applySelection(selection.wrappedValue.ids)
        }

        /// The list holds the page of each row in view; a row leaving the
        /// view lets its hold go. The rows change hands at once, so that each
        /// report of the rows on screen starts at the row on top.
        func holdRowsInView() {
            let inViewRect = table.uncoveredRect
            // The list sizes its window from the rows the table fits.
            list.fit(height: inViewRect.height, rowHeight: table.rowHeight)
            let range = table.rows(in: inViewRect)
            pageHolds.hold(
                Set(range.location..<(range.location + range.length)),
                of: list
            )
        }
    }
}

// MARK: - Sorting & selection

extension MacTable.Coordinator {
    func tableView(
        _ tableView: NSTableView,
        sortDescriptorsDidChange oldDescriptors: [NSSortDescriptor]
    ) {
        guard let descriptor = tableView.sortDescriptors.first,
            let key = descriptor.key,
            let field = sortField(forDescriptorKey: key)
        else {
            return
        }
        // Server-side sort: write the new `BridgeStorageSort` back through
        // the binding so the view's `rebuildList()` runs. The header
        // indicator already reflects the click.
        sort.wrappedValue = BridgeStorageSort(
            field: field,
            direction: descriptor.ascending ? .ascending : .descending
        )
    }

    /// Reflect the active `BridgeStorageSort` in the header indicator
    /// without re-triggering `sortDescriptorsDidChange` (set the array
    /// directly rather than mutating the column).
    func applySortIndicator(
        to tableView: NSTableView,
        sort: BridgeStorageSort
    ) {
        guard
            let column = StorageTableColumn.allCases.first(where: {
                $0.sortField == sort.field
            })
        else {
            logger.error(
                "Sort field \(String(describing: sort.field)) maps to no column"
            )
            return
        }
        tableView.showSortIndicator(
            key: column.rawValue,
            ascending: sort.direction == .ascending
        )
    }

    @objc
    func handleInspectorDoubleClick(_ sender: NSTableView) {
        let row =
            sender.clickedRow >= 0 ? sender.clickedRow : sender.selectedRow
        guard let releaseId = list.idAt(row) else {
            return
        }
        // The inspector is open for the release when core's answer shows
        // it, or when the selection is the release alone, which the answer
        // will show: a second double-click that comes before the answer
        // closes the inspector the first one opened.
        let sole =
            storageManagerStore.answered(for: selection.wrappedValue.ids)?
            .held?
            .sole?
            .releaseId
        let isOpenForRelease =
            inspectorPresented.wrappedValue
            && (sole == releaseId || selection.wrappedValue.ids == [releaseId])
        setInspectorPresented(!isOpenForRelease, releaseId: releaseId)
    }
}

// MARK: - Cell views

extension MacTable.Coordinator {
    func tableView(
        _ tableView: NSTableView,
        viewFor tableColumn: NSTableColumn?,
        row: Int
    ) -> NSView? {
        guard
            let tableColumn,
            let column = StorageTableColumn(
                rawValue: tableColumn.identifier.rawValue
            )
        else {
            logger.error(
                "No storage column for \(tableColumn?.identifier.rawValue ?? "nil")"
            )
            return nil
        }
        let cell = HostingTableCell.dequeue(
            from: tableView,
            identifier: tableColumn.identifier,
            owner: self
        )
        cell.host(content(forRow: row, column: column))
        return cell
    }

    func tableView(_: NSTableView, rowViewForRow row: Int) -> NSTableRowView? {
        BrowsedTableRowView(
            accent: appearance.accent,
            stripedRow: row,
            roundsSelection: true
        )
    }

    /// SwiftUI content for a cell, wrapped with the environment values the
    /// hosted cell views read at the leaf (`Artwork` needs `ImageStore`;
    /// the storage chip reads `DownloadStore`, `OutboxStore` and the library's
    /// home), and the window's tone and accent, which a hosted cell doesn't
    /// inherit.
    @ViewBuilder
    func content(
        forRow row: Int,
        column: StorageTableColumn
    ) -> some View {
        StorageListCell(list: list, position: row, column: column)
            .environment(imageStore)
            .environment(downloadStore)
            .environment(outboxStore)
            .environment(bugReports)
            .environment(\.libraryHome, home)
            .hostedAppearance(appearance)
    }

    // MARK: Context menu

    /// Opens bae's menu for the right click `event` on `row` of
    /// `tableView`, where the click happened. A click below the rows opens
    /// none.
    func showContextMenu(
        forRow row: Int,
        in tableView: NSTableView,
        at event: NSEvent
    ) {
        guard let window = tableView.window, let rowMenu = rowMenu(forRow: row)
        else { return }
        let menu = MacMenus.present(
            rowMenu.entries,
            over: window,
            at: .atClick(event),
            appearance: appearance,
            layoutDirection: layoutDirection
        )
        if let clickedId = rowMenu.readingFor, let menu {
            showOfferOnceAnswered(in: menu, inspecting: clickedId)
        }
    }

    /// The menu for a right click on `row`; `nil` below the rows, and on a
    /// row still loading.
    func rowMenu(forRow row: Int) -> RowMenu? {
        guard row >= 0 else { return nil }
        guard let clicked = list.row(at: row) else {
            logger.debug(
                "A right click on row \(row) opens no menu: the row is still loading"
            )
            return nil
        }
        let offer = menuOffer(forClicked: clicked)
        let entries = menuEntries(inspecting: clicked.id, offering: offer)
        if case .reading = offer {
            return RowMenu(entries: entries, readingFor: clicked.id)
        }
        return RowMenu(entries: entries, readingFor: nil)
    }

    /// The menu a right click on a row opens.
    struct RowMenu {
        let entries: [MacMenuEntry]
        /// The clicked release, while the menu says it is reading and waits
        /// for core's answer about the selection.
        let readingFor: String?
    }

    /// The menu's lines: *Inspect* for the clicked release, then what
    /// `offer` holds.
    private func menuEntries(
        inspecting clickedId: String,
        offering offer: MenuOffer
    ) -> [MacMenuEntry] {
        var entries: [MacMenuEntry] = [
            .item(
                MacMenuItem("Inspect") { [self] in
                    setInspectorPresented(true, releaseId: clickedId)
                }
            )
        ]
        switch offer {
        case .reading:
            entries += [.divider, .reading]
        case .nothing:
            break
        case .actions(let targets):
            entries += [.divider] + actionEntries(for: targets)
        }
        return entries
    }

    private func actionEntries(for targets: MenuTargets) -> [MacMenuEntry] {
        let releaseIds = targets.releaseIds

        // A release mid-transition (uploading, pinning, or becoming local) can't
        // start another storage action (those race the transition), so the only
        // action it offers is cancelling — in every tab. So does a release
        // whose move failed: cancelling ends the move. Core says whether any
        // target is one.
        if targets.cancelOnly {
            return [
                .item(
                    MacMenuItem("Cancel") { [runner] in
                        runner.cancelTransitions(releaseIds: releaseIds)
                    }
                )
            ]
        }
        var entries: [MacMenuEntry] = []
        for action in targets.actions {
            entries.append(
                .item(
                    MacMenuItem(verbatim: action.label(home: home)) {
                        [runner] in
                        runner.run(
                            action,
                            releaseIds: releaseIds,
                            naming: targets.naming
                        )
                    }
                )
            )
        }
        // Export (verbatim) and Save As (preset workup) are pure outputs that
        // change no state, so both are offered for every release regardless of
        // locality — not among the core-computed `storageActions`.
        entries.append(
            .item(
                MacMenuItem("Export…") { [runner] in
                    runner.export(releaseIds: releaseIds)
                }
            )
        )
        entries.append(
            .item(
                MacMenuItem("Save as…") { [runner] in
                    runner.saveAs(releaseIds: releaseIds)
                }
            )
        )
        return entries
    }

    /// If the clicked release is in the selection, act on the releases core
    /// answered for it; otherwise act on and select that release, with its
    /// own actions, from the row the table draws at the clicked position.
    private func menuOffer(
        forClicked clicked: BridgeStorageRow
    ) -> MenuOffer {
        if selection.wrappedValue.ids.contains(clicked.id) {
            guard
                let answer = storageManagerStore.answered(
                    for: selection.wrappedValue.ids
                )
            else { return .reading }
            return menuOffer(of: answer)
        }
        select { $0.select(clicked.id) }
        applySelection([clicked.id])
        return .actions(
            MenuTargets(
                releaseIds: [clicked.id],
                actions: clicked.release.storageActions,
                cancelOnly: clicked.cancelOnly,
                naming: .release(title: clicked.album.title)
            )
        )
    }

    /// The releases core says the list holds among the selected ones, with
    /// the storage actions it says they all allow, and nothing when it says
    /// the list holds none of them.
    private func menuOffer(of answer: BridgeStorageSelection) -> MenuOffer {
        guard let held = answer.held else { return .nothing }
        return .actions(
            MenuTargets(
                releaseIds: held.releaseIds,
                actions: held.actions,
                cancelOnly: held.cancelOnly,
                naming: held.sole.map {
                    .release(title: $0.albumTitle)
                } ?? .releases(count: held.releaseCount)
            )
        )
    }

    /// Shows the selection's actions in `menu`, which says it is reading,
    /// once core answers for the selection, unless the person closed it.
    private func showOfferOnceAnswered(
        in menu: MacMenuHandle,
        inspecting clickedId: String
    ) {
        guard menu.isOpen else { return }
        let answer = withObservationTracking {
            storageManagerStore.answered(for: selection.wrappedValue.ids)
        } onChange: { [weak self] in
            Task { @MainActor in
                self?.showOfferOnceAnswered(in: menu, inspecting: clickedId)
            }
        }
        guard let answer else { return }
        menu.update(
            menuEntries(
                inspecting: clickedId,
                offering: menuOffer(of: answer)
            )
        )
    }

    /// What a menu offers below *Inspect*.
    private enum MenuOffer {
        /// Core has not answered for the selection yet.
        case reading
        /// The list holds none of the selected releases.
        case nothing
        case actions(MenuTargets)
    }

    /// The releases a menu acts on, the storage actions they all allow,
    /// whether Cancel is the only action one of them offers, and how the Unpin
    /// alert names them.
    private struct MenuTargets {
        let releaseIds: [String]
        let actions: [BridgeReleaseStorageAction]
        let cancelOnly: Bool
        let naming: PendingUnpin.Naming
    }

    private func setInspectorPresented(
        _ presented: Bool,
        releaseId: String
    ) {
        select { $0.select(releaseId) }
        applySelection([releaseId])
        inspectorPresented.wrappedValue = presented
    }
}

/// The storage table, whose right click opens bae's menu in place of
/// AppKit's.
final class StorageTable: RowPickingTableView {
    weak var menus: MacTable.Coordinator?

    /// The part of the table in view that its header leaves uncovered.
    var uncoveredRect: NSRect {
        var rect = visibleRect
        if let clipView = enclosingScrollView?.contentView {
            let top = max(
                rect.minY,
                clipView.bounds.minY + clipView.contentInsets.top
            )
            rect.size.height = max(0, rect.maxY - top)
            rect.origin.y = top
        }
        return rect
    }

    override func menu(for event: NSEvent) -> NSMenu? {
        let row = row(at: convert(event.locationInWindow, from: nil))
        menus?.showContextMenu(forRow: row, in: self, at: event)
        return nil
    }
}

/// The storage table's header, whose right click opens bae's columns menu.
final class StorageTableHeader: MacTableHeader {
    weak var menus: MacTable.Coordinator?

    /// AppKit tracks a drag or a double-click of a column's edge inside this
    /// call, which returns once the person lets go. It does so because this
    /// class overrides the method: otherwise its gesture recognizers resize
    /// the column and report no end of a drag.
    override func mouseDown(with event: NSEvent) {
        super.mouseDown(with: event)
        menus?.finishEdgeResize()
    }

    override func menu(for event: NSEvent) -> NSMenu? {
        menus?.showColumnsMenu(in: self, at: event)
        return nil
    }
}
