import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// What the queue's table shows: the manual lane, the context lane under it
/// while the queue plays from one, and the notice under the context lane
/// when its read stopped.
struct QueueTableContent {
    let manual: QueueLane
    let context: QueueLane?
    let failure: (error: DisplayError, retry: () -> Void)?
}

/// What the person does in the table.
struct QueueTableActions {
    let onSkipTo: (String) -> Void
    /// Removes the entry `entryId` from the queue.
    let onRemove: @MainActor (String) async throws -> Void
    /// Move `entryId` to `position` among `lane`'s rows.
    let onReorder:
        @MainActor (
            _ entryId: String, _ lane: BridgeQueueLane, _ position: UInt64
        ) async throws -> Void
    /// Shows why a removal or a reorder failed.
    let onWriteFailed: @MainActor (any Error) -> Void
    let onInsertTracks: ([String], Int) -> Void
    /// Shows that a drop's items failed to load.
    let onDropFailed: @MainActor (DisplayError) -> Void
}

/// What the table's rows are drawn inside: the hover the rows share, where a
/// bug is reported, and the host's environment that each row installs.
struct QueueTableSurroundings {
    let rowHover: QueueRowHover
    let bugReporter: any BridgeBugReporter
    let hosted: HostedEnvironment
    let install: (AnyView) -> AnyView
}

/// The queue's lanes as the rows of one `NSTableView`, which scrolls them. The
/// table moves and removes rows on Core Animation, so a reorder or a removal
/// lays out once; its drop destination takes a reorder, a context track
/// dragged into the manual lane and tracks dragged from elsewhere in bae.
struct QueueTable: NSViewRepresentable {
    let content: QueueTableContent
    let actions: QueueTableActions
    let rowHover: QueueRowHover
    /// Tells the upcoming list how tall the table is.
    let fit: @MainActor (CGFloat) -> Void

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(\.listedTrackActions)
    private var listedTrackActions
    @Environment(BugReports.self)
    private var bugReports

    func makeCoordinator() -> QueueTableController {
        QueueTableController()
    }

    func makeNSView(context: Context) -> QueueScrollView {
        context.coordinator.scrollView
    }

    /// The table takes the room it is given and scrolls its rows: its fitting
    /// size is as tall as every row of a lane that counts the library.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: QueueScrollView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.width ?? 420,
            height: proposal.height ?? 400
        )
    }

    func updateNSView(_: QueueScrollView, context: Context) {
        let hosted = context.environment.hostedEnvironment
        let store = playbackStore
        let listed = listedTrackActions
        context.coordinator.update(
            content: content,
            actions: actions,
            fit: fit,
            inside: QueueTableSurroundings(
                rowHover: rowHover,
                bugReporter: bugReports,
                hosted: hosted,
                install: { view in
                    hosted.install(
                        on: AnyView(
                            view
                                .environment(store)
                                .environment(\.listedTrackActions, listed)
                        )
                    )
                }
            )
        )
    }
}

/// The scroll view of the queue's table, which tells its owner its height.
final class QueueScrollView: NSScrollView {
    var onHeight: ((CGFloat) -> Void)?
    private var reportedHeight: CGFloat?

    override init(frame: NSRect) {
        super.init(frame: frame)
        drawsBackground = false
        // No scroller: it only flashed as the pane animated in.
        hasVerticalScroller = false
        hasHorizontalScroller = false
        automaticallyAdjustsContentInsets = false
        contentInsets = NSEdgeInsets(
            top: 0,
            left: 0,
            bottom: ThemeSpace.related,
            right: 0
        )
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func layout() {
        super.layout()
        let height = contentView.bounds.height
        if height != reportedHeight {
            reportedHeight = height
            onHeight?(height)
        }
    }
}

/// The table, which tells its owner when a drag over it ends and when its
/// width changes.
final class QueueNSTableView: NSTableView {
    var onDragEnd: (() -> Void)?
    var onWidthChange: (() -> Void)?
    /// Hands off the row's drag to AppKit.
    lazy var startRowDrag:
        (NSDraggingItem, NSEvent, any NSDraggingSource) -> Void = {
            [unowned self] item, event, source in
            beginDraggingSession(with: [item], event: event, source: source)
        }

