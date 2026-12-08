import AppKit
import BaeKit
import SwiftUI

/// A grid slot the scroll can keep on top.
enum AlbumGridSlot: Hashable {
    /// The album slot at a list position, in the group of the artist
    /// `sectionId` when the grid groups by artist.
    case position(Int, sectionId: String? = nil)
    /// The open album's detail.
    case detail(albumId: String)
}

/// What the slot the grid keeps on top shows.
enum AlbumGridAnchorSlot: Equatable {
    /// The card of the album `albumId` at a list position, in the group of
    /// the artist `sectionId` when the grid groups by artist. The grid
    /// follows the album to its new position, as core places it, when rows
    /// come or go above it. `takesTopSlot` names an album at its place in a
    /// new list, where the album can stand anywhere in its row: the next keep
    /// moves the anchor to the first slot of the row on top.
    case album(
        albumId: String,
        position: Int,
        sectionId: String?,
        takesTopSlot: Bool = false
    )
    /// The placeholder at a list position, whose row has not loaded.
    case placeholder(position: Int, sectionId: String?)
    /// The open album's detail.
    case detail(albumId: String)

    /// What `cell` shows, when the grid can keep it on top: an album's
    /// card, a placeholder or the detail, never a heading or a filler.
    init?(_ cell: AlbumGridCell) {
        switch cell {
        case .album(let position, let albumId, let sectionId):
            self = .album(
                albumId: albumId,
                position: position,
                sectionId: sectionId
            )
        case .placeholder(let position, let sectionId):
            self = .placeholder(position: position, sectionId: sectionId)
        case .detail(let albumId):
            self = .detail(albumId: albumId)
        case .heading, .filler, .sectionFiller:
            return nil
        }
    }

    /// Whether the next keep moves the anchor to the first slot of its row.
    var takesTopSlot: Bool {
        if case .album(_, _, _, true) = self { return true }
        return false
    }

    /// This slot once its row's first slot is the anchor.
    var settled: AlbumGridAnchorSlot {
        guard case .album(let albumId, let position, let sectionId, _) = self
        else { return self }
        return .album(
            albumId: albumId,
            position: position,
            sectionId: sectionId
        )
    }

    var slot: AlbumGridSlot {
        switch self {
        case .album(_, let position, let sectionId, _),
            .placeholder(let position, let sectionId):
            .position(position, sectionId: sectionId)
        case .detail(let albumId):
            .detail(albumId: albumId)
        }
    }
}

/// The slot the grid keeps where it is on screen, and how far the scroll
/// stands past the slot's top.
struct AlbumGridAnchor: Equatable {
    let shows: AlbumGridAnchorSlot
    var delta: CGFloat

    var slot: AlbumGridSlot { shows.slot }
}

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
/// one layout pass (`layoutPass`), from `AlbumGridPlace.place`. A change of
/// the grid's own sets them where the change ends, and the grid moves the
/// cards there on Core Animation springs. The side pane's motion holds the
/// offset and lifts the rows by `shift()` until the pane stops. The viewport
/// reports a move of the scroll view that the grid did not make as the
/// person's.
///
/// A reference the view holds rather than view state: the scroll reports on
/// every scrolled frame, and nothing the grid draws reads it.
@MainActor
final class AlbumGridViewport {
    private(set) var state = AlbumGridScrollState()
    /// The rows the grid last laid out, and the slots they hold.
    private(set) var rows: AlbumGridRows?
    private(set) var layout: AlbumGridLayout?
    /// The grid's area, with the heading at its top, as the last layout pass
    /// had it.
    var area: AlbumGridArea?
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
    private var rowAwaitingRoom: RowAwaitingRoom = .none
    /// How far the grid's scroll to the revealed album has come, so the
    /// track's row is measured where that scroll stops, not on the way
    /// there; nil while the grid scrolls for no reveal.
    private var revealScroll: RevealScroll? {
        didSet {
            // A tell that waits for the pass to end belongs to the scroll
            // it was made for.
            if case .toAlbum(_, _, let tell?) = oldValue {
                tell.cancel()
            }
        }
    }
    /// What the scroll view is doing: a scroll is on its way until this is
    /// idle again.
    private var phase: ScrollPhase = .idle
    /// Whether an animated change has begun whose first layout pass has
    /// not run yet.
    private var changing = false
    /// Whether the side pane's motion runs: until it ends, the rows stand
    /// lifted by `shift()` and the scroll stays where it is.
    private var paneMoving = false
    /// Whether an animated change has begun and not reached its first
    /// layout pass, or the side pane's motion runs.
    var animating: Bool { changing || paneMoving }
    /// Whether the next layout pass sets the scroll offset from `place`.
    private var applyPending = false
    /// Whether the grid is writing the scroll view's geometry: its bounds
    /// change is the grid's own.
    private var writing = false
    /// The span of rows the grid last built.
    private var builtSpan: ClosedRange<CGFloat>?
    /// The heights of the rows that the column widths do not give, as the
    /// grid's last layout pass measured them.
    var heights = AlbumGridRowHeights()
    /// The columns the grid's last layout pass laid the rows out in.
    private(set) var metrics: AlbumGridMetrics?
    /// The screen the list's window last fit, as a layout pass measured it.
    private(set) var screen: AlbumGridScreen?

