import AppKit
import BaeKit
import SwiftUI
import os.log

private let albumGridViewportLogger = Logger.bae("AlbumGridViewport")

/// Where the grid's scroll view stands: its content offset, the height it
/// shows, and the offsets its content scrolls between.
struct AlbumGridScroll: Equatable {
    var offset: CGFloat
    var visibleHeight: CGFloat
    /// The offsets the scroll moves between: from the content's top at the
    /// top of the visible area to its bottom at the bottom.
    var offsets: ClosedRange<CGFloat>
}

extension AlbumGridScroll {
    /// A scroll at `offset` over content `contentHeight` high, in a view
    /// `visibleHeight` high.
    init(offset: CGFloat, visibleHeight: CGFloat, contentHeight: CGFloat) {
        self.init(
            offset: offset,
            visibleHeight: visibleHeight,
            offsets: 0...max(0, contentHeight - visibleHeight)
        )
    }
}

/// The track row and scroll bounds measured in one content layout.
struct PlacedTrackRow: Equatable {
    let trackId: String
    let frame: CGRect
    let scroll: AlbumGridScroll

    /// The offset showing the whole row, or nil if it is already visible, or
    /// as far into view as the scroll can bring it.
    var scrollOffset: CGFloat? {
        let height = scroll.visibleHeight
        if frame.minY > scroll.offset - 0.5,
            frame.maxY < scroll.offset + height + 0.5
        {
            return nil
        }
        let target =
            frame.height > height ? frame.minY : frame.midY - height / 2
        let clamped = target.clamped(to: scroll.offsets)
        return abs(clamped - scroll.offset) < 0.5 ? nil : clamped
    }
}

/// Where the grid's scroll stands, the slot it keeps where it is on screen
/// as the rows change, and how far the grid has come in showing the album
/// the person asked to see.
///
/// The grid changes its rows, its scroll offset and the heading above it in
/// one layout pass (`layoutPass`), from the pass core lays out. A change of
/// the grid's own, or by the side pane's toggle, sets them where the change
/// ends, and the grid moves the cards there on Core Animation springs. The
/// viewport reports a move of the scroll view that the grid did not make as the
/// person's.
///
/// A reference the view holds rather than view state: the scroll reports on
/// every scrolled frame, and nothing the grid draws reads it.
@MainActor
final class AlbumGridViewport {
    private(set) var state = AlbumGridScrollState()
    /// The grid's last layout pass, with the names at the places of its rows;
    /// nil while the grid lays out none.
    private(set) var drawn: AlbumGridDrawn?
    /// The grid's area, with the heading at its top, as the last layout pass
    /// had it.
    var area: BridgeAlbumGridArea?
    /// The height the scroll view shows, as its last layout pass had it.
    var visibleHeight: CGFloat = 0
    /// Where the last layout pass placed the heading: where a motion starts
    /// the heading from, and the collapse a scroll compares with.
    private(set) var drawnHeading = AlbumGridHeadingPlace(collapse: 0, inset: 0)
    /// The row of the track the reveal names, while it is laid out.
    private var revealRow: PlacedTrackRow?
    /// The revealed track's row as its detail laid it out, while the content
    /// stops short of it: the row is in its detail's slot, and the rows give
    /// the detail the last detail's height until the detail that opens
    /// has laid out.
    private var rowAwaitingRoom: RowBelowContent?
    /// How far the grid's scroll to the revealed album has come, so the
    /// track's row is measured where that scroll stops, not on the way
    /// there; nil while the grid scrolls for no reveal.
    private var revealScroll: RevealScroll?
    /// What the scroll view is doing: a scroll is on its way until this is
    /// idle again.
    private var phase: ScrollPhase = .idle
    /// Whether an animated change has begun whose first layout pass has
    /// not run yet.
    private var changing = false
    /// Whether an animated change has begun and not reached its first
    /// layout pass.
    var animating: Bool { changing }
    /// Whether the next layout pass sets the scroll offset from `place`.
    private var applyPending = false
    /// Whether the grid is writing the scroll view's geometry: its bounds
    /// change is the grid's own.
    private var writing = false
    /// The span of rows the grid last built.
    private var builtSpan: BridgeAlbumGridSpan?
    /// The heights of the rows that the column widths do not give, as the
    /// grid's last layout pass measured them.
    var heights = AlbumGridRowHeights()
    /// The columns the grid's last layout pass laid the rows out in.
    private(set) var metrics: BridgeAlbumGridMetrics?

