import AppKit
import BaeKit
import SwiftUI

/// What the grid's SwiftUI side gives its document: the slots at any column
/// count, what each card shows and the views that draw the other slots, and
/// the heading above them. The grid's AppKit view works out the columns from
/// its own width.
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
    /// What the tile of an album's `cell` shows, but for `hover`, which the
    /// grid sets for the tile under the pointer, and what it does with its
    /// input; nil for any other cell, or a position whose row the list does
    /// not hold.
    let card:
        (AlbumGridCell) -> (
            props: MacAlbumTile.Props, actions: MacAlbumTile.Actions
        )?
    /// The view that draws a heading's, a filler's or the detail's `cell`.
    let slot: (AlbumGridCell) -> AnyView
    /// The list the cells are read from, whose pages the grid holds.
    let list: AlbumList
    /// The multi-selection, which tints the cards of its albums.
    let selection: AlbumGridSelection
    /// The store the cards' covers come from.
    let images: ImageStore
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
/// An animated change of the grid's own lays the grid out once, where the
/// change ends, and moves each slot, the heading and the scroll view from
/// where they stood on additive Core Animation springs
/// (`AlbumGridSpringMotion`), so no frame of the motion lays the grid out.
/// The side pane's motion moves the slots between the frames they had and
/// the frames the new rows give them on every frame of the pane's spring,
/// which a `MotionClock` runs, lifted by the shift that keeps the anchor
/// where it is on screen while the scroll offset stays where it is.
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
    var slots: [AlbumGridCell.Identity: AlbumGridBuiltSlot] = [:]
    /// The colours the cards draw in, from the environment the grid is
    /// drawn in.
    var cardColors: AlbumCardColors? {
        didSet {
            guard cardColors != oldValue else { return }
            for card in cards.values {
                card.colors = cardColors
            }
        }
    }
    let pageHolds = AlbumGridPageHolds()
    /// The ⋯ button of the card under the pointer.
    let moreMenu = AlbumGridMoreMenu()
    /// Whether the cards' tints follow the selection's next change.
    var followsSelection = false
    /// The shadow of each detail panel, under every slot.
    var panelShadows: [AlbumGridCell.Identity: AlbumGridShadowView] = [:]
    /// An animated change that has begun and not reached the rows yet.
    var pending: AlbumGridPendingMotion?
    /// The side pane's motion of the slots, while the pane moves.
    var motion: AlbumGridMotion?
    /// The grid's own changes whose springs run, oldest first.
    var springs: [AlbumGridSpringMotion] = []
    var nextSpringId = 0
    /// The change of the grid's own that the running pass starts.
    var start: AlbumGridSpringStart?
    /// The slots the last pass built.
    var builtIds: Set<AlbumGridCell.Identity> = []
    /// Where the grid reports a bug in its own bookkeeping, from the
    /// environment the grid is drawn in.
    var bugReporter: (any BridgeBugReporter)?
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
        moreMenu.onClose = { [weak self] in self?.hoverWherePointerIs() }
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

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        // A grid out of every window shows no card, and holds no page; the
        // next pass holds the pages again.
        if window == nil {
            pageHolds.releaseAll()
        }
        #if DEBUG
            sampleWhileShown(after: recorder)
        #endif
    }

    override func mouseDown(with event: NSEvent) {
        input?.onBackgroundClick()
    }

    // MARK: Layout pass

    /// The grid's pass, in the grid view's layout pass: `area` is the grid's
    /// area with the heading at its top, `metrics` the columns of the width
    /// the grid has once the side pane comes to rest, `paneShown` whether
    /// the pane is open or opening, `edges` the heading's and the scroll
    /// view's layers, which a change of the grid's own moves with the
    /// slots, and `placeHeading` places the heading at a collapse and an
    /// inset, and the scroll view under it.
    func pass(
        area: AlbumGridArea,
        metrics: AlbumGridMetrics,
        paneShown: Bool,
        edges edgeLayers: [CALayer],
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
        // Where the heading and the scroll view stand before a change of
        // the grid's own moves them.
        let edges =
            start == nil ? [] : edgeLayers.map(AlbumGridLayerPlace.init)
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
                if let rows, let old = start?.old {
                    start?.scrolled = placed.offset - old.offset
                    start?.ends = ends(of: rows, fit: fit, near: placed)
                }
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
        if let start {
            self.start = nil
            startSprings(start, edges: edges)
        }
        #if DEBUG
            recordAndAnnounce(hasRows: rows != nil, reached: reached)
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
        viewport.motionStarted()
        guard let rows,
            pending.rows != rows
                || pending.metrics?.leadingInset != fit.metrics.leadingInset
        else {
            if motion == nil {
                viewport.paneMotionEnded()
            }
            return
        }
        switch pending.kind {
        case .pane:
            startMotion(pending, rows: rows, fit: fit, viewport: viewport)
        case .own:
            // A change of the grid's own takes the slots on from where the
            // side pane's motion has them, and sets the scroll offset now.
            if motion != nil {
                motion = nil
                clock.stopFollowing(self)
                viewport.paneMotionEnded()
            }
            start = AlbumGridSpringStart(old: pending)
        }
    }

    /// How far the side pane's motion has come, 1 with none; ends it once
    /// the pane has stopped.
    private func progress(_ viewport: AlbumGridViewport) -> CGFloat {
        guard let current = motion else { return 1 }
        // The pane's motion ends with the window's pane track, which the
        // window may begin after this motion did.
        if clock.paneTrack == nil {
            motion = nil
            clock.stopFollowing(self)
            viewport.paneMotionEnded()
            return 1
        }
        // The pane's motion is the share the window placed the pane at.
        if let applied = clock.appliedPaneShare,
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
    /// put it, moving there from where it stood on the springs of a change
    /// of the grid's own, or while the side pane moves, at the place between
    /// where it stood and there that the pane's motion has reached.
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
            let existing = slots[slot.id]?.view
            guard
                let view = build(
                    slot,
                    metrics: metrics,
                    input: input,
                    redraw: redraw
                )
            else { continue }
            kept.insert(slot.id)
            let to = metrics.documentFrame(slot.frame, shift: shift)
            switch view {
            case .card(let card, _):
                card.finalWidth = to.width
                card.modelFrame = to
            case .hosted(let hosted):
                hosted.contentWidth = slot.cell.spansRow ? to.width : nil
                hosted.reveal?.fullHeight = to.height
            }
            if let motion {
                let moved = motion.frame(of: slot.id, at: to, reached: reached)
                view.view.frame = moved.frame
                view.view.alphaValue = moved.opacity
            }
            else {
                place(view, slot, at: to, isNew: existing !== view.view)
            }
        }
        builtIds = kept
        removeSlots(keeping: kept, shift: shift, reached: reached)
        holdPages(of: built, input: input)
        followSelection()
        placeShadow()
        hoverWherePointerIs()
    }

    /// Takes away each slot that is not in `kept`, except a slot that leaves
    /// the view on a spring (`keepsLeaving`), and a detail that leaves while
    /// the side pane moves, which goes on to where it leaves for.
    private func removeSlots(
        keeping kept: Set<AlbumGridCell.Identity>,
        shift: CGFloat,
        reached: CGFloat
    ) {
        for (id, slot) in slots where !kept.contains(id) {
            if let motion, id.isDetail, let before = motion.from[id] {
                let leaving = motion.leavingFrame(
                    of: before,
                    reached: reached,
                    shift: shift
                )
                slot.view.frame = leaving.frame
                slot.view.alphaValue = leaving.opacity
            }
            else if !keepsLeaving(slot, id: id) {
                slot.view.removeFromSuperview()
                slots[id] = nil
            }
        }
    }
}

