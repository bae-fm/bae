import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

/// What the grid's SwiftUI side gives its document: the slots at any column
/// count, what each card shows and the views that draw the other slots, and
/// the heading above them. The grid's AppKit view works out the columns from
/// its own width.
struct AlbumGridInput {
    /// The grid's slots at a column count, from the list as the grid's view
    /// read it.
    let layout: (_ columnCount: Int) -> AlbumGridLayout
    /// What the grid does with the open album's detail.
    let opening: Opening

    enum Opening {
        /// The reads that place a detail answer from different states of the
        /// library: the grid keeps drawing what it drew, in place of this
        /// input, and opens no detail.
        case waits
        /// The grid draws this input, and opens the detail of the card whose
        /// page has answered and whose place is known.
        case draws(OpenDetail?)
    }

    struct OpenDetail {
        let card: AlbumGridOpenCard
        let reader: ObjectIdentifier
        let listing: AlbumGridState.Listing
        let placed: (AlbumGridOpenCard) -> Void
    }
    /// Whether the columns span the grid's whole width, not the capped column.
    let fullWidth: Bool
    /// What the library's heading above the grid shows, nil for a grid with
    /// no heading.
    let heading: MacLibraryHeadingContent?
    /// Where core places the album the grid keeps on top.
    let albumPlace: () -> (card: BridgeAlbumCard, place: BridgeAlbumPlace)?
    /// What the tile of an album's `cell` shows, but for `hover`, which the
    /// grid sets for the tile under the pointer, and what it does with its
    /// input; nil for any other cell, or a position whose row the list does
    /// not hold.
    let card:
        (AlbumGridCell) -> (
            props: MacAlbumTile.Props, actions: MacAlbumTile.Actions
        )?
    /// What a heading's, a filler's or the detail's `cell` shows, and the
    /// view that draws it.
    let slot: (AlbumGridCell) -> AlbumGridSlotContent?
    /// The pinned strip of an artist's group, which the grid keeps under the
    /// library's heading while that artist's albums scroll.
    let strip: (BridgeLibraryBrowseSection) -> AnyView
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
    /// Shows a layout failure in the window.
    let showError: (any Error) -> Void
}

/// What a hosted slot shows, and the view that draws it. The grid gives the
/// slot a new view only when `shows` changes, so whatever else the view reads
/// that changes, it reads from an observable store.
struct AlbumGridSlotContent {
    /// The values the view is built from.
    struct Shows: Equatable {
        let cell: AlbumGridCell
        // periphery:ignore - compared by the synthesized Equatable to tell a
        // changed slot, never read.
        /// What only the detail's view is built from; nil for any other cell.
        var detail: Detail?
    }

    /// The values of the detail's view beside its cell.
    struct Detail: Equatable {
        // periphery:ignore - compared by the synthesized Equatable to tell a
        // changed slot, never read.
        /// How many details the grid has opened where none stood, which the
        /// detail's view is named by.
        let openCount: Int
        // periphery:ignore - compared by the synthesized Equatable to tell a
        // changed slot, never read.
        let reader: ObjectIdentifier
    }

    let shows: Shows
    let view: () -> AnyView
}

/// The scroll view's document: the grid's slots. Its pass (`pass`), which the
/// grid's view runs as its layout pass, is the one moment the grid changes
/// anything the person sees: it measures the rows, places the anchor, and
/// sets the heading's collapse, the document's height, every slot's frame and
/// the scroll offset in one call, so that one frame shows all of them.
///
/// An animated change of the grid, such as a detail opening or the side
/// pane's toggle, lays the grid out once, where the change ends, and moves
/// each slot, the heading and the scroll view from where they stood on
/// additive Core Animation springs (`AlbumGridSpringMotion`), so no frame of
/// the motion lays the grid out. The side pane's toggle runs on the pane's
/// spring and begin time, which the window gives through `SidePaneMotion`.
final class AlbumGridDocumentView: NSView {
    override var isFlipped: Bool { true }