    /// Whether the views above the grid let it animate the changes their
    /// updates bring: not while they turn animations off, as a test does. A
    /// change of the columns' width comes from the window with no update of
    /// theirs, and moves whatever this says (`widthMoves`).
    var animatesChanges = true

    /// Whether the system reduces motion: no change of the grid then starts a
    /// motion, the window's width and the side pane's included.
    var reducesMotion = false

    /// A scroll view takes this viewport: the first layout pass of a scroll
    /// view that starts at the top sets its offset from the viewport's
    /// state, so that a grid built again stands where the last one stood.
    func attached() {
        applyPending = true
    }

    /// Tells the grid that an animated change begins, before the change
    /// reaches its rows, and whether the side pane's toggle began it.
    var beginMotion: (_ sidePaneMoved: Bool) -> Void = { _ in }
    /// Asks the scroll view for a layout pass.
    var requestLayout: () -> Void = {}
    /// Makes the scroll view take the keys, so that Esc works right after a
    /// click on a card.
    var focus: () -> Void = {}
    /// Reports a bug in the grid's own bookkeeping and shows the person that
    /// something went wrong.
    var reportBug: (_ operation: String, _ detail: String) -> Void = { _, _ in }
    /// Tells the grid that the change that began an animated change has
    /// reached the grid's rows already.
    var armMotion: () -> Void = {}
    /// The scroll view moved, whoever moved it.
    var onMove: (AlbumGridScroll) -> Void = { _ in }
    /// The content has grown to hold the row `holdRowBelowContent` was given,
    /// which stands at the frame in the document: the grid places the row.
    var onRowRoom: (RowBelowContent, CGRect) -> Void = { _, _ in }
    /// The card the reveal scrolls to stands at another offset, or the rows
    /// no longer place it: the grid scrolls to it again, or ends the reveal.
    var onRevealMoved: (RevealedCard) -> Void = { _ in }
    /// The scroll view's scroll phase changed.
    var onPhase: (ScrollPhase) -> Void = { _ in }
    /// The person scrolled with a wheel or a trackpad.
    var onWheel: () -> Void = {}
    /// The grid anchored the slot on top itself: it follows that slot's
    /// place.
    var onAnchor: () -> Void = {}
    /// A layout pass measured the screen.
    var onScreen: (AlbumGridScreen) -> Void = { _ in }

    /// A revealed track's row, in the slot of its album's detail.
    struct RowBelowContent: Equatable {
        let albumId: String
        let row: PlacedRowFrame
    }

    /// The card of the album a reveal scrolls to.
    struct RevealedCard: Equatable {
        let albumId: String
        let position: Int
        let sectionId: String?

        var slot: AlbumGridSlot { .position(position, sectionId: sectionId) }
    }

    private enum RevealScroll: Equatable {
        /// Scrolling the album's `card` to the top, at this offset.
        /// `stopsShort` says the content's end stops the offset short of the
        /// card's top: the scroll comes to the album once the album's detail
        /// opens, which gives the content the room to bring the card on top,
        /// as far as the content with the detail allows.
        case toAlbum(card: RevealedCard, offset: CGFloat, stopsShort: Bool)
        /// The scroll has come to rest at the album.
        case atAlbum
        /// Scrolling the track's row into view.
        case toRow
    }

    var anchor: AlbumGridAnchor? { state.anchor }

    /// Whether the grid stands at its top, where a change of the list keeps
    /// it.
    var isAtTop: Bool { state.offset <= 0 }

    /// What a change keeps where it is: the slot the grid keeps on top, and
    /// before there is one, the slot on top.
    var held: AlbumGridAnchor? { state.anchor ?? topSlot() }

    /// The height of the document the laid-out rows stand in, with the room
    /// above them for a card's ring.
    var contentHeight: CGFloat? {
        drawn.map { $0.pass.contentHeight + albumGridRingReach }
    }

    // MARK: Rows

    /// How far past the view the grid builds its rows, in view heights:
    /// whole steps of half a screen, so that the built span changes only once
    /// the scroll has gone half a screen, and the visible area stays three
    /// quarters of a screen inside it.
    private static let reach = BridgeAlbumGridReach(
        step: 0.5,
        above: 0.75,
        below: 2.25
    )