extension AlbumGridDocumentView {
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
            offset: viewport.state.offset,
            shownSpan: viewport.state
                .offset...(viewport.state.offset
                + viewport.visibleHeight),
            shown: slots.mapValues(\.view.frame),
            heading: viewport.drawnHeading
        )
        clock.refresh()
    }

    /// The change that began the animated change has reached the rows.
    func armMotion() {
        pending?.armed = true
    }

    /// A tick of the clock lays the grid out at the side pane's place.
    func tick() {
        gridView?.needsLayout = true
        gridView?.layoutSubtreeIfNeeded()
    }
}

extension AlbumGridDocumentView {
    /// The view of `slot`, made when the grid had none, and drawn again
    /// when the input is new (`redraw`): a card for an album, a hosted view
    /// for a heading, a filler or the detail, and none for a placeholder, or
    /// for an album whose row the list does not hold.
    private func build(
        _ slot: AlbumGridRows.Slot,
        metrics: AlbumGridMetrics,
        input: AlbumGridInput,
        redraw: Bool
    ) -> AlbumGridBuiltSlot? {
        switch slot.cell {
        case .placeholder:
            return nil
        case .album(_, let albumId, _):
            guard
                let card = cardView(
                    for: slot.cell,
                    albumId: albumId,
                    metrics: metrics,
                    input: input,
                    redraw: redraw
                )
            else { return nil }
            return adding(.card(card, albumId: albumId), as: slot.id)
        case .heading, .sectionFiller, .detail, .filler:
            if let existing = slots[slot.id]?.hosted {
                if redraw {
                    existing.rootView = root(
                        input.slot(slot.cell),
                        in: slot.cell.isDetail ? existing : nil
                    )
                }
                return .hosted(existing)
            }
            return adding(
                .hosted(newSlot(for: slot, input: input)),
                as: slot.id
            )
        }
    }

    /// `slot`, in the document as the slot `id`.
    private func adding(
        _ slot: AlbumGridBuiltSlot,
        as id: AlbumGridCell.Identity
    ) -> AlbumGridBuiltSlot {
        if slots[id]?.view !== slot.view {
            slots[id]?.view.removeFromSuperview()
            slots[id] = slot
            addSubview(slot.view)
        }
        return slot
    }

    /// A hosted view for `slot`.
    private func newSlot(
        for slot: AlbumGridRows.Slot,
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
        view.rootView = root(input.slot(cell), in: cell.isDetail ? view : nil)
        return view
    }

    /// `view` in the grid's environment. A detail's slot also takes the
    /// frame its panel reports.
    private func root(_ view: AnyView, in detail: AlbumGridSlotView?) -> AnyView
    {
        hosted.installed(
            on: detail.map { AnyView($0.reportingFrame(of: view)) } ?? view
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
