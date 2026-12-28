import AlbumTracks
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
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
    /// Move `entryId` to `gap` among its lane's rows.
    let onReorder:
        @MainActor (
            _ entryId: String, _ gap: BridgeQueueGap
        ) async throws -> Void
    /// Shows why a removal or a reorder failed.
    let onWriteFailed: @MainActor (any Error) -> Void
    let onInsertTracks: ([String], Int) -> Void
    /// Shows that a drop's items failed to load.
    let onDropFailed: @MainActor (DisplayError) -> Void
}

/// The bug reporter and the host environment the table gives its rows.
struct QueueTableSurroundings {
    let bugReporter: BugReports
    /// Where the table's removals and reorders count.
    let commandCount: UnansweredCount?
    let hosted: HostedEnvironment
    let displayScale: CGFloat
    let reducesMotion: Bool
    let install: (AnyView) -> AnyView
}

/// The queue's lanes as the rows of one `NSTableView`, which scrolls them. A
/// change of the rows moves each from its old place on a Core Animation spring,
/// so a reorder or a removal lays out once. The table's drop destination takes
/// a reorder, a context track dragged into the manual lane and tracks dragged
/// from elsewhere in bae.
struct QueueTable: NSViewRepresentable {
    let content: QueueTableContent
    let actions: QueueTableActions
    /// Tells the upcoming list how tall the table is.
    let fit: @MainActor (CGFloat) -> Void
    /// Tells the upcoming list the first of its tracks that the table can keep
    /// in place, and whether the table keeps it.
    let keep: @MainActor (QueueTopTrack) -> Void

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(\.listedTrackActions)
    private var listedTrackActions
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.accessibilityReduceMotion)
    private var reduceMotion
    @Environment(\.trackSaves)
    private var trackSaves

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

    static func dismantleNSView(
        _: QueueScrollView,
        coordinator: QueueTableController
    ) {
        coordinator.releasePages()
    }

    func updateNSView(_: QueueScrollView, context: Context) {
        let hosted = context.environment.hostedEnvironment
        // A detached cell reports 1× until AppKit puts it back in the
        // window. Its art uses the table's scale throughout reuse.
        let displayScale = context.environment.displayScale
        let store = playbackStore
        let listed = listedTrackActions
        let saves = trackSaves
        context.coordinator.update(
            content: content,
            actions: actions,
            fit: fit,
            keep: keep,
            inside: QueueTableSurroundings(
                bugReporter: bugReports,
                commandCount: context.environment.commandCount,
                hosted: hosted,
                displayScale: displayScale,
                reducesMotion: reduceMotion,
                install: { view in
                    hosted.install(
                        on: AnyView(
                            view
                                .environment(store)
                                .environment(\.displayScale, displayScale)
                                .environment(\.listedTrackActions, listed)
                                .environment(\.trackSaves, saves)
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

/// The table, which tells its owner when a drag over it ends.
final class QueueNSTableView: NSTableView {
    var onDragEnd: (() -> Void)?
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

    /// The row under the drag's pointer and the share of it above the
    /// pointer, nil below the last row.
    func rowUnderPointer(
        of info: NSDraggingInfo
    ) -> BridgeQueueRowUnderPointer? {
        let point = convert(info.draggingLocation, from: nil)
        let row = row(at: point)
        guard row >= 0 else { return nil }
        let rect = rect(ofRow: row)
        return BridgeQueueRowUnderPointer(
            row: UInt32(row),
            shareAbove: (point.y - rect.minY) / rect.height
        )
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
    /// A queue row dragged within the queue: its lane, entry and track.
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
    private var hover: QueueRowHover?

    /// A cell can switch between a heading, a placeholder and a track
    /// while the pointer stays inside it.
    func trackHover(in state: QueueRowHover?) {
        guard hover !== state else { return }
        hover?.exit(hoverCell)
        hover = state
        if pointerInside { state?.enter(hoverCell) }
    }

    func setPointerInside(_ inside: Bool) {
        pointerInside = inside
        if inside {
            hover?.enter(hoverCell)
        }
        else {
            hover?.exit(hoverCell)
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
        setPointerInside(true)
    }

    override func mouseExited(with event: NSEvent) {
        super.mouseExited(with: event)
        setPointerInside(false)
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
        case entry(lane: BridgeQueueLane, item: BridgeQueueEntry?)
        /// The notice that the context lane's read stopped.
        case failure(line: String?)
    }

    let content: Content
    // periphery:ignore - compared by the synthesized Hashable to tell a changed
    // row, never read.
    /// Counts the changes of the host's values, which the content installs.
    let hostGeneration: Int
}