    /// Takes the list the grid lays out, with the names at its places, and
    /// lays its rows out at `metrics`, so that this layout pass and the grid's
    /// slots agree. An anchor on a placeholder takes its album once the row
    /// has loaded, and an anchor on `albumPlace`'s card moves to where core
    /// places that card. With `before`, what the grid drew before a change,
    /// the pass also says how the change moves. Until the grid has measured
    /// what its rows stand by, it lays out none.
    func lay(
        _ names: AlbumGridNames,
        at metrics: BridgeAlbumGridMetrics,
        albumPlace: (card: BridgeAlbumCard, place: BridgeAlbumPlace)?,
        before: BridgeAlbumGridBefore?
    ) {
        let laid = drawn
        var changed = false
        takeLoaded(names)
        let measures = measures(of: names, at: metrics)
        if let albumPlace {
            let before = state
            moveAnchor(
                on: albumPlace.card,
                to: Int(albumPlace.place.position),
                sectionId: albumPlace.place.sectionId,
                into: names,
                by: measures
            )
            changed = state != before
        }
        if let measures {
            let pass = names.model.list.pass(
                measures: measures,
                state: BridgeAlbumGridState(
                    anchor: coreAnchor(names),
                    offset: state.offset
                ),
                before: before
            )
            drawn = AlbumGridDrawn(
                metrics: metrics,
                pass: pass,
                names: names
            )
        }
        else {
            drawn = nil
        }
        if changed || !AlbumGridDrawn.sameRows(drawn, laid) {
            applyPending = true
        }
    }

    /// The anchor of a placeholder takes its album once the row has loaded,
    /// as after a drag of the scroll bar's thumb to rows the list had yet to
    /// read.
    private func takeLoaded(_ names: AlbumGridNames) {
        guard let anchor,
            case .placeholder(let position, let sectionId) = anchor.shows,
            names.sectionId(at: position) == sectionId,
            let shows = AlbumGridAnchorSlot(
                names.cell(.card(position: UInt64(position)))
            ),
            shows != anchor.shows
        else { return }
        state.anchor = AlbumGridAnchor(shows: shows, delta: anchor.delta)
        onAnchor()
    }

    /// Moves an anchor on `card` to `position`, in the group of the artist
    /// `sectionId`, where the rows of `names` have the card. An album's card
    /// in one artist's group is another card than its card in the next, so an
    /// anchor on that one stays. The card keeps its height on screen in the
    /// rows as `measures` lay them out, none while the grid lays out none. At
    /// its top the grid follows no card to another place or past a change of
    /// the artists' groups: it keeps none.
    private func moveAnchor(
        on card: BridgeAlbumCard,
        to position: Int,
        sectionId: String?,
        into names: AlbumGridNames,
        by measures: BridgeAlbumGridMeasures?
    ) {
        guard let anchor,
            case .album(card.albumId, let from, card.sectionId) = anchor.shows
        else { return }
        if isAtTop,
            position != from
                || names.model.sections != drawn?.names.model.sections
        {
            state.anchor = nil
            onAnchor()
            return
        }
        var delta = anchor.delta
        if position != from, let measures {
            delta =
                names.model.list
                .keepHeight(
                    anchor: BridgeAlbumGridAnchor(
                        slot: .card(UInt64(position)),
                        delta: delta
                    ),
                    drawnOffset: state.offset,
                    measures: measures
                )
                .delta
        }
        state.anchor = AlbumGridAnchor(
            shows: .album(
                albumId: card.albumId,
                position: position,
                sectionId: sectionId
            ),
            delta: delta
        )
    }

    /// Where the grid stands at rest: where the anchor is while a change waits
    /// to set the offset, and otherwise at the offset the person left, as far
    /// as the content's end allows with the heading collapsed as far as that
    /// offset collapses it.
    private func rest(_ pass: BridgeAlbumGridPass) -> BridgeAlbumGridStand {
        applyPending ? pass.anchored : pass.resting
    }

    /// The top of the detail of the album `albumId` in the document, where the
    /// rows put it; nil when the rows hold none.
    func documentTop(ofDetail albumId: String) -> CGFloat? {
        drawn?.frame(of: .detail(albumId: albumId))?.inDocument.minY
    }

    /// The offset that puts `slot`'s top `delta` points above the top, kept
    /// inside the content with the heading as far collapsed as that offset
    /// collapses it; nil when the rows hold no such slot.
    func offset(of slot: AlbumGridSlot, delta: CGFloat = 0) -> CGFloat? {
        guard let drawn, let frame = drawn.frame(of: slot) else { return nil }
        return drawn.laid.settle(offset: frame.minY + delta).offset
    }