    /// Whether the views above the grid let it animate the changes their
    /// updates bring: not while they turn animations off, as a test does. A
    /// change of the columns' width comes from the window with no update of
    /// theirs, and moves whatever this says (`widthMoves`).
    var animatesChanges = true

    /// A scroll view takes this viewport: the first layout pass of a scroll
    /// view that starts at the top sets its offset from the viewport's
    /// state, so that a grid built again stands where the last one stood.
    func attached() {
        applyPending = true
    }

    /// Tells the grid that an animated change of `kind` begins, before the
    /// change reaches its rows.
    var beginMotion: (AlbumGridMotion.Kind) -> Void = { _ in }
    /// Asks the scroll view for a layout pass.
    var requestLayout: () -> Void = {}
    /// Makes the scroll view take the keys, so that Esc works right after a
    /// click on a card.
    var focus: () -> Void = {}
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
    /// A layout pass measured another screen: the list's window fits it.
    var onScreen: (AlbumGridScreen) -> Void = { _ in }
    #if DEBUG
        /// An animated change came to rest, or moved no row.
        var onRest: () -> Void = {}
    #endif

    /// A revealed track's row, in the slot of its album's detail.
    struct RowBelowContent: Equatable {
        let albumId: String
        let row: PlacedRowFrame
    }

    private enum RowAwaitingRoom {
        case none
        /// The row waits for a layout pass that gives the content room.
        case held(RowBelowContent)
        /// The content has room; the tell to `onRowRoom` waits for the
        /// layout pass to end.
        case telling(RowBelowContent, Task<Void, Never>)
    }

    /// The card of the album a reveal scrolls to.
    struct RevealedCard: Equatable {
        let albumId: String
        let position: Int
        let sectionId: String?

        var slot: AlbumGridSlot { .position(position, sectionId: sectionId) }
    }

    private enum RevealScroll: Equatable {
        /// Scrolling the album's `card` to the top, at this offset. `tell` is
        /// the tell of `onRevealMoved` that waits for the layout pass to
        /// end, once the card stands at another offset.
        case toAlbum(
            card: RevealedCard,
            offset: CGFloat,
            tell: Task<Void, Never>?
        )
        /// The scroll has come to rest at the album.
        case atAlbum
        /// Scrolling the track's row into view.
        case toRow
    }

    var anchor: AlbumGridAnchor? { state.anchor }

    /// The height of the content the laid-out rows stand in.
    var contentHeight: CGFloat? { rows?.contentHeight }

    // MARK: Rows