    weak var viewport: AlbumGridViewport?
    /// The grid's view, which places the heading and this document's scroll
    /// view, and runs the pass.
    weak var gridView: AlbumGridNSView?
    /// The window's side pane motion, nil outside the main window.
    let sidePane: SidePaneMotion?
    private let probes = AlbumGridRowProbes()
    var input: AlbumGridInput?
    /// Whether the grid keeps `input` because a later one waits. An anchor
    /// then takes no place from it: the place `input` reads of the kept card
    /// is already the later one's, among rows the grid doesn't draw yet.
    private var keepsDrawnInput = false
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
    var drawnInput = -1
    /// The slots of the last input at the last column count.
    private var built: (input: Int, layout: AlbumGridLayout)?
    private var placedDetail: Placed?

    /// What the detail the grid placed last was placed with.
    private struct Placed: Equatable {
        let card: AlbumGridOpenCard
        let reader: ObjectIdentifier
        // periphery:ignore - compared, never read: a changed listing places
        // the detail again.
        let listing: AlbumGridState.Listing
    }
    /// How many toggles of the side pane the grid has seen, nil before its
    /// first pass.
    private var seenToggles: Int?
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
    /// The animated changes whose springs run, oldest first.
    var springs: [AlbumGridSpringMotion] = []
    var nextSpringId = 0
    /// The change that the running pass starts.
    var start: AlbumGridSpringStart?
    /// The strip that pins the artist whose albums are at the top of the grid,
    /// the artist it shows, and the input it drew.
    var pinned = AlbumGridPinnedStrip()
    /// The slots the last pass built.
    var builtIds: Set<AlbumGridCell.Identity> = []
    /// Where the grid reports a bug in its own bookkeeping, from the
    /// environment the grid is drawn in.
    var bugReporter: (any BridgeBugReporter)?
    #if DEBUG
        /// The display link that samples the grid for the recorder at each
        /// display frame, while the grid is in a window.
        var sampler: CADisplayLink?
        /// The layer that tells each sample the time its presentations show,
        /// which the first sample makes in the grid's layer.
        var sampleClock: AlbumGridSampleClock?
    #endif