    // MARK: Anchor

    /// The slot on top now, in the rows' own places.
    func topSlot() -> AlbumGridAnchor? {
        guard let drawn else { return nil }
        return drawn.laid.scrolled(offset: state.offset).anchor
            .map(drawn.names.anchor)
    }

    /// Keeps `shows` where it is on screen from now on, `delta` points past
    /// the top.
    func anchor(_ shows: AlbumGridAnchorSlot, delta: CGFloat = 0) {
        state.anchor = AlbumGridAnchor(shows: shows, delta: delta)
        applyAndRequestLayout()
    }

    /// Keeps the card at `position` in the group of `sectionId`, which shows
    /// the album `albumId`, where it stands on screen now.
    func anchorCard(albumId: String, position: Int, sectionId: String?) {
        guard let drawn,
            let frame = drawn.frame(
                of: .position(position, sectionId: sectionId)
            )
        else { return }
        state.anchor = AlbumGridAnchor(
            shows: .album(
                albumId: albumId,
                position: position,
                sectionId: sectionId
            ),
            delta: state.offset - frame.minY
        )
        applyPending = true
    }

    /// Keeps the slot on top where it is on screen from now on.
    func anchorTopSlot() {
        guard let top = topSlot() else { return }
        anchor(top.shows, delta: top.delta)
    }

    /// Ends the anchor: a new list holds no slot the anchor names.
    func release() {
        awaitsInput = true
        state.anchor = nil
        applyAndRequestLayout()
    }

    /// The album on top has left the list: the grid keeps no slot on top, and
    /// its scroll stays at its offset.
    func albumOnTopLeft() {
        state.anchor = nil
    }

    /// The grid draws another list: the anchor is on what `shows` names,
    /// `delta` points past the view's top.
    func carryAnchor(to shows: AlbumGridAnchorSlot, delta: CGFloat) {
        awaitsInput = true
        state.anchor = AlbumGridAnchor(shows: shows, delta: delta)
        applyAndRequestLayout()
    }

    /// Whether the anchor stands in the next list while the grid's input still
    /// holds the rows of the list it drew: the layout pass waits for the input
    /// of the next list, so that no frame draws the old rows at the next
    /// list's scroll.
    private(set) var awaitsInput = false

    /// The grid's input has come: it holds the rows the anchor stands in.
    func inputArrived() {
        awaitsInput = false
    }

    /// Sets the scroll from the anchor in the next layout pass, and draws the
    /// grid again.
    private func applyAndRequestLayout() {
        applyPending = true
        requestLayout()
    }
}

/// What the grid hands core for a layout pass.
extension AlbumGridViewport {
    /// What core lays the rows of `names` out from, nil until the grid has
    /// measured a card with and without its artist line, a heading when it
    /// shows one, and the detail.
    private func measures(
        of names: AlbumGridNames,
        at metrics: BridgeAlbumGridMetrics
    ) -> BridgeAlbumGridMeasures? {
        guard let area, let cardText = heights.cardText,
            let cardTextWithoutArtists = heights.cardTextWithoutArtists
        else { return nil }
        var heading: CGFloat = 0
        if !names.model.sections.isEmpty {
            guard let measured = heights.heading else { return nil }
            heading = measured
        }
        var detail: BridgeAlbumGridOpenDetail?
        if let card = names.detail {
            guard let height = heights.details[card.key] else { return nil }
            detail = BridgeAlbumGridOpenDetail(
                position: UInt64(card.position),
                height: height
            )
        }
        return BridgeAlbumGridMeasures(
            metrics: metrics,
            heights: BridgeAlbumGridRowHeights(
                cardText: cardText,
                cardTextWithoutArtists: cardTextWithoutArtists,
                heading: heading
            ),
            detail: detail,
            area: area,
            reach: Self.reach
        )
    }

    /// The anchor as core takes it, nil when `names` have no place for what
    /// it keeps, which is logged.
    private func coreAnchor(_ names: AlbumGridNames)
        -> BridgeAlbumGridAnchor?
    {
        guard let anchor else { return nil }
        guard let slot = names.coreSlot(keeping: anchor.shows) else {
            albumGridViewportLogger.info(
                "The rows hold no place for the slot on top, \(String(describing: anchor.slot)); the scroll stays at its offset"
            )
            return nil
        }
        return BridgeAlbumGridAnchor(slot: slot, delta: anchor.delta)
    }

