import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

/// What the grid draws, which its layout pass reads: the slots at any column
/// count, what each card shows and the views that draw the other slots. The
/// grid's AppKit view works out the columns from its own width.
struct AlbumGridInput {
    /// The list at the columns of `metrics`, as the grid's view read it.
    let model: (_ metrics: BridgeAlbumGridMetrics) -> AlbumGridModel
    /// The card that the list's window has at a position, nil where the window
    /// has no row.
    let loadedCard: (Int) -> BridgeAlbumCard?
    /// What the window of those rows says of the card the grid keeps on top.
    let anchorMark: AlbumGridAnchorMark?
    /// The card whose detail the grid drew before, which it draws until the
    /// open album's detail stands.
    let drawnCard: AlbumGridOpenCard?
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
    /// Where core places the album the grid keeps on top.
    let albumPlace: () -> (card: BridgeAlbumCard, place: BridgeAlbumPlace)?
    /// Core's answer for the card whose place a change of the columns' width
    /// stopped short of: nil before core answers, and an answer of nil when
    /// core places no such card.
    let stoppedPlace: () -> BridgeAlbumPlace??
    /// Has the drawn list keep loaded the row that the rows of this input
    /// need.
    let keepRow: () -> Void
    /// What the tile of an album's `cell` shows, but for `hover`, which the
    /// grid sets for the tile under the pointer, and what it does with its
    /// input; nil for any other cell, or a position whose row the list does
    /// not hold.
    let card:
        (AlbumGridCell) -> (
            props: MacAlbumTile.Props, actions: MacAlbumTile.Actions
        )?
    /// What a heading's or the detail's `cell` shows, and the view that
    /// draws it.
    let slot: (AlbumGridCell) -> AlbumGridSlotContent?
    /// The pinned strip of an artist's group, which the grid keeps under the
    /// library's heading while that artist's albums scroll.
    let strip: (BridgeLibraryBrowseSection) -> AlbumGridSlotContent
    /// The list the cells are read from, whose pages the grid holds.
    let list: AlbumList
    /// The multi-selection, which tints the cards of its albums.
    let selection: AlbumGridSelection
    /// The store the cards' covers come from.
    let images: ImageStore
    /// A click on the space around the cards.
    let onBackgroundClick: () -> Void
    /// Shows a layout failure in the window.
    let showError: (any Error) -> Void
}

/// What a hosted slot shows, and the view that draws it. The grid gives the
/// slot a new view only when `shows` changes, so whatever else the view reads
/// that changes, it reads from an observable store.
struct AlbumGridSlotContent {
    /// The values the view is built from.
    enum Shows: Equatable {
        /// An artist's heading or pinned strip: the artist's id, name and
        /// picture.
        case heading(artistId: String, name: String, picture: BridgeImageRef?)
        /// The open album's detail: the album, how many details the grid has
        /// opened where none stood, which the detail's view is named by, and
        /// the reader of the album's page.
        case detail(albumId: String, openCount: Int, reader: ObjectIdentifier)

        init(heading section: BridgeLibraryBrowseSection) {
            self = .heading(
                artistId: section.id,
                name: section.title,
                picture: section.image
            )
        }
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
    /// Reads what the grid draws, which a pass does again once something it
    /// read has changed; nil before the grid's SwiftUI view gives it, and
    /// once the grid is dismantled.
    private var read: (() -> AlbumGridInput)?
    /// Whether something that the input was read from has changed since.
    private var inputIsStale = false
    private var inputAge = InputAge.latest
    /// Whether `input` has the rows of a list that the grid no longer draws,
    /// while the read of the drawn list's rows waits.
    var lacksDrawnRows: Bool { inputAge == .kept(lacksDrawnRows: true) }
    var hosted: HostedEnvironment?
    /// The direction the grid reads in, left to right until it takes its
    /// first input.
    var direction: LayoutDirection {
        hosted?.layoutDirection ?? .leftToRight
    }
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
    private var placedDetail: Placed?
    #if DEBUG
        /// The slot of the open album's detail where the grid has placed it,
        /// which the motion recording tells from a detail that closes.
        var openDetailSlot: AlbumGridCell.Identity? {
            placedDetail.map { .detail($0.card.key) }
        }
    #endif

