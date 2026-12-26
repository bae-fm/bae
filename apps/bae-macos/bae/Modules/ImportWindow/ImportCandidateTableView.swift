import AppKit
import BaeKit
import BaeKitServices
import MacComponents
import SwiftUI

/// The import list's geometry in its table.
@MainActor
enum ImportCandidateTableLayout {
    /// The height of a row without a full text stack, including a row
    /// whose page is still loading.
    static let rowHeight = MacImportRow.coverPointSize + verticalPadding

    private static let verticalPadding = 2 * ThemeSpace.compact
    /// A row with its title, its artist and its state: the title's line,
    /// then two detail lines, a line space apart.
    private static let threeLineRowHeight: CGFloat = {
        guard let title = ThemeText.rowTitle.macOSLine,
            let detail = ThemeText.detail.macOSLine
        else {
            preconditionFailure(
                "the row title and detail text roles have no line height"
            )
        }
        return title + 2 * (ThemeSpace.line + detail) + verticalPadding
    }()

    static func height(for row: BridgeTriageRow) -> CGFloat {
        height(
            hasArtistLine: row.reading.album?.artistLine != nil,
            hasStateLine: row.live.status?.line != nil
        )
    }

    static func height(for row: BridgeInvalidCandidate) -> CGFloat {
        height(hasArtistLine: row.tags?.artist != nil, hasStateLine: true)
    }

    private static func height(
        hasArtistLine: Bool,
        hasStateLine: Bool
    ) -> CGFloat {
        hasArtistLine && hasStateLine ? threeLineRowHeight : rowHeight
    }
    /// A folder group's header row: the gap above its group, the 13 pt name's
    /// 16 pt line, and the gap below it.
    static let headerPadding = EdgeInsets(
        top: ThemeSpace.related,
        leading: 0,
        bottom: ThemeSpace.inline,
        trailing: 0
    )
    static let headerRowHeight: CGFloat =
        headerPadding.top + 16 + headerPadding.bottom
}

/// The import list's table. It keeps no selection of its own: what a person
/// does to its rows goes to core.
final class ImportCandidateTableView: RowPickingTableView {
    /// Runs when the table goes into a window or its window's scale changes,
    /// which sets the size the rows' covers decode at.
    var onBackingScaleChange: () -> Void = {}
    /// Whether the key press being handled asks for the row typed letters
    /// name, which leaves the table as it is until core answers.
    private var takesNoRow = false

    /// Take no row from AppKit for the key press being handled.
    func takeNoRowFromThisPress() {
        takesNoRow = true
    }

    override func keyDown(with event: NSEvent) {
        defer { takesNoRow = false }
        super.keyDown(with: event)
    }

    override func selectRowIndexes(
        _ indexes: IndexSet,
        byExtendingSelection extend: Bool
    ) {
        guard !takesNoRow else { return }
        super.selectRowIndexes(indexes, byExtendingSelection: extend)
    }

    override func scrollRowToVisible(_ row: Int) {
        guard !takesNoRow else { return }
        super.scrollRowToVisible(row)
    }
    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        onBackingScaleChange()
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        onBackingScaleChange()
    }
}

/// A folder group's header row.
final class ImportListGroupRowView: NSTableRowView {
    /// The header draws its own surface, inside its content.
    override func drawBackground(in dirtyRect: NSRect) {}
}

/// A table cell hosting one row of the import list. A reused cell takes the
/// row it is given now.
final class ImportListEntryCell: NSTableCellView {
    private var hosting: NSHostingView<ImportListEntryView>?
    /// The item the cell draws now.
    private(set) var shownItem: BridgeImportListItem?
    init(identifier: NSUserInterfaceItemIdentifier) {
        super.init(frame: .zero)
        self.identifier = identifier
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    /// Opens the row's menu for a screen reader's command for a menu, and
    /// answers whether one opened. The table's own element for a row takes
    /// no action, so the cell that fills the row takes the command.
    var openMenu: (@MainActor () -> Bool)?

    override func accessibilityPerformShowMenu() -> Bool {
        openMenu?() ?? super.accessibilityPerformShowMenu()
    }

    /// Draw `entry`.
    func show(_ entry: ImportListEntry) {
        shownItem = entry.item
        let root = ImportListEntryView(entry: entry)
        if let hosting {
            hosting.rootView = root
            return
        }
        let view = NSHostingView(rootView: root)
        // The row's height is the table's; the row fills it.
        view.sizingOptions = []
        view.frame = bounds
        view.autoresizingMask = [.width, .height]
        addSubview(view)
        hosting = view
    }
}