    /// How the anchor on `start`'s card goes into the rows of `names`, which
    /// differ from the drawn ones by `change`. Core has `placed` the card, and
    /// the latest window of the list those rows come from says `window` of
    /// it. The grid lets go of its slot when it lacks a height to lay those
    /// rows out with, which is a bug: it drew rows from the same heights.
    func carried(
        from start: AlbumGridCarryStart,
        into names: AlbumGridNames,
        placed: BridgeAlbumGridPlaced,
        window: BridgeAlbumGridWindowMark?,
        change: BridgeAlbumGridChange
    ) -> BridgeAlbumGridCarry {
        guard let measures = measures(of: names, at: start.drawn.metrics)
        else {
            reportBug(
                "carry the album on top into other rows",
                "the grid has drawn rows and lacks a height to lay other rows out with"
            )
            return .release
        }
        return names.model.list.carry(
            kept: BridgeAlbumGridKeptCard(
                anchor: BridgeAlbumGridAnchor(
                    slot: .card(UInt64(start.position)),
                    delta: start.delta
                ),
                placed: placed,
                window: window,
                offset: state.offset
            ),
            change: change,
            measures: measures
        )
    }
}

/// The grid's animated changes.
extension AlbumGridViewport {
    /// A change of the rows that lands at once, in one layout pass, with the
    /// slot on top where it is on screen.
    func applied(_ change: () -> Void) {
        applyDuringLayout(change)
        requestLayout()
    }

    /// Runs `change` as an animated change. The grid starts the
    /// animation in the first layout pass whose rows differ from the rows
    /// before `change`, once the change has reached the grid; `armed` says
    /// the change has reached it already. The pass sets the scroll offset
    /// where the change ends.
    func animated(
        armed: Bool = false,
        _ change: () -> Void
    ) {
        guard animatesChanges, !reducesMotion else {
            applied(change)
            return
        }
        startMotion(sidePane: false, armed: armed, change)
        requestLayout()
    }

    /// Keeps the top slot in place while the current pass opens a detail.
    func detailOpensDuringLayout() {
        if animatesChanges, !reducesMotion {
            startMotion(sidePane: false, armed: true) {}
        }
        else {
            applyDuringLayout {}
        }
    }

    /// Starts the motion of a change of the columns' width that a layout
    /// pass found, which has reached the grid: a window resize or the side
    /// pane brings it, with no SwiftUI update whose transaction could turn
    /// animations off.
    func widthMoves(sidePane: Bool) {
        guard !reducesMotion else {
            applied {}
            return
        }
        startMotion(sidePane: sidePane, armed: true) {}
        requestLayout()
    }

    private func startMotion(
        sidePane: Bool,
        armed: Bool,
        _ change: () -> Void
    ) {
        keepTopSlot()
        changing = true
        beginMotion(sidePane)
        change()
        if armed {
            armMotion()
        }
    }

    /// Keeps the slot on top from now on, when the grid keeps none.
    func keepTopSlot() {
        state.anchor = held
    }

    private func applyDuringLayout(_ change: () -> Void) {
        keepTopSlot()
        change()
        applyPending = true
    }

    /// The first layout pass of the animated change that began has run:
    /// it started the change's animation, or the change moved no row.
    func motionStarted() {
        changing = false
    }
}

/// The grid's scroll view: its layout pass and what it reports.
extension AlbumGridViewport {
    /// The content's ends stop the scroll short of the anchor: the slot on top
    /// where it stopped is the anchor now, none where it stopped at the top,
    /// so that the next change keeps what the screen shows, not a place the
    /// content cannot reach. A reveal's scroll to its album keeps the album's
    /// card the anchor: the album's detail opens under the card and gives the
    /// content the room that brings the card to the top, on the opening's
    /// spring.
    private func anchorAtStop() {
        if case .toAlbum = revealScroll { return }
        guard let drawn, let anchor = state.anchor,
            !awaitsAnchoredAlbum(in: drawn),
            let frame = drawn.frame(of: anchor.slot),
            abs(frame.minY + anchor.delta - state.offset) >= 0.5
        else { return }
        state.anchor = topSlot()
    }

