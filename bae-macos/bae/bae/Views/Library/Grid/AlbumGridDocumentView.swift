import AppKit
import BaeKit
import SwiftUI

/// What the grid's SwiftUI side gives its document: the slots at any column
/// count, the views that draw them, and the heading above them. The grid's
/// AppKit view works out the columns from its own width.
struct AlbumGridInput {
    /// The grid's slots at a column count, from the list as the grid's view
    /// read it.
    let layout: (_ columnCount: Int) -> AlbumGridLayout
    /// Whether the columns span the grid's whole width, not the capped column.
    let fullWidth: Bool
    /// What the library's heading above the grid shows, nil for a grid with
    /// no heading.
    let heading: LibraryHeadingContent?
    /// Where core places the album the grid keeps on top.
    let albumPlace: (card: AlbumGridCard, place: BridgeAlbumPlace)?
    /// The view that draws `cell`.
    let slot: (AlbumGridCell) -> AnyView
    /// A click on the space around the cards.
    let onBackgroundClick: () -> Void
    /// The Esc key, which returns whether it did anything.
    let onEscape: () -> Bool
}

/// The scroll view's document: the grid's slots. Its pass (`pass`), which the
/// grid's view runs as its layout pass, is the one moment the grid changes
/// anything the person sees: it measures the rows, places the anchor, and
/// sets the heading's collapse, the document's height, every slot's frame and
/// the scroll offset in one call, so that one frame shows all of them.
///
/// An animated change moves the slots between the frames they had and the
/// frames the new rows give them, lifted by the shift that keeps the anchor
/// where it is on screen, and the heading between the collapse it had and
/// the one the change ends at, on a spring that a `MotionClock` runs; the
/// scroll offset stays where it is until the animation ends.
final class AlbumGridDocumentView: NSView {
    override var isFlipped: Bool { true }

    weak var viewport: AlbumGridViewport?
    /// The grid's view, which places the heading and this document's scroll
    /// view, and runs the pass.
    weak var gridView: AlbumGridNSView?
    let clock: MotionClock
    private let probes = AlbumGridRowProbes()
    var input: AlbumGridInput?
    var hosted: HostedEnvironment?
    /// The recorder of the window's motion, when a test made one, to which
    /// the grid reports each pass, and a sample at each display frame.
    var recorder: MotionRecorderHandle? {
        didSet {
            #if DEBUG
                if recorder !== oldValue { sampleWhileShown(after: oldValue) }
            #endif
        }
    }
    /// Counts the inputs the grid took, so that each slot's view is drawn
    /// again once.
    private var inputCount = 0
    private var drawnInput = -1
    /// The slots of the last input at the last column count.
    private var built: (input: Int, layout: AlbumGridLayout)?
    /// Whether the side pane was open, or opening, at the last pass.
    private var paneShown: Bool?
    var slots: [AlbumGridCell.Identity: AlbumGridSlotView] = [:]
    /// The shadow of each detail panel, under every slot.
    var panelShadows: [AlbumGridCell.Identity: AlbumGridShadowView] = [:]
    /// An animated change that has begun and not reached the rows yet.
    var pending: AlbumGridPendingMotion?
    var motion: AlbumGridMotion?
    /// A detail's motion shows the places the slots started from in its
    /// first pass, and its spring begins at the frame after it.
    var lateStart = LateStart()
    #if DEBUG
        /// The grid has shown its first rows, which a UI test waits for.
        var announcedReady = false
        /// The display link that samples the grid for the recorder at each
        /// display frame, while the grid is in a window.
        var sampler: CADisplayLink?
    #endif

    init(clock: MotionClock) {
        self.clock = clock
        super.init(frame: .zero)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Takes what the grid draws next; the next layout pass draws it.
    func take(_ input: AlbumGridInput, hosted: HostedEnvironment) {
        self.input = input
        self.hosted = hosted
        viewport?.inputArrived()
        inputCount += 1
        pending?.armed = true
        gridView?.needsLayout = true
    }

    #if DEBUG
        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            sampleWhileShown(after: recorder)
        }
    #endif

    override func mouseDown(with event: NSEvent) {
        input?.onBackgroundClick()
    }

    // MARK: Motion

    /// An animated change of `kind` begins: the slots as they stand are
    /// where it starts from.
    func beginMotion(_ kind: AlbumGridMotion.Kind) {
        guard pending == nil, let viewport else { return }
        pending = AlbumGridPendingMotion(
            kind: kind,
            rows: viewport.rows,
            layout: viewport.layout,
            metrics: viewport.metrics,
            shift: viewport.shift(),
            shown: slots.mapValues(\.frame),
            heading: viewport.drawnHeading
        )
        clock.refresh()
    }