    /// Takes the rows the grid lays out and the slots they hold, as the grid
    /// draws them, so that this layout pass and the grid's slots agree. A
    /// new column count puts the anchor on top unless an animated change
    /// carries it. An anchor on `albumPlace`'s card moves to where core
    /// places that card.
    func lay(
        _ rows: AlbumGridRows?,
        of layout: AlbumGridLayout,
        albumPlace: (card: AlbumGridCard, place: BridgeAlbumPlace)?
    ) {
        let laid = self.rows
        self.rows = rows
        self.layout = layout
        var changed = rows != laid
        if let rows, let laid, rows.columnCount != laid.columnCount,
            !animating
        {
            state = AlbumGridPlace.step(
                state,
                .columnsChanged,
                rows: rows,
                layout: layout
            )
        }
        if let albumPlace {
            let before = state
            state = AlbumGridPlace.step(
                state,
                .albumMoved(
                    card: albumPlace.card,
                    position: Int(albumPlace.place.position),
                    sectionId: albumPlace.place.sectionId,
                    takesTopSlot: false
                ),
                rows: rows,
                layout: layout
            )
            changed = changed || state != before
        }
        if let rows, let anchor, anchor.shows.takesTopSlot {
            state.anchor = AlbumGridPlace.firstOfRow(
                anchor,
                rows: rows,
                layout: layout
            )
            changed = true
        }
        if changed {
            applyPending = true
        }
    }

    /// Where the grid puts its content, its scroll and the heading above it.
    func placed() -> AlbumGridPlaced? {
        guard let rows, let layout, let area else { return nil }
        return AlbumGridPlace.place(
            state,
            rows: rows,
            layout: layout,
            area: area
        )
    }

    /// How far every row stands above its place while the side pane's
    /// motion runs, so that the anchor stays where it is on screen while the
    /// offset stays where it is.
    func shift() -> CGFloat {
        guard paneMoving, let placed = placed() else { return 0 }
        return placed.offset - state.offset
    }

    /// The grid built `span` of its rows.
    func drew(_ span: ClosedRange<CGFloat>) {
        builtSpan = span
    }

    /// The top of the detail of the album `albumId` in the document, where the
    /// rows put it; nil when the rows hold none.
    func documentTop(ofDetail albumId: String) -> CGFloat? {
        guard let rows,
            let index = layout?.index(of: .detail(albumId: albumId)),
            let top = rows.top(ofSlot: index)
        else { return nil }
        return albumGridRingReach + top
    }

    /// The offset that puts `slot`'s top `delta` points above the top, kept
    /// inside the content with the heading as far collapsed as that offset
    /// collapses it; nil when the rows hold no such slot.
    func offset(of slot: AlbumGridSlot, delta: CGFloat = 0) -> CGFloat? {
        guard let rows, let area, let index = layout?.index(of: slot),
            let target = rows.offset(ofSlot: index, delta: delta)
        else { return nil }
        return
            AlbumGridPlace.settle(
                target,
                contentHeight: rows.contentHeight,
                area: area
            )
            .offset
    }

    // MARK: Anchor

    /// The slot on top now, in the rows' own places.
    func topSlot() -> AlbumGridAnchor? {
        guard let rows, let layout else { return nil }
        return AlbumGridPlace.topSlot(
            rows: rows,
            layout: layout,
            at: state.offset + shift()
        )
    }

    /// Keeps `shows` where it is on screen from now on, `delta` points past
    /// the top.
    func anchor(_ shows: AlbumGridAnchorSlot, delta: CGFloat = 0) {
        apply(.anchored(shows, delta: delta))
    }

    /// Keeps the card at `position` in the group of `sectionId`, which shows
    /// the album `albumId`, where it stands on screen now.
    func anchorCard(albumId: String, position: Int, sectionId: String?) {
        guard let rows, let layout,
            let index = layout.index(
                of: .position(position, sectionId: sectionId)
            ),
            let top = rows.top(ofSlot: index)
        else { return }
        let past = state.offset + shift() - albumGridRingReach - top
        anchor(
            .album(albumId: albumId, position: position, sectionId: sectionId),
            delta: past
        )
    }

    /// Keeps the slot on top where it is on screen from now on.
    func anchorTopSlot() {
        guard let top = topSlot() else { return }
        anchor(top.shows, delta: top.delta)
    }

    /// Ends the anchor: a new list holds no slot the anchor names.
    func release() {
        awaitsInput = true
        apply(.released)
    }