    /// Whether the grid keeps an album on top that `drawn`'s rows have no
    /// place for. The anchor then sets the offset in the first pass whose
    /// rows and core's place agree on where the album stands.
    private func awaitsAnchoredAlbum(in drawn: AlbumGridDrawn) -> Bool {
        guard let anchor, case .album = anchor.shows else { return false }
        return drawn.names.coreSlot(keeping: anchor.shows) == nil
    }

    /// One layout pass of the grid, once the rows are laid (`lay`): places
    /// the heading and the scroll view under it, sets the document's size,
    /// places the slots in it and, for a change of the rows that is not
    /// animated, sets the scroll offset from where `place` puts the anchor,
    /// so that all reach the screen in the same frame.
    ///
    /// `placeHeading` takes where the change ends, or where the grid rests,
    /// nil with no rows, places the heading where this frame shows it and the
    /// scroll view under it, and returns that place.
    /// `placeSlots` places the slots of the pass, none with no rows; it runs
    /// once the document has its size and before the offset is set.
    func layoutPass(
        scrollView: NSScrollView,
        document: NSView,
        metrics: BridgeAlbumGridMetrics,
        placeHeading: (BridgeAlbumGridStand?) -> AlbumGridHeadingPlace,
        placeSlots: (AlbumGridDrawn?) -> Void
    ) {
        let clip = scrollView.contentView
        self.metrics = metrics
        writing = true
        // How far the scroll view lets the person scroll before the heading
        // moves it.
        let reach = max(0, document.frame.height - clip.bounds.height)
        guard let drawn else {
            passWithNoRows(
                clip: clip,
                document: document,
                placeHeading: placeHeading,
                placeSlots: placeSlots
            )
            return
        }
        let pass = drawn.pass
        let rest = rest(pass)
        builtSpan = pass.built
        drawnHeading = placeHeading(rest)
        let size = clip.bounds.size
        visibleHeight = size.height
        var target: CGFloat?
        let height = pass.contentHeight + albumGridRingReach
        if applyPending
            || (!bouncing(reach: reach)
                && abs(rest.offset - state.offset) >= 0.5)
        {
            target = rest.offset
        }
        document.setFrameSize(NSSize(width: size.width, height: height))
        placeSlots(drawn)
        if let target {
            applyPending = awaitsAnchoredAlbum(in: drawn)
            state.offset = target
            anchorAtStop()
        }
        writeOffset(to: scrollView)
        writing = false
        if target != nil {
            onMove(
                AlbumGridScroll(
                    offset: state.offset,
                    visibleHeight: size.height,
                    contentHeight: height
                )
            )
        }
        tellRowRoom()
        tellRevealMoved()
    }

    /// Sets the scroll view's offset to the one the pass means: a new size
    /// of the scroll view lets AppKit move the clip's offset into the content
    /// otherwise.
    private func writeOffset(to scrollView: NSScrollView) {
        let clip = scrollView.contentView
        guard abs(clip.bounds.origin.y - state.offset) >= 0.5 else { return }
        clip.setBoundsOrigin(NSPoint(x: clip.bounds.origin.x, y: state.offset))
        scrollView.reflectScrolledClipView(clip)
    }

    /// The layout pass of a grid with no rows yet: the heading open, an
    /// empty document and no slots.
    private func passWithNoRows(
        clip: NSClipView,
        document: NSView,
        placeHeading: (BridgeAlbumGridStand?) -> AlbumGridHeadingPlace,
        placeSlots: (AlbumGridDrawn?) -> Void
    ) {
        drawnHeading = placeHeading(nil)
        let size = clip.bounds.size
        visibleHeight = size.height
        document.setFrameSize(NSSize(width: size.width, height: 0))
        placeSlots(nil)
        writing = false
    }

    /// Whether the person's scroll stands past the content's ends, which the
    /// scroll view allows while it bounces at an end in the person's scroll:
    /// `reach` is the farthest the scroll view lets the scroll go. The pass
    /// leaves such an offset to the scroll view, which brings it back.
    private func bouncing(reach: CGFloat) -> Bool {
        phase != .idle && (state.offset < 0 || state.offset > reach)
    }

    /// Tells `onRowRoom` once the content has room for the row held below
    /// it. The grid scrolls to the row and asks for another layout pass,
    /// which runs once this one ends.
    private func tellRowRoom() {
        guard let held = rowAwaitingRoom,
            let frame = documentFrame(of: held.row, inDetailOf: held.albumId)
        else { return }
        rowAwaitingRoom = nil
        onRowRoom(held, frame)
    }