    /// Whether `input` is what the grid read last, or an earlier input that
    /// the grid keeps because the later one waits.
    private enum InputAge: Equatable {
        case latest
        /// An anchor takes no place from a kept input: the place it reads of
        /// the kept card is already the later one's, among rows the grid
        /// doesn't draw yet.
        case kept(lacksDrawnRows: Bool)
    }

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
            for slot in slots.values {
                switch slot {
                case .card(let card, _): card.colors = cardColors
                case .placeholder(let placeholder):
                    placeholder.colors = cardColors
                case .hosted: break
                }
            }
        }
    }
    /// The locale the cards write in, from the environment the grid is
    /// drawn in.
    var locale = Locale.autoupdatingCurrent {
        didSet {
            guard locale != oldValue else { return }
            for tile in cards.values { tile.locale = locale }
        }
    }
    let pageHolds = PageHolds<BridgeAlbumAppearance>()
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
    var bugReporter: BugReports?
    #if DEBUG
        /// The display link that samples the grid for the recorder at each
        /// display frame, while the grid is in a window.
        var sampler: CADisplayLink?
        /// The layer that tells each sample the time its presentations show,
        /// which the first sample makes in the grid's layer.
        var sampleClock: LayerClock?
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

    /// Takes how to read what the grid draws, and the environment it draws
    /// that in; the next layout pass reads it and draws it.
    func follow(
        _ read: @escaping () -> AlbumGridInput,
        hosted: HostedEnvironment
    ) {
        self.read = read
        self.hosted = hosted
        countX(from: direction)
        inputChanged()
    }

    private func inputChanged() {
        inputIsStale = true
        gridView?.requestPass()
    }

    /// Reads the input again once something it was read from has changed. The
    /// grid keeps the input it drew while the new one waits.
    func readInput() {
        guard inputIsStale, let read else { return }
        inputIsStale = false
        let next = withObservationTracking {
            read()
        } onChange: { [weak self] in
            // The grid's state changes on the main thread, and this runs
            // before it does: the pass it asks for reads the new state.
            MainActor.assumeIsolated { self?.inputChanged() }
        }
        next.keepRow()
        if case .waits = next.opening, let input {
            inputAge = .kept(lacksDrawnRows: input.list !== next.list)
            return
        }
        inputAge = .latest
        input = next
        inputCount += 1
        pending?.armed = true
        #if DEBUG
            recorder?.did(.gridInput)
        #endif
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        countX(from: direction)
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
/// headings, the cards and the detail row by row, each row from its leading
/// card. The grid adds and stacks its views in other orders. The document is
/// a group of its own, because AppKit orders the views of an ignored one
/// itself.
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
            @MainActor
            func leading(_ view: NSView) -> CGFloat {
                direction.placed(view.frame, inWidth: 0).minX
            }
            return (first.frame.minY, leading(first))
                < (second.frame.minY, leading(second))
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
        area: BridgeAlbumGridArea,
        metrics: BridgeAlbumGridMetrics,
        edges edgeLayers: [CALayer],
        placeHeading: (_ place: AlbumGridHeadingPlace, _ height: CGFloat?) ->
            Void
    ) {
        guard let viewport, let scrollView = enclosingScrollView else {
            return
        }
        // The grid runs no pass while it lacks the drawn list's rows, so the
        // pane's toggle in that time starts its motion in the first pass that
        // it does run, if the pane still moves.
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
        layRows(of: input, at: metrics, in: viewport)
        // Where the heading and the scroll view stand before a change of
        // the grid's own moves them.
        let edges =
            start == nil ? [] : edgeLayers.map(AlbumGridLayerPlace.init)
        viewport.layoutPass(
            scrollView: scrollView,
            document: self,
            metrics: metrics,
            placeHeading: { stand in
                let place = AlbumGridHeadingPlace(
                    collapse: stand?.collapse ?? 0,
                    inset: metrics.leadingInset
                )
                placeHeading(place, stand.map { CGFloat($0.headingHeight) })
                return place
            },
            placeSlots: { drawn in
                place(
                    drawn.map { rows in
                        rows.named(rows.pass.cells) {
                            viewport.reportBug(
                                "name the grid's cells",
                                "the rows have a detail of no card"
                            )
                        }
                    } ?? [],
                    metrics: metrics,
                    input: input
                )
            }
        )
        finishPass(input: input, viewport: viewport, edges: edges)
        #if DEBUG
            recordPass()
        #endif
    }

    /// Lays the rows of `input` at `metrics`, with the open album's detail
    /// measured for them, and starts the animated change that waits for them.
    private func layRows(
        of input: AlbumGridInput,
        at metrics: BridgeAlbumGridMetrics,
        in viewport: AlbumGridViewport
    ) {
        let model = input.model(metrics)
        let detail = prepareDetail(
            in: model,
            at: metrics.rowWidth,
            input: input,
            viewport: viewport
        )
        let names = AlbumGridNames(
            list: ObjectIdentifier(input.list),
            model: model,
            loadedCard: input.loadedCard,
            detail: detail,
            anchorMark: input.anchorMark
        )
        viewport.lay(
            names,
            at: metrics,
            albumPlace: inputAge == .latest ? input.albumPlace() : nil,
            stoppedPlace: inputAge == .latest ? input.stoppedPlace() : nil,
            before: pending.flatMap {
                $0.armed ? $0.before(names) : nil
            }
        )
        beginPendingMotion(viewport: viewport)
    }

    /// Starts the animated change that waits for its rows, once they have
    /// arrived, or ends it when core moves nothing for it.
    private func beginPendingMotion(viewport: AlbumGridViewport) {
        guard let pending, pending.armed else { return }
        self.pending = nil
        viewport.motionStarted()
        // Core moves a grid only from rows it drew.
        guard let drawn = pending.drawn,
            let motion = viewport.drawn?.pass.motion
        else { return }
        start = AlbumGridSpringStart(
            old: pending,
            drawn: drawn,
            motion: motion
        )
    }

    /// The card whose detail the rows have: the open album's once the rows
    /// have a place for it, else the one drawn before. The open album's detail
    /// is measured on the host that will draw it, before the rows take their
    /// positions. The previous detail then leaves on the same spring.
    private func prepareDetail(
        in model: AlbumGridModel,
        at width: CGFloat,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) -> AlbumGridOpenCard? {
        func inRows(_ card: AlbumGridOpenCard) -> Bool {
            let position = UInt64(card.position)
            return model.list.sharesRow(first: position, second: position)
        }
        let drawn = input.drawnCard.flatMap { inRows($0) ? $0 : nil }
        guard width > 0, case .draws(let open?) = input.opening else {
            if drawn == nil { placedDetail = nil }
            return drawn
        }
        let card = open.card
        guard inRows(card) else {
            albumGridMotionLogger.debug(
                "The grid cannot place detail of \(card.albumId) at position \(card.position)"
            )
            return drawn
        }
        let previous = placedDetail
        let keptKey: String? =
            if let previous, previous.card.albumId == card.albumId,
                previous.reader == open.reader
            { previous.card.key }
            else { nil }
        // Another album of the drawn detail's row takes its slot.
        let rowKey = drawn.flatMap {
            model.list.sharesRow(
                first: UInt64($0.position),
                second: UInt64(card.position)
            )
                ? $0.key : nil
        }
        let key = keptKey ?? rowKey ?? card.key
        let placed = AlbumGridOpenCard(
            albumId: card.albumId,
            position: card.position,
            key: key
        )
        if keptKey == nil || viewport.heights.details[key] == nil,
            !measureDetail(
                of: card.albumId,
                key: key,
                at: width,
                input: input,
                viewport: viewport
            )
        {
            return previous.map(\.card).flatMap { inRows($0) ? $0 : nil }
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
        return placed
    }

    /// Measures the detail of the album `albumId`, `width` wide, on the host
    /// that draws it in the slot `key`; false, with the error shown, when the
    /// slot has no such host.
    private func measureDetail(
        of albumId: String,
        key: String,
        at width: CGFloat,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) -> Bool {
        // Capture the old frames before making or changing the detail's host.
        viewport.detailOpensDuringLayout()
        guard
            let view = hostedSlot(
                for: .detail(albumId: albumId),
                id: .detail(key),
                input: input,
                redraw: true
            ),
            let detail = view.detailHost
        else {
            input.showError(
                reportBug(
                    operation: "measure a detail",
                    detail: AppBug(
                        "A slot with a detail has no detail host",
                        localDetail: "the album \(albumId)"
                    )
                )
            )
            return false
        }
        view.contentWidth = width
        viewport.heights.details = [key: detail.height(at: width)]
        return true
    }

    /// Builds the slots `built` and puts each at its frame: where the rows
    /// put it, moving there from where it stood on the springs of an animated
    /// change.
    private func place(
        _ built: [AlbumGridPlacedCell],
        metrics: BridgeAlbumGridMetrics,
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
            let to = slot.frame.inDocument(direction)
            switch view {
            case .card(let card, _):
                card.finalWidth = to.width
                card.modelFrame = to
            case .placeholder: break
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
        read = nil
        input = nil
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
    /// An animated change begins: the slots as they stand are where it
    /// starts from. `sidePaneMoved` says the side pane's toggle began it.
    func beginMotion(sidePaneMoved: Bool) {
        guard pending == nil, let viewport else { return }
        pending = AlbumGridPendingMotion(
            direction: direction,
            sidePaneMoved: sidePaneMoved,
            drawn: viewport.drawn,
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
    /// when the input is new (`redraw`): a card for an album, a placeholder
    /// for a place whose row the list does not hold, a hosted view for a
    /// heading or the detail, and none for an album whose row the list does
    /// not hold.
    private func build(
        _ slot: AlbumGridPlacedCell,
        metrics: BridgeAlbumGridMetrics,
        input: AlbumGridInput,
        redraw: Bool
    ) -> AlbumGridBuiltSlot? {
        switch slot.cell {
        case .placeholder:
            if let existing = slots[slot.id] { return existing }
            let placeholder = AlbumGridPlaceholderView()
            placeholder.colors = cardColors
            return adding(.placeholder(placeholder), as: slot.id)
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
        case .heading, .detail:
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
            existing.layoutDirection = direction
            if redraw, !draw(cell, in: existing, input: input) {
                return nil
            }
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
        view.layoutDirection = direction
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

    /// Gives `view` what the input shows in `cell`; false, with the error
    /// shown, when the input gives none.
    private func draw(
        _ cell: AlbumGridCell,
        in view: AlbumGridSlotView,
        input: AlbumGridInput
    ) -> Bool {
        draw(cell, in: view, inputNumber: inputCount) {
            guard let content = input.slot(cell) else {
                input.showError(
                    reportBug(
                        operation: "draw a grid slot",
                        detail: AppBug(
                            "The grid input gives no view for a cell",
                            localDetail: "\(cell)"
                        )
                    )
                )
                return nil
            }
            return content
        }
    }

    /// Gives `view` the view of `cell` that `content` of the input numbered
    /// `inputNumber` makes, unless the view shows that already in the same
    /// environment; false when there is no content.
    func draw(
        _ cell: AlbumGridCell,
        in view: AlbumGridSlotView,
        inputNumber: Int,
        content: () -> AlbumGridSlotContent?
    ) -> Bool {
        if let drawn = view.drawn, drawn.inputNumber == inputNumber,
            drawn.cell == cell
        {
            return true
        }
        guard let content = content() else { return false }
        if var drawn = view.drawn, drawn.shows == content.shows,
            drawn.hosted?.installsTheSame(as: hosted) ?? (hosted == nil)
        {
            drawn.cell = cell
            drawn.inputNumber = inputNumber
            view.drawn = drawn
            return true
        }
        view.setRoot(root(content.view(), in: cell.isDetail ? view : nil))
        view.drawn = AlbumGridSlotView.DrawnContent(
            cell: cell,
            shows: content.shows,
            hosted: hosted,
            inputNumber: inputNumber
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
        to metrics: BridgeAlbumGridMetrics,
        in viewport: AlbumGridViewport
    ) {
        guard pending == nil, viewport.drawn != nil, let old = viewport.metrics
        else { return }
        if movingPane {
            viewport.paneMoves()
        }
        else if old.columns != metrics.columns {
            viewport.widthMoves(sidePane: false)
        }
    }
}
