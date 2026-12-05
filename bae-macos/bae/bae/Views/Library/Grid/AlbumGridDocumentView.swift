import AppKit
import BaeKit
import SwiftUI

/// What the grid's SwiftUI side gives its document: the slots, the columns
/// they stand in, the views that draw them, and the heading above them.
struct AlbumGridInput {
    let fit: AlbumGridFit
    /// The library's heading above the grid, collapsed by the share it is
    /// given, 0 at its full size and 1 collapsed.
    let heading: (CGFloat) -> AnyView
    /// Where core places the album the grid keeps on top.
    let albumPlace: (albumId: String, place: BridgeAlbumPlace)?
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
    /// The recorder of the window's motion, when a test made one.
    var recorder: MotionRecorderHandle?
    /// Counts the inputs the grid took, so that each slot's view is drawn
    /// again once.
    private var inputCount = 0
    private var drawnInput = -1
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
        #if DEBUG
            let began = CACurrentMediaTime()
            defer { recorder?.tick(began: began) }
        #endif
        if lateStart.frameCame(), let current = motion, current.kind != .pane {
            motion = current.begun(at: time)
        }
        gridView?.needsLayout = true
        gridView?.layoutSubtreeIfNeeded()
    }

    // MARK: Layout pass

    /// The grid's pass, in the grid view's layout pass: `area` is the grid's
    /// area with the heading at its top, and `placeHeading` places the
    /// heading at a collapse and an inset, and the scroll view under it.
    func pass(
        area: AlbumGridArea,
        placeHeading: (_ collapse: CGFloat, _ inset: CGFloat) -> Void
    ) {
        #if DEBUG
            let began = CACurrentMediaTime()
        #endif
        guard let viewport, let input, let scrollView = enclosingScrollView,
            !viewport.awaitsInput
        else { return }
        let metrics = input.fit.metrics

        viewport.area = area
        probes.measure(
            &viewport.heights,
            cardWidth: metrics.cardWidth,
            hosted: hosted
        )
        let rows = AlbumGridRows(fit: input.fit, heights: viewport.heights)
        // A new column count moves the cards on the spring from where they
        // stand, also while an earlier motion still runs. While the side pane
        // moves, its own motion carries the column change.
        if pending == nil, clock.paneTrack == nil, viewport.animatesChanges,
            viewport.rows != nil, let old = viewport.metrics,
            old.columnCount != metrics.columnCount
        {
            viewport.animated(.own, armed: true) {}
        }
        viewport.lay(rows, of: input.fit.layout, albumPlace: input.albumPlace)

        beginPendingMotion(rows: rows, input: input, viewport: viewport)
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
                    rows: rows,
                    input: input,
                    placed: placed,
                    shift: shift,
                    reached: reached
                )
            }
        )
        #if DEBUG
            recordAndAnnounce(hasRows: rows != nil, began: began)
        #endif
    }

    /// Starts the animated change that waits for its rows, once they have
    /// arrived, or ends it when they moved nothing.
    private func beginPendingMotion(
        rows: AlbumGridRows?,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) {
        guard let pending, pending.armed else { return }
        self.pending = nil
        if let rows,
            pending.rows != rows
                || pending.metrics?.leadingInset
                    != input.fit.metrics.leadingInset
        {
            startMotion(
                pending,
                rows: rows,
                input: input,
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

    /// Builds the slots in `placed`'s span and puts each at its frame:
    /// where the rows put it, or while an animated change runs, the place
    /// between where it stood and there that the change has reached.
    private func place(
        rows: AlbumGridRows?,
        input: AlbumGridInput,
        placed: AlbumGridPlaced,
        shift: CGFloat,
        reached: CGFloat
    ) {
        let redraw = drawnInput != inputCount
        drawnInput = inputCount
        var kept: Set<AlbumGridCell.Identity> = []
        let built =
            rows.map { $0.slots(of: input.fit.layout, in: placed.builtSpan) }
            ?? []
        for slot in built {
            kept.insert(slot.id)
            let view: AlbumGridSlotView
            if let existing = slots[slot.id] {
                view = existing
                if redraw {
                    view.rootView = root(input.slot(slot.cell))
                }
            }
            else {
                view = AlbumGridSlotView(root: root(input.slot(slot.cell)))
                slots[slot.id] = view
                addSubview(view)
            }
            let to = documentFrame(
                slot.frame,
                metrics: input.fit.metrics,
                shift: shift
            )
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

    private func root(_ view: AnyView) -> AnyView {
        hosted.installed(on: view)
    }
}