    /// The scroll view's clip view moved to `offset`.
    func clipMoved(to offset: CGFloat, in scrollView: NSScrollView) {
        guard !writing else { return }
        scrolled(to: offset)
        guard let document = scrollView.documentView else {
            preconditionFailure("the grid's scroll view has no document")
        }
        onMove(
            AlbumGridScroll(
                offset: offset,
                visibleHeight: scrollView.contentView.bounds.height,
                contentHeight: document.frame.height
            )
        )
        // The pinned strip moves with the scroll, which runs no pass when it
        // needs no new rows.
        (scrollView.documentView as? AlbumGridDocumentView)?
            .scrollPinnedStrip()
        #if DEBUG
            // A scroll that needs no new rows runs no layout pass: the UI
            // test's recording still shows where the scroll stands.
            (scrollView.documentView as? AlbumGridDocumentView)?
                .recordPass()
        #endif
    }

    /// The scroll stands at `offset` and the person put it there: the slot on
    /// top is the anchor from now on, none at the grid's top. The grid lays
    /// out again once the scroll collapses the heading to another place, or
    /// has gone far enough to change the span of rows it builds.
    func scrolled(to offset: CGFloat) {
        state.offset = offset
        guard let drawn else {
            requestLayout()
            return
        }
        let scrolled = drawn.laid.scrolled(offset: offset)
        state.anchor = scrolled.anchor.map(drawn.names.anchor)
        if scrolled.collapse != drawnHeading.collapse
            || scrolled.built != builtSpan
        {
            requestLayout()
        }
    }
}

/// The reveal of an album or a track: where the grid has come in showing it.
extension AlbumGridViewport {
    /// The scroll view's scroll phase is `new`. Returns whether this brings
    /// the grid to the revealed album: the scroll view comes to rest there.
    func setPhase(_ new: ScrollPhase) -> Bool {
        phase = new
        return revealArrivedInPlace()
    }

    /// The grid scrolls to `offset` for the revealed track's row in the
    /// detail of `albumId`; the detail is the anchor, so that the row stays
    /// where the scroll puts it while the detail grows or shrinks to its
    /// height. A scroll to the top keeps none: the rows above the detail keep
    /// their places while it takes its height.
    func scrollsToRow(at offset: CGFloat, inDetailOf albumId: String) {
        revealScroll = .toRow
        scrolled(to: offset)
        if !isAtTop,
            let frame = drawn?.frame(of: .detail(albumId: albumId))
        {
            anchor(.detail(albumId: albumId), delta: offset - frame.minY)
        }
        applyPending = true
        requestLayout()
    }

    /// The revealed track's row stands below the content for now: the next
    /// layout pass that gives the content room for it tells `onRowRoom`.
    /// Nil when the row is placed, or no reveal waits for it.
    func holdRowBelowContent(_ row: RowBelowContent?) {
        rowAwaitingRoom = row
    }

    /// `row`'s frame in the document, where `row` stands in the slot of the
    /// detail of `albumId`; nil while the detail is not laid out or the
    /// content stops short of the row.
    func documentFrame(of row: PlacedRowFrame, inDetailOf albumId: String)
        -> CGRect?
    {
        guard let contentHeight, let top = documentTop(ofDetail: albumId)
        else { return nil }
        let frame = row.frame.offsetBy(dx: 0, dy: top)
        return frame.maxY <= contentHeight + 0.5 ? frame : nil
    }

    /// Takes the revealed track's row as a layout placed it. Returns whether
    /// this brings the grid to the revealed album: the scroll stands at the
    /// album's offset.
    func placeRevealedRow(_ row: PlacedTrackRow?) -> Bool {
        revealRow = row
        guard row != nil else { return false }
        return revealArrivedInPlace()
    }

    /// Whether the detail of `albumId` stands in the span of rows the grid
    /// builds, so that it lays its rows out.
    func isBuilt(detailOf albumId: String) -> Bool {
        guard let frame = drawn?.frame(of: .detail(albumId: albumId)),
            let span = builtSpan
        else { return false }
        return frame.maxY > span.top && frame.minY < span.bottom
    }

    /// The revealed album stands where the grid shows it already: the
    /// track's row is measured as the detail lays it out, with no scroll to
    /// the album first.
    func revealStaysAtAlbum() {
        revealScroll = .atAlbum
    }