    /// The change that began the animated change has reached the rows.
    func armMotion() {
        pending?.armed = true
    }

    /// A tick of the clock at `time` lays the grid out at it. The first tick
    /// after a motion's first layout begins the motion's spring at the
    /// tick's time; the pane's motion begins with the pane's own first tick.
    func tick(at time: CFTimeInterval) {
        if lateStart.frameCame(), let current = motion, current.kind != .pane {
            motion = current.begun(at: time)
        }
        gridView?.needsLayout = true
        gridView?.layoutSubtreeIfNeeded()
    }

    // MARK: Layout pass

    /// The grid's pass, in the grid view's layout pass: `area` is the grid's
    /// area with the heading at its top, `metrics` the columns of the width
    /// the grid has once the side pane comes to rest, `paneShown` whether
    /// the pane is open or opening, and `placeHeading` places the heading at
    /// a collapse and an inset, and the scroll view under it.
    func pass(
        area: AlbumGridArea,
        metrics: AlbumGridMetrics,
        paneShown: Bool,
        placeHeading: (_ collapse: CGFloat, _ inset: CGFloat) -> Void
    ) {
        guard let viewport, let input, let scrollView = enclosingScrollView,
            !viewport.awaitsInput
        else { return }
        // A pass that waits for its input lays nothing out, so the pane's
        // toggle in that time starts its motion in the first pass that does.
        let paneMoves = self.paneShown.map { $0 != paneShown } ?? false
        self.paneShown = paneShown
        let fit = AlbumGridFit(metrics: metrics) { columns in
            layout(of: input, columnCount: columns)
        }

        viewport.area = area
        probes.measure(
            &viewport.heights,
            cardWidth: metrics.cardWidth,
            hosted: hosted
        )
        let rows = AlbumGridRows(fit: fit, heights: viewport.heights)
        beginColumnChange(paneMoves: paneMoves, to: metrics, in: viewport)
        viewport.lay(rows, of: fit.layout, albumPlace: input.albumPlace)

        beginPendingMotion(rows: rows, fit: fit, viewport: viewport)
        let reached = progress(viewport)
        viewport.layoutPass(
            scrollView: scrollView,
            document: self,
            metrics: metrics,
            placeHeading: { settled in
                let standing = heading(
                    settled: settled,
                    inset: metrics.leadingInset,
                    reached: reached
                )
                placeHeading(standing.collapse, standing.inset)
                return standing
            },
            placeSlots: { placed, shift in
                place(
                    rows.map { $0.slots(of: fit.layout, in: placed.builtSpan) }
                        ?? [],
                    metrics: metrics,
                    input: input,
                    shift: shift,
                    reached: reached
                )
            }
        )
        #if DEBUG
            recordAndAnnounce(hasRows: rows != nil)
        #endif
    }

    /// Starts the animated change that waits for its rows, once they have
    /// arrived, or ends it when they moved nothing.
    private func beginPendingMotion(
        rows: AlbumGridRows?,
        fit: AlbumGridFit,
        viewport: AlbumGridViewport
    ) {
        guard let pending, pending.armed else { return }
        self.pending = nil
        if let rows,
            pending.rows != rows
                || pending.metrics?.leadingInset != fit.metrics.leadingInset
        {
            startMotion(
                pending,
                rows: rows,
                fit: fit,
                viewport: viewport
            )
        }
        else if motion == nil {
            viewport.endMotion()
        }
    }

    /// How far the running animated change has come, 1 with none; ends it
    /// once its spring has settled.
    private func progress(_ viewport: AlbumGridViewport) -> CGFloat {
        guard let current = motion else { return 1 }
        // A detail's motion begins with the tick after this layout; the
        // pane's began with the pane's own first frame, which this frame may
        // follow. Until that tick, no pass moves the slots.
        let firstLayout = lateStart.layoutRan()
        if current.kind != .pane, firstLayout || lateStart.awaitsFrame {
            return 0
        }
        // The pane's motion ends with the window's pane track, which the
        // window may begin after this motion did; a detail's own spring ends
        // by its own time.
        let settled =
            current.kind == .pane
            ? clock.paneTrack == nil : current.isSettled(at: clock.time)
        if settled {
            motion = nil
            clock.stopFollowing(self)
            viewport.endMotion()
            return 1
        }
        // The pane's motion is the share the window placed the pane at.
        if current.kind == .pane, let applied = clock.appliedPaneShare,
            current.track.to != current.track.from
        {
            return CGFloat(
                (applied - current.track.from)
                    / (current.track.to - current.track.from)
            )
        }
        return current.reached(at: clock.time)
    }