    override init(frame: NSRect) {
        super.init(frame: frame)
        let column = NSTableColumn(
            identifier: NSUserInterfaceItemIdentifier("queue")
        )
        column.resizingMask = .autoresizingMask
        column.minWidth = 10
        addTableColumn(column)
        headerView = nil
        style = .plain
        backgroundColor = .clear
        intercellSpacing = .zero
        selectionHighlightStyle = .none
        allowsTypeSelect = false
        focusRingType = .none
        columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        draggingDestinationFeedbackStyle = .none
        registerForDraggedTypes([
            .queueEntry, .string,
            NSPasteboard.PasteboardType("public.plain-text"),
        ])
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func setFrameSize(_ newSize: NSSize) {
        let width = frame.width
        super.setFrameSize(newSize)
        if frame.width != width { onWidthChange?() }
    }

    override func draggingExited(_ sender: NSDraggingInfo?) {
        super.draggingExited(sender)
        onDragEnd?()
    }

    override func draggingEnded(_ sender: NSDraggingInfo) {
        super.draggingEnded(sender)
        onDragEnd?()
    }
}

extension NSPasteboard.PasteboardType {
    /// A queue row dragged within the queue: its lane, entry, track and
    /// index in the lane.
    static let queueEntry = NSPasteboard.PasteboardType("fm.bae.queue-entry")
}

/// The hosting view of a row. It starts the drag of its row once the pointer
/// has moved past the click's slop, so a SwiftUI row that takes the click
/// still drags.
final class QueueRowHostingView: NSHostingView<AnyView> {
    var beginsDrag: ((NSEvent) -> Void)?
    private var pressedAt: NSPoint?
    private var pointerArea: NSTrackingArea?
    let hoverCell = QueueRowHover.Cell()
    private var pointerInside = false
    private var hover: (entry: String, state: QueueRowHover)?

    /// A reused cell follows the pointer with the entry it now shows.
    func trackHover(of entry: String?, in state: QueueRowHover?) {
        if hover?.entry == entry, hover?.state === state { return }
        if let entry, let state {
            if hover?.state !== state { hover?.state.exit(hoverCell) }
            hover = (entry, state)
            state.track(hoverCell, entryId: entry, pointerInside: pointerInside)
        }
        else {
            hover?.state.exit(hoverCell)
            hover = nil
        }
    }

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        guard pointerArea == nil else { return }
        let area = NSTrackingArea(
            rect: .zero,
            options: [
                .mouseEnteredAndExited, .activeInActiveApp, .inVisibleRect,
            ],
            owner: self
        )
        addTrackingArea(area)
        pointerArea = area
    }

    override func mouseEntered(with event: NSEvent) {
        super.mouseEntered(with: event)
        pointerInside = true
        hover?.state.enter(hoverCell)
    }

    override func mouseExited(with event: NSEvent) {
        super.mouseExited(with: event)
        pointerInside = false
        hover?.state.exit(hoverCell)
    }

    /// How far the pointer moves before a press is a drag: a click that
    /// wavers by a point or two stays a click.
    private static let slop: CGFloat = 4

    override func mouseDown(with event: NSEvent) {
        pressedAt = event.locationInWindow
        super.mouseDown(with: event)
    }

    override func mouseDragged(with event: NSEvent) {
        super.mouseDragged(with: event)
        guard let pressedAt else { return }
        let now = event.locationInWindow
        guard hypot(now.x - pressedAt.x, now.y - pressedAt.y) >= Self.slop
        else { return }
        self.pressedAt = nil
        beginsDrag?(event)
    }

    override func mouseUp(with event: NSEvent) {
        pressedAt = nil
        super.mouseUp(with: event)
    }
}

/// A table cell that draws one row's SwiftUI content.
final class QueueRowCell: NSTableCellView {
    static let identifier = NSUserInterfaceItemIdentifier("QueueRowCell")

    /// What the cell's content was last made from, so a change that leaves it
    /// the same runs no body.
    var shown: QueueRowShown?

    let host: QueueRowHostingView = {
        let view = QueueRowHostingView(rootView: AnyView(EmptyView()))
        view.sizingOptions = []
        view.safeAreaRegions = []
        view.autoresizingMask = [.width, .height]
        return view
    }()

    override init(frame: NSRect) {
        super.init(frame: frame)
        identifier = Self.identifier
        host.frame = bounds
        addSubview(host)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }
}

/// What a row's content is made from: what its kind of row shows, and the
/// host's installed values.
struct QueueRowShown: Hashable {
    enum Content: Hashable {
        /// A lane's heading.
        case header(
            lane: BridgeQueueLane,
            title: String?,
            hasClear: Bool,
            shuffled: Bool,
            hasShuffle: Bool
        )
        /// A lane's entry, once its list has read it.
        case entry(
            lane: BridgeQueueLane,
            source: Int,
            item: BridgeQueueEntry?,
            loadEpoch: LoadEpoch?
        )
        /// The notice that the context lane's read stopped.
        case failure(line: String?)
    }

    // periphery:ignore - compared by the synthesized Hashable to tell a changed
    // row, never read.
    let content: Content
    // periphery:ignore - compared by the synthesized Hashable to tell a changed
    // row, never read.
    /// Counts the changes of the host's values, which the content installs.
    let hostGeneration: Int
}