    /// The revealed track's row as the scroll to it stands now, while the
    /// grid scrolls to the row; nil otherwise.
    func rowAfterScroll() -> PlacedTrackRow? {
        guard case .toRow = revealScroll, let row = revealRow else {
            return nil
        }
        let placed = PlacedTrackRow(
            trackId: row.trackId,
            frame: row.frame,
            scroll: scroll
        )
        revealRow = placed
        return placed
    }

    /// The offset that puts the revealed album's `card` on top, as far as the
    /// content's end allows, and whether the content's end stops it short of
    /// the card's top; nil when the rows hold no slot for the card.
    func revealOffset(of card: RevealedCard)
        -> (offset: CGFloat, stopsShort: Bool)?
    {
        guard let top = drawn?.frame(of: card.slot)?.minY,
            let offset = offset(of: card.slot)
        else { return nil }
        return (offset, top - offset >= 0.5)
    }

    /// The grid scrolls the revealed album's `card` to `offset`, where
    /// `revealOffset` puts it; `stopsShort` says the content's end stops that
    /// offset short of the card's top. Returns whether the scroll stands
    /// there already, where the scroll moves nothing: the grid is at the
    /// album.
    func revealScrolls(
        to card: RevealedCard,
        at offset: CGFloat,
        stopsShort: Bool
    ) -> Bool {
        revealScroll = .toAlbum(
            card: card,
            offset: offset,
            stopsShort: stopsShort
        )
        return revealArrivedInPlace()
    }

    /// Tells `onRevealMoved` once a layout pass places the card the reveal
    /// scrolls to at another offset than the one it scrolls to, or nowhere:
    /// the offset stops at the end of the content, which grows as the
    /// album's detail opens. The grid scrolls to the card again, and asks
    /// for another layout pass, which runs once this one ends.
    private func tellRevealMoved() {
        guard case .toAlbum(let card, let offset, _) = revealScroll else {
            return
        }
        if let now = self.offset(of: card.slot), abs(now - offset) < 0.5 {
            return
        }
        onRevealMoved(card)
    }

    /// Returns whether the scroll to the revealed album, or a scroll it did
    /// not need, has just brought the grid there: the scroll stands at the
    /// album's offset while the scroll view is idle and no layout change
    /// waits to move it, and the card stands on top, or the album's detail
    /// is open in the rows where the content's end stops the card short of
    /// the top.
    func revealArrivedInPlace() -> Bool {
        guard phase == .idle, !applyPending,
            case .toAlbum(let card, let offset, let stopsShort) = revealScroll,
            abs(offset - state.offset) < 0.5,
            !stopsShort || drawn?.names.detail?.albumId == card.albumId
        else { return false }
        revealScroll = .atAlbum
        return true
    }

    /// `trackId`'s row, laid out; `arrived` asks only once the grid has
    /// scrolled to the revealed album, from then on through its scroll to
    /// the row.
    func revealedRow(of trackId: String, arrived: Bool = false)
        -> PlacedTrackRow?
    {
        guard let revealRow, revealRow.trackId == trackId else { return nil }
        guard arrived else { return revealRow }
        switch revealScroll {
        case .atAlbum, .toRow:
            return revealRow
        case .toAlbum, nil:
            return nil
        }
    }

    /// The scroll the grid is in: its offset, the height it shows and the
    /// offsets its content scrolls between.
    var scroll: AlbumGridScroll {
        AlbumGridScroll(
            offset: state.offset,
            visibleHeight: visibleHeight,
            contentHeight: contentHeight ?? 0
        )
    }

    /// The grid has shown what the reveal names, or starts showing it again:
    /// no scroll of the reveal's is on its way.
    func endRevealScroll() {
        revealScroll = nil
    }
}

extension CGFloat {
    fileprivate func clamped(to range: ClosedRange<CGFloat>) -> CGFloat {
        Swift.min(Swift.max(self, range.lowerBound), range.upperBound)
    }
}

extension AlbumGridViewport {
    /// The side pane starts to move: the cards move to the columns of the
    /// width the grid has once the pane stops, on the pane's spring. The slot
    /// the person last scrolled to stays the one on top, so that the pane
    /// closing brings back what it opened over; with none yet, the slot on
    /// top now.
    func paneMoves() {
        if anchor == nil {
            anchorTopSlot()
            onAnchor()
        }
        widthMoves(sidePane: true)
    }
}