    /// Builds the slots `built` and puts each at its frame: where the rows
    /// put it, or while an animated change runs, the place between where it
    /// stood and there that the change has reached.
    private func place(
        _ built: [AlbumGridRows.Slot],
        metrics: AlbumGridMetrics,
        input: AlbumGridInput,
        shift: CGFloat,
        reached: CGFloat
    ) {
        let redraw = drawnInput != inputCount
        drawnInput = inputCount
        var kept: Set<AlbumGridCell.Identity> = []
        for slot in built {
            kept.insert(slot.id)
            let view: AlbumGridSlotView
            if let existing = slots[slot.id] {
                view = existing
                if redraw {
                    view.rootView = root(
                        input.slot(slot.cell),
                        metrics: metrics,
                        in: slot.cell.isDetail ? view : nil
                    )
                }
            }
            else {
                view = newSlot(for: slot, metrics: metrics, input: input)
                slots[slot.id] = view
                addSubview(view)
            }
            let to = documentFrame(
                slot.frame,
                metrics: metrics,
                shift: shift
            )
            view.contentWidth = slot.cell.spansRow ? to.width : nil
            view.reveal?.fullHeight = to.height
            if let motion {
                let moved = motion.frame(of: slot.id, at: to, reached: reached)
                view.frame = moved.frame
                view.alphaValue = moved.opacity
            }
            else {
                view.frame = to
                view.alphaValue = 1
            }
        }
        for (id, view) in slots where !kept.contains(id) {
            if let motion, id.isDetail, let before = motion.from[id] {
                let leaving = motion.leavingFrame(
                    of: before,
                    reached: reached,
                    shift: shift
                )
                view.frame = leaving.frame
                view.alphaValue = leaving.opacity
            }
            else {
                view.removeFromSuperview()
                slots[id] = nil
            }
        }
        placeShadow()
    }
}

extension AlbumGridDocumentView {
    /// A view for `slot`.
    private func newSlot(
        for slot: AlbumGridRows.Slot,
        metrics: AlbumGridMetrics,
        input: AlbumGridInput
    ) -> AlbumGridSlotView {
        let cell = slot.cell
        let view = AlbumGridSlotView(root: AnyView(EmptyView()))
        // The detail's slot takes a reveal before its view can report the
        // panel's frame into it.
        if cell.isDetail {
            view.reveal = AlbumGridDetailReveal(fullHeight: slot.frame.height)
            view.onPanelFrame = { [weak self] in self?.placeShadow() }
        }
        view.rootView = root(
            input.slot(cell),
            metrics: metrics,
            in: cell.isDetail ? view : nil
        )
        return view
    }

    /// `view` in the grid's environment, its cards decoding their covers at
    /// the side `metrics` gives them, which the root keeps while a resize
    /// changes the slot's frame. A detail's slot also takes the frame its
    /// panel reports.
    private func root(
        _ view: AnyView,
        metrics: AlbumGridMetrics,
        in detail: AlbumGridSlotView?
    ) -> AnyView {
        let cards = view.environment(\.albumCoverDecodeSide, metrics.coverSide)
        return hosted.installed(
            on: detail.map { AnyView($0.reportingFrame(of: AnyView(cards))) }
                ?? AnyView(cards)
        )
    }
}

extension AlbumGridDocumentView {
    /// The slots of `input` at `columnCount` columns: the ones the last pass
    /// built, while the input and the column count stay.
    private func layout(of input: AlbumGridInput, columnCount: Int)
        -> AlbumGridLayout
    {
        if let built, built.input == inputCount,
            built.layout.shape.columnCount == columnCount
        {
            return built.layout
        }
        let layout = input.layout(columnCount)
        built = (inputCount, layout)
        return layout
    }

    /// Starts the motion of a change of the columns' width: the side pane's,
    /// when the pane starts to move, else the grid's own spring when the
    /// width crosses a column count. While the pane moves, its own motion
    /// carries the change.
    private func beginColumnChange(
        paneMoves: Bool,
        to metrics: AlbumGridMetrics,
        in viewport: AlbumGridViewport
    ) {
        guard pending == nil, viewport.rows != nil, let old = viewport.metrics
        else { return }
        if paneMoves {
            viewport.paneMoves()
        }
        else if clock.paneTrack == nil, old.columnCount != metrics.columnCount {
            viewport.widthMoves(.own)
        }
    }
}