    /// The anchored `card`'s album stands at `position`, in the group of the
    /// artist `sectionId`, in a new list: the anchor follows it there, and
    /// moves to the first slot of the album's row once the rows hold it.
    func carryAnchoredAlbum(
        _ card: AlbumGridCard,
        to position: Int,
        sectionId: String?
    ) {
        awaitsInput = true
        apply(
            .albumMoved(
                card: card,
                position: position,
                sectionId: sectionId,
                takesTopSlot: true
            )
        )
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

    /// Changes the anchor by `event`, sets the scroll from the new anchor in
    /// the next layout pass, and draws the grid again.
    private func apply(_ event: AlbumGridEvent) {
        state = AlbumGridPlace.step(state, event, rows: rows, layout: layout)
        applyPending = true
        requestLayout()
    }
}

/// The grid's animated changes.
extension AlbumGridViewport {
    /// A change of the rows that lands at once, in one layout pass, with the
    /// slot on top where it is on screen.
    func applied(_ change: () -> Void) {
        if state.anchor == nil {
            state.anchor = topSlot()
        }
        change()
        applyPending = true
        requestLayout()
    }

    /// Runs `change` as an animated change of `kind`. The grid starts the
    /// animation in the first layout pass whose rows differ from the rows
    /// before `change`, once the change has reached the grid; `armed` says
    /// the change has reached it already. A change of the grid's own sets
    /// the scroll offset in that pass. The side pane's motion lifts the rows
    /// the change leaves by `shift()` while the pane moves, and the scroll
    /// stays where it is; once the pane stops, the rows take their places
    /// and the scroll moves by the shift, in one layout pass.
    func animated(
        _ kind: AlbumGridMotion.Kind,
        armed: Bool = false,
        _ change: () -> Void
    ) {
        guard animatesChanges else {
            applied(change)
            return
        }
        startMotion(kind, armed: armed, change)
    }

    /// Starts the motion of a change of the columns' width that a layout
    /// pass found, which has reached the grid: a window resize or the side
    /// pane brings it, with no SwiftUI update whose transaction could turn
    /// animations off.
    func widthMoves(_ kind: AlbumGridMotion.Kind) {
        startMotion(kind, armed: true) {}
    }

    private func startMotion(
        _ kind: AlbumGridMotion.Kind,
        armed: Bool,
        _ change: () -> Void
    ) {
        if state.anchor == nil {
            state.anchor = topSlot()
        }
        changing = true
        if kind == .pane {
            paneMoving = true
        }
        beginMotion(kind)
        change()
        if armed {
            armMotion()
        }
        requestLayout()
    }

    /// The first layout pass of the animated change that began has run:
    /// it started the change's animation, or the change moved no row.
    func motionStarted() {
        changing = false
    }

    /// The side pane's motion has ended, or a change of the grid's own
    /// takes over from it: the rows take their places.
    func paneMotionEnded() {
        guard paneMoving else { return }
        paneMoving = false
        applyPending = true
    }
}

/// The grid's scroll view: its layout pass and what it reports.
extension AlbumGridViewport {
    /// The content's ends stop the scroll short of the anchor: the slot on top
    /// where it stopped is the anchor now, so that the next change keeps what
    /// the screen shows, not a place the content cannot reach.
    private func anchorAtStop(shift: CGFloat) {
        guard let rows, let layout, let anchor = state.anchor,
            let index = layout.index(of: anchor.slot),
            let top = rows.top(ofSlot: index),
            abs(albumGridRingReach + top + anchor.delta - state.offset) >= 0.5
        else { return }
        state = AlbumGridPlace.step(
            state,
            .scrolled(offset: state.offset, shift: shift),
            rows: rows,
            layout: layout
        )
    }

