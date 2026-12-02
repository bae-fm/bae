import AppKit
import BaeKit
import SwiftUI

/// What the grid's SwiftUI side gives its document: the slots, the columns
/// they stand in, and the views that draw them.
struct AlbumGridInput {
    let layout: AlbumGridLayout
    let metrics: AlbumGridMetrics
    /// Where core places the album the grid keeps on top.
    let albumPlace: (albumId: String, place: BridgeAlbumPlace)?
    /// The view that draws `cell`.
    let slot: (AlbumGridCell) -> AnyView
    /// A click on the space around the cards.
    let onBackgroundClick: () -> Void
    /// The Esc key, which returns whether it did anything.
    let onEscape: () -> Bool
}

/// The scroll view's document: the grid's slots. Its layout pass is the one
/// moment the grid changes anything the person sees: it measures the rows,
/// places the anchor, and sets the document's height, every slot's frame and
/// the scroll offset in one call, so that one frame shows all of them.
///
/// An animated change moves the slots between the frames they had and the
/// frames the new rows give them, lifted by the shift that keeps the anchor
/// where it is on screen, on a spring that a `MotionClock` runs; the scroll
/// offset stays where it is until the animation ends.
final class AlbumGridDocumentView: NSView {
    override var isFlipped: Bool { true }

    weak var viewport: AlbumGridViewport?
    let clock: MotionClock
    private let probes = AlbumGridRowProbes()
    var input: AlbumGridInput?
    var hosted: HostedEnvironment?
    /// Counts the inputs the grid took, so that each slot's view is drawn
    /// again once.
    private var inputCount = 0
    private var drawnInput = -1
    var slots: [AlbumGridCell.Identity: AlbumGridSlotView] = [:]
    /// The shadow of each detail panel, under every slot.
    var panelShadows: [AlbumGridCell.Identity: AlbumGridShadowView] = [:]
    /// An animated change that has begun and not reached the rows yet.
    var pending: AlbumGridPendingMotion?
    var armed = false
    var motion: AlbumGridMotion?
    /// Whether the motion's first frame is next, which shows the places the
    /// slots started from.
    var motionStarted = false
    /// A detail's motion showed its first frame: the first pass of a motion
    /// builds and lays out the slots it needs, which can take longer than a
    /// frame, so the spring begins at the frame after it.
    private var motionBegins = false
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
        if pending != nil {
            armed = true
        }
        needsLayout = true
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
            shift: viewport.shift(visibleHeight: viewport.visibleHeight),
            shown: slots.mapValues(\.frame)
        )
        armed = false
        clock.refresh()
    }

    /// The change that began the animated change has reached the rows.
    func armMotion() {
        if pending != nil {
            armed = true
        }
    }

    func tick() {
        needsLayout = true
        #if DEBUG
            let began = CACurrentMediaTime()
            defer { MotionRecorder.shared?.tick(began: began) }
        #endif
        layoutSubtreeIfNeeded()
    }

    // MARK: Layout pass

    override func layout() {
        #if DEBUG
            let began = CACurrentMediaTime()
        #endif
        super.layout()
        guard let viewport, let input, let scrollView = enclosingScrollView,
            !viewport.awaitsInput
        else { return }
        let clip = scrollView.contentView
        let size = clip.bounds.size
        let metrics = input.metrics

        viewport.showing(height: size.height, clipOffset: clip.bounds.origin.y)
        probes.measure(
            &viewport.heights,
            cardWidth: metrics.cardWidth,
            hosted: hosted
        )
        let rows = AlbumGridRows(
            layout: input.layout,
            metrics: metrics,
            heights: viewport.heights
        )
        viewport.lay(rows, of: input.layout, albumPlace: input.albumPlace)

        beginPendingMotion(
            rows: rows,
            input: input,
            viewport: viewport,
            visibleHeight: size.height
        )
        let reached = progress(viewport)
        viewport.layoutPass(
            scrollView: scrollView,
            document: self,
            metrics: metrics
        ) { placed, shift in
            place(
                rows: rows,
                input: input,
                placed: placed,
                shift: shift,
                reached: reached
            )
        }
        #if DEBUG
            recordAndAnnounce(hasRows: rows != nil, began: began)
        #endif
    }

    /// Starts the animated change that waits for its rows, once they have
    /// arrived, or ends it when they moved nothing.
    private func beginPendingMotion(
        rows: AlbumGridRows?,
        input: AlbumGridInput,
        viewport: AlbumGridViewport,
        visibleHeight: CGFloat
    ) {
        guard let pending, armed else { return }
        self.pending = nil
        armed = false
        if let rows,
            pending.rows?.rows != rows.rows
                || pending.metrics?.leadingInset != input.metrics.leadingInset
        {
            startMotion(
                pending,
                rows: rows,
                input: input,
                viewport: viewport,
                visibleHeight: visibleHeight
            )
        }
        else if motion == nil {
            viewport.endMotion()
        }
    }

    /// How far the running animated change has come, 1 with none; ends it
    /// once its spring has settled.
    private func progress(_ viewport: AlbumGridViewport) -> CGFloat {
        guard var current = motion else { return 1 }
        if motionStarted {
            motionStarted = false
            // A detail's motion begins with this frame; the pane's began
            // with the pane's own first frame, which this frame may follow.
            if current.kind == .detail {
                motionBegins = true
                return 0
            }
        }
        if motionBegins {
            motionBegins = false
            if current.kind == .detail {
                current = current.begun(at: clock.time)
                motion = current
                return 0
            }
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
            rows.map { $0.slots(of: input.layout, in: placed.builtSpan) } ?? []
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
                metrics: input.metrics,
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
        guard let hosted else { return view }
        return hosted.install(on: view)
    }
}