    init(sidePane: SidePaneMotion?) {
        self.sidePane = sidePane
        super.init(frame: .zero)
        moreMenu.onClose = { [weak self] in self?.hoverWherePointerIs() }
        moreMenu.onMissingTile = { [weak self] in
            guard let self else { return }
            let error = reportBug(
                operation: "open an album tile menu",
                detail: "The options button has no album tile."
            )
            input?.showError(error)
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Takes what the grid draws next; the next layout pass draws it.
    func take(_ input: AlbumGridInput, hosted: HostedEnvironment) {
        switch input.opening {
        case .waits: keepsDrawnInput = self.input != nil
        case .draws: keepsDrawnInput = false
        }
        guard !keepsDrawnInput else { return }
        self.input = input
        self.hosted = hosted
        viewport?.inputArrived()
        inputCount += 1
        pending?.armed = true
        gridView?.requestPass()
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
}

/// The order VoiceOver reads the grid in: the pinned strip, then the
/// headings, the cards and the detail row by row, each row from the left. The
/// grid adds and stacks its views in other orders. The document is a group of
/// its own, because AppKit orders the views of an ignored one itself.
extension AlbumGridDocumentView {
    override func isAccessibilityElement() -> Bool { true }

    override func accessibilityRole() -> NSAccessibility.Role? { .group }

    override func accessibilityChildren() -> [Any]? {
        // The heading under the pinned strip is unseen, and the strip reads
        // in its place.
        let shown = subviews.filter { !$0.isHidden && $0.alphaValue > 0 }
        let ordered = shown.sorted { first, second in
            let firstPinned = first === pinned.view
            let secondPinned = second === pinned.view
            if firstPinned != secondPinned { return firstPinned }
            return (first.frame.minY, first.frame.minX)
                < (second.frame.minY, second.frame.minX)
        }
        return NSAccessibility.unignoredChildren(from: ordered)
    }

    override func accessibilityChildrenInNavigationOrder()
        -> [any NSAccessibilityElementProtocol]?
    {
        accessibilityChildren().map(NSAccessibility.navigationElements)
    }
}

extension AlbumGridDocumentView {
    /// The grid's pass, in the grid view's layout pass: `area` is the grid's
    /// area with the heading at its top, `metrics` the columns of the width
    /// the grid has, `edges` the heading's and the scroll view's layers,
    /// which an animated change moves with the slots, and `placeHeading`
    /// places the heading at a collapse and an inset, and the scroll view
    /// under it.
    func pass(
        _ input: AlbumGridInput,
        area: AlbumGridArea,
        metrics: AlbumGridMetrics,
        edges edgeLayers: [CALayer],
        placeHeading: (_ collapse: CGFloat, _ inset: CGFloat) -> Void
    ) {
        guard let viewport, let scrollView = enclosingScrollView,
            !viewport.awaitsInput
        else { return }
        // A pass that waits for its input lays nothing out, so the pane's
        // toggle in that time starts its motion in the first pass that does,
        // if the pane still moves.
        let movingPane = paneStartsMoving()
        viewport.area = area
        probes.measure(
            &viewport.heights,
            cardWidth: metrics.cardWidth,
            hosted: hosted
        )
        beginColumnChange(
            movingPane: movingPane,
            to: metrics,
            in: viewport
        )
        let fit = fit(input, at: metrics, in: viewport)
        let rows = AlbumGridRows(fit: fit, heights: viewport.heights)
        viewport.lay(
            rows,
            of: fit.layout,
            albumPlace: keepsDrawnInput ? nil : input.albumPlace()
        )

        beginPendingMotion(rows: rows, fit: fit, viewport: viewport)
        // Where the heading and the scroll view stand before a change of
        // the grid's own moves them.
        let edges =
            start == nil ? [] : edgeLayers.map(AlbumGridLayerPlace.init)
        viewport.layoutPass(
            scrollView: scrollView,
            document: self,
            metrics: metrics,
            placeHeading: { collapse in
                let standing = AlbumGridHeadingPlace(
                    collapse: collapse,
                    inset: metrics.leadingInset
                )
                placeHeading(standing.collapse, standing.inset)
                return standing
            },
            placeSlots: { placed in
                if let rows, let old = start?.old {
                    start?.scrolled = placed.offset - old.offset
                    start?.ends = ends(of: rows, fit: fit, near: placed)
                }
                place(
                    rows.map { $0.slots(of: fit.layout, in: placed.builtSpan) }
                        ?? [],
                    metrics: metrics,
                    input: input
                )
            }
        )
        finishPass(
            rows: rows,
            fit: fit,
            input: input,
            viewport: viewport,
            edges: edges
        )
        #if DEBUG
            recordPass()
        #endif
    }

    /// Fits the rows after measuring the content of a detail that opens.
    private func fit(
        _ input: AlbumGridInput,
        at metrics: AlbumGridMetrics,
        in viewport: AlbumGridViewport
    ) -> AlbumGridFit {
        AlbumGridFit(metrics: metrics) { columns in
            let layout = layout(of: input, columnCount: columns)
            return prepareDetail(
                in: layout,
                at: metrics.rowWidth,
                input: input,
                viewport: viewport
            )
        }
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
        else { return }
        start = AlbumGridSpringStart(old: pending)
    }

    /// Measures the host that will draw the new detail before the rows take
    /// their positions. The previous detail then leaves on the same spring.
    private func prepareDetail(
        in layout: AlbumGridLayout,
        at width: CGFloat,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) -> AlbumGridLayout {
        guard width > 0, case .draws(let open?) = input.opening else {
            if layout.details.isEmpty { placedDetail = nil }
            return layout
        }
        let card = open.card
        guard let slot = layout.detailSlot(of: card.albumId) else {
            albumGridMotionLogger.debug(
                "The grid cannot place detail of \(card.albumId) at position \(card.position)"
            )
            return layout
        }
        let previous = placedDetail
        let keptKey: String? =
            if let previous, previous.card.albumId == card.albumId,
                previous.reader == open.reader
            { previous.card.key }
            else { nil }
        let key = keptKey ?? slot.key
        let placed = AlbumGridOpenCard(
            albumId: card.albumId,
            position: card.position,
            key: key
        )
        if keptKey == nil || viewport.heights.details[key] == nil {
            // Capture the old frames before making or changing the detail's host.
            viewport.detailOpensDuringLayout()
            let id = AlbumGridCell.Identity.detail(key)
            guard
                let view = hostedSlot(
                    for: layout[slot.index],
                    id: id,
                    input: input,
                    redraw: true
                ),
                let detail = view.detailHost
            else {
                input.showError(
                    reportBug(
                        operation: "measure a detail",
                        detail:
                            "The slot for \(card.albumId) has no detail host"
                    )
                )
                return layout.showingOnly(previous?.card)
            }
            view.contentWidth = width
            viewport.heights.details = [key: detail.height(at: width)]
        }
        let placing = Placed(
            card: placed,
            reader: open.reader,
            listing: open.listing
        )
        if previous != placing {
            placedDetail = placing
            open.placed(placed)
        }
        if layout.details.count == 1, key == slot.key { return layout }
        let opened = layout.showingOnly(placed)
        built = (inputCount, opened)
        return opened
    }

    /// Builds the slots `built` and puts each at its frame: where the rows
    /// put it, moving there from where it stood on the springs of an animated
    /// change.
    private func place(
        _ built: [AlbumGridRows.Slot],
        metrics: AlbumGridMetrics,
        input: AlbumGridInput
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
            view.setLeaving(false)
            let to = metrics.documentFrame(slot.frame)
            switch view {
            case .card(let card, _):
                card.finalWidth = to.width
                card.modelFrame = to
            case .hosted(let hosted):
                hosted.contentWidth = slot.cell.spansRow ? to.width : nil
                hosted.setDetailHeight(to.height)
            }
            place(view, slot, at: to, isNew: existing !== view.view)
        }
        builtIds = kept
        removeSlots(keeping: kept)
        holdPages(of: built, input: input)
        followSelection()
        placeShadow()
        hoverWherePointerIs()
    }

    /// Takes out each slot and the pinned strip as SwiftUI dismantles the
    /// grid. Once SwiftUI has dismantled it, each hosting view in the grid
    /// builds its content anew in its next transaction, before AppKit takes
    /// the grid out of the window, which would run each body of an open
    /// album's page for a grid that is going. A hosted slot gives up its
    /// content as it goes (`AlbumGridBuiltSlot.remove()`).
    func dismantle() {
        for slot in slots.values { slot.remove() }
        slots = [:]
        pinned.view?.setRoot(AnyView(EmptyView()))
        pinned.view?.removeFromSuperview()
        pinned = AlbumGridPinnedStrip()
    }

    /// Takes away each slot that is not in `kept`, except a slot that leaves
    /// the view on a spring (`keepsLeaving`).
    private func removeSlots(keeping kept: Set<AlbumGridCell.Identity>) {
        for (id, slot) in slots where !kept.contains(id) {
            if keepsLeaving(slot, id: id) {
                slot.setLeaving(true)
            }
            else {
                slot.remove()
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
            offset: viewport.state.offset,
            shownSpan: viewport.state
                .offset...(viewport.state.offset
                + viewport.visibleHeight),
            shown: slots.mapValues(\.view.frame)
        )
    }

    /// The change that began the animated change has reached the rows.
    func armMotion() {
        pending?.armed = true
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
            return hostedSlot(
                for: slot.cell,
                id: slot.id,
                input: input,
                redraw: redraw
            )
            .map(AlbumGridBuiltSlot.hosted)
        }
    }

    /// Takes the host of a slot, building it if it is new and updating its
    /// content when the input changes.
    private func hostedSlot(
        for cell: AlbumGridCell,
        id: AlbumGridCell.Identity,
        input: AlbumGridInput,
        redraw: Bool
    ) -> AlbumGridSlotView? {
        if let existing = slots[id]?.hosted {
            if redraw, !draw(cell, in: existing, input: input) { return nil }
            return existing
        }
        let root = AnyView(EmptyView())
        let view: AlbumGridSlotView
        if cell.isDetail {
            view = AlbumGridSlotView(root: root) { [weak self] in
                self?.placeShadow()
            }
        }
        else {
            view = AlbumGridSlotView(root: root)
            if cell.spansRow { view.takeFirstClick() }
        }
        guard draw(cell, in: view, input: input) else { return nil }
        _ = adding(.hosted(view), as: id)
        return view
    }

    /// `slot`, in the document as the slot `id`.
    private func adding(
        _ slot: AlbumGridBuiltSlot,
        as id: AlbumGridCell.Identity
    ) -> AlbumGridBuiltSlot {
        if slots[id]?.view !== slot.view {
            slots[id]?.remove()
            slots[id] = slot
            addSubview(slot.view)
        }
        return slot
    }

    /// Gives `view` the view of `cell`, unless it shows that already in the
    /// same environment.
    private func draw(
        _ cell: AlbumGridCell,
        in view: AlbumGridSlotView,
        input: AlbumGridInput
    ) -> Bool {
        if let drawn = view.drawn, drawn.inputNumber == inputCount,
            drawn.shows.cell == cell
        {
            return true
        }
        guard let content = input.slot(cell) else {
            input.showError(
                reportBug(
                    operation: "draw a grid slot",
                    detail: "The grid input gives no view for \(cell)"
                )
            )
            return false
        }
        if var drawn = view.drawn, drawn.shows == content.shows,
            drawn.hosted?.installsTheSame(as: hosted) ?? (hosted == nil)
        {
            drawn.inputNumber = inputCount
            view.drawn = drawn
            return true
        }
        view.setRoot(root(content.view(), in: cell.isDetail ? view : nil))
        view.drawn = AlbumGridSlotView.DrawnContent(
            shows: content.shows,
            hosted: hosted,
            inputNumber: inputCount
        )
        return true
    }

    /// `view` in the grid's environment. A detail's slot also takes the
    /// frame its panel reports, and turns the detail's controls off while it
    /// leaves.
    private func root(_ view: AnyView, in slot: AlbumGridSlotView?) -> AnyView {
        guard let slot, let detail = slot.detailHost else {
            return hosted.installed(on: view)
        }
        return hosted.installed(
            on: AnyView(
                slot.reportingFrame(of: view)
                    .turnedOffWhileLeaving(detail.departure)
            )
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

    /// Whether the pane's toggle since the last pass that laid out moves the
    /// pane still; reading it marks the toggle seen.
    private func paneStartsMoving() -> Bool {
        guard let pane = sidePane else { return false }
        let toggled = seenToggles.map { $0 != pane.serial } ?? false
        seenToggles = pane.serial
        return toggled && pane.isMoving
    }

    /// Starts the motion of a change of the columns' width: the side pane's,
    /// when the pane starts to move, else the grid's own spring when the
    /// width crosses a column count.
    private func beginColumnChange(
        movingPane: Bool,
        to metrics: AlbumGridMetrics,
        in viewport: AlbumGridViewport
    ) {
        guard pending == nil, viewport.rows != nil, let old = viewport.metrics
        else { return }
        if movingPane {
            viewport.paneMoves()
        }
        else if old.columnCount != metrics.columnCount {
            viewport.widthMoves(.own)
        }
    }
}