    /// One layout pass of the grid, once the rows are laid (`lay`): places
    /// the heading and the scroll view under it, sets the document's size,
    /// places the slots in it and, for a change of the rows that is not
    /// animated, sets the scroll offset from where `place` puts the anchor,
    /// so that all reach the screen in the same frame.
    ///
    /// `placeHeading` takes the collapse at which the change ends, or at
    /// which the grid rests, places the heading where this frame shows it and
    /// the scroll view under it, and returns that place.
    /// `placeSlots` places the slots for `placed`, lifted by `shift`; it runs
    /// once the document has its size and before the offset is set.
    func layoutPass(
        scrollView: NSScrollView,
        document: NSView,
        metrics: AlbumGridMetrics,
        placeHeading: (CGFloat) -> AlbumGridHeadingPlace,
        placeSlots: (AlbumGridPlaced, CGFloat) -> Void
    ) {
        let clip = scrollView.contentView
        self.metrics = metrics
        writing = true
        // How far the scroll view lets the person scroll before the heading
        // moves it.
        let reach = max(0, document.frame.height - clip.bounds.height)
        guard let placed = placed(), let rest = rest() else {
            passWithNoRows(
                clip: clip,
                document: document,
                placeHeading: placeHeading,
                placeSlots: placeSlots
            )
            return
        }
        drew(placed.builtSpan)
        drawnHeading = placeHeading(rest.collapse)
        let size = clip.bounds.size
        visibleHeight = size.height
        let shift = shift()
        var target: CGFloat?
        let height: CGFloat
        if paneMoving {
            // Tall enough for the offset to stay where it is while the
            // heading gives the scroll view more room.
            height = max(
                document.frame.height,
                placed.contentHeight - shift,
                state.offset + size.height
            )
        }
        else {
            height = rest.contentHeight
            if applyPending
                || (!bouncing(reach: reach)
                    && abs(rest.offset - state.offset) >= 0.5)
            {
                target = rest.offset
            }
        }
        document.setFrameSize(NSSize(width: size.width, height: height))
        placeSlots(placed, shift)
        if let target {
            applyPending = false
            state.offset = target
            anchorAtStop(shift: shift)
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
        placeHeading: (CGFloat) -> AlbumGridHeadingPlace,
        placeSlots: (AlbumGridPlaced, CGFloat) -> Void
    ) {
        drawnHeading = placeHeading(0)
        let size = clip.bounds.size
        visibleHeight = size.height
        document.setFrameSize(NSSize(width: size.width, height: 0))
        placeSlots(
            AlbumGridPlaced(
                contentHeight: 0,
                offset: 0,
                collapse: 0,
                builtSpan: 0...0
            ),
            0
        )
        writing = false
    }

    /// Where the grid stands at rest: where `placed` puts it while a change
    /// waits to set the offset or the side pane moves the rows, and otherwise at the offset
    /// the person left, as far as the content's end allows with the heading
    /// collapsed as far as that offset collapses it.
    private func rest() -> AlbumGridPlaced? {
        if paneMoving || applyPending { return placed() }
        guard let rows, let layout, let area else { return nil }
        return AlbumGridPlace.place(
            AlbumGridScrollState(offset: state.offset),
            rows: rows,
            layout: layout,
            area: area
        )
    }

    /// Whether the person's scroll stands past the content's ends, which the
    /// scroll view allows while it bounces at an end in the person's scroll:
    /// `reach` is the farthest the scroll view lets the scroll go. The pass
    /// leaves such an offset to the scroll view, which brings it back.
    private func bouncing(reach: CGFloat) -> Bool {
        phase != .idle && (state.offset < 0 || state.offset > reach)
    }

    /// Tells `onRowRoom` once the content has room for the row held below it.
    /// The grid scrolls to the row and asks for a layout pass, which a pass
    /// in progress ignores, so the tell comes after this pass.
    private func tellRowRoom() {
        guard case .held(let held) = rowAwaitingRoom,
            documentFrame(of: held.row, inDetailOf: held.albumId) != nil
        else { return }
        let tell = Task { @MainActor in
            guard !Task.isCancelled else { return }
            // The rows may have changed since the pass: the frame is the one
            // they give now, and a row they leave no room for waits again.
            guard
                let frame = documentFrame(
                    of: held.row,
                    inDetailOf: held.albumId
                )
            else {
                rowAwaitingRoom = .held(held)
                return
            }
            rowAwaitingRoom = .none
            onRowRoom(held, frame)
        }
        rowAwaitingRoom = .telling(held, tell)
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
        #if DEBUG
            // A scroll that needs no new rows runs no layout pass: the UI
            // test's recording still shows where the scroll stands.
            (scrollView.documentView as? AlbumGridDocumentView)?
                .recordPass()
        #endif
    }

    /// The scroll stands at `offset` and the person put it there: the slot on
    /// top is the anchor from now on. The grid lays out again once the scroll
    /// collapses the heading to another place, or has gone far enough to
    /// change the span of rows it builds.
    func scrolled(to offset: CGFloat) {
        state = AlbumGridPlace.step(
            state,
            .scrolled(offset: offset, shift: shift()),
            rows: rows,
            layout: layout
        )
        if rest()?.collapse != drawnHeading.collapse
            || placed()?.builtSpan != builtSpan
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
    /// height.
    func scrollsToRow(at offset: CGFloat, inDetailOf albumId: String) {
        revealScroll = .toRow
        // `offset` is in the rows' own places, which the side pane's motion
        // lifts by `shift`.
        scrolled(to: offset - shift())
        if let top = documentTop(ofDetail: albumId) {
            anchor(.detail(albumId: albumId), delta: offset - top)
        }
        applyPending = true
        requestLayout()
    }

    /// The revealed track's row stands below the content for now: the next
    /// layout pass that gives the content room for it tells `onRowRoom`.
    /// Nil when the row is placed, or no reveal waits for it.
    func holdRowBelowContent(_ row: RowBelowContent?) {
        if case .telling(_, let tell) = rowAwaitingRoom {
            tell.cancel()
        }
        rowAwaitingRoom = row.map(RowAwaitingRoom.held) ?? .none
    }

    /// `row`'s frame in the document, where `row` stands in the slot of the
    /// detail of `albumId`; nil while the detail is not laid out or the
    /// content stops short of the row.
    func documentFrame(of row: PlacedRowFrame, inDetailOf albumId: String)
        -> CGRect?
    {
        guard let rows, let top = documentTop(ofDetail: albumId) else {
            return nil
        }
        let frame = row.frame.offsetBy(dx: 0, dy: top)
        return frame.maxY <= rows.contentHeight + 0.5 ? frame : nil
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
        guard let rows, let layout,
            let index = layout.index(of: .detail(albumId: albumId)),
            rows.rows.indices.contains(index / rows.columnCount),
            let span = builtSpan
        else { return false }
        let row = rows.rows[index / rows.columnCount]
        return row.top + row.height > span.lowerBound
            && row.top < span.upperBound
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

    /// The grid scrolls the revealed album's `card` to `offset`. Returns
    /// whether the scroll stands there already, where the scroll moves
    /// nothing: the grid is at the album.
    func revealScrolls(to card: RevealedCard, at offset: CGFloat) -> Bool {
        revealScroll = .toAlbum(card: card, offset: offset, tell: nil)
        return revealArrivedInPlace()
    }

    /// Tells `onRevealMoved` once a layout pass places the card the reveal
    /// scrolls to at another offset than the one it scrolls to, or nowhere:
    /// the offset stops at the end of the content, which grows as the
    /// album's detail opens. The grid scrolls to the card again, which a pass
    /// in progress ignores, so the tell comes after this pass.
    private func tellRevealMoved() {
        guard case .toAlbum(let card, let offset, nil) = revealScroll else {
            return
        }
        if let now = self.offset(of: card.slot), abs(now - offset) < 0.5 {
            return
        }
        let tell = Task { @MainActor in
            guard !Task.isCancelled else { return }
            revealScroll = .toAlbum(card: card, offset: offset, tell: nil)
            onRevealMoved(card)
        }
        revealScroll = .toAlbum(card: card, offset: offset, tell: tell)
    }

    /// Returns whether the scroll to the revealed album, or a scroll it did
    /// not need, has just brought the grid there: the scroll stands at the
    /// album's offset while the scroll view is idle and no layout change
    /// waits to move it.
    func revealArrivedInPlace() -> Bool {
        guard phase == .idle, !applyPending,
            case .toAlbum(_, let offset, _) = revealScroll,
            abs(offset - state.offset) < 0.5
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
            contentHeight: rows?.contentHeight ?? 0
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
    /// width the grid has once the pane stops, on the pane's motion. The slot
    /// the person last scrolled to stays the one on top, so that the pane
    /// closing brings back what it opened over; with none yet, the slot on
    /// top now.
    func paneMoves() {
        if anchor == nil {
            anchorTopSlot()
            onAnchor()
        }
        widthMoves(.pane)
    }

    /// A layout pass measured `screen`: the list's window fits it, once for
    /// each screen.
    func fit(_ screen: AlbumGridScreen) {
        guard screen != self.screen else { return }
        self.screen = screen
        onScreen(screen)
    }
}
