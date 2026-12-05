import BaeKit
import Combine
import SwiftUI
import os.log

private let albumGridLogger = Logger.bae("MacAlbumGrid")

struct MacAlbumGrid<ExpansionContent: View>: View {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library
    /// The main window's content as it is once the side pane comes to rest,
    /// and the window's clock. The grid needs both, so a host outside the
    /// main window gives them.
    @Environment(\.mainContentRest)
    private var givenContentRest
    @Environment(\.motionClock)
    private var givenClock
    /// The list the library shows, with the order it reads.
    let source: AlbumGridSource
    /// Span the window instead of the capped column; it feeds the column
    /// count, so the cap sits inside the ScrollView.
    let fullWidth: Bool
    /// The multi-selection, which modifier clicks and Esc change.
    let selection: AlbumGridSelection
    /// Bulk actions, each given the target albums in grid order, as the
    /// grid's query returned them.
    /// Each acts on album ids in no order; the receiver has core order them
    /// as the grid lists them.
    let onPlay: ([String]) -> Void
    let onAddToQueue: ([String]) -> Void
    let onAddNext: ([String]) -> Void
    /// Ask to delete one album.
    let onDeleteAlbum: (String) -> Void
    /// What the grid keeps while the library is out of view: the library
    /// session's, or the grid's own where no session gives one.
    var state: AlbumGridState?
    /// The library's heading above the grid, collapsed by the share it is
    /// given, which the grid places with its rows; none by default.
    var heading: (CGFloat) -> AnyView = { _ in AnyView(EmptyView()) }
    @ViewBuilder
    let expansionContent: (_ albumId: String) -> ExpansionContent

    @State
    private var ownState = AlbumGridState()
    /// The recorder of the window's motion, when a test made one.
    @Environment(\.motionRecorder)
    private var motionRecorder
    /// The reveal the grid took from `UiStore.albumReveals` and has not
    /// shown yet. It follows where core places the album's card, and ends
    /// once the grid has shown the card or flashed the row, or sooner when
    /// the grid holds no card of the album, cannot read where the card is,
    /// or the person scrolls, clicks a card or opens another album.
    @State
    private var reveal: AlbumReveal?
    /// The width the grid's scroller takes beside its columns, which
    /// follows the system's scroller style.
    @State
    private var scrollerWidth = AlbumGridNSScrollView.scrollerWidth

    private var held: AlbumGridState { state ?? ownState }
    private var viewport: AlbumGridViewport { held.viewport }
    private var lists: AlbumGridLists { held.lists }
    private var openedCard: AlbumGridCard? {
        get { held.openedCard }
        nonmutating set { held.openedCard = newValue }
    }
    private var detailCard: AlbumGridOpenCard? {
        get { held.detailCard }
        nonmutating set { held.detailCard = newValue }
    }
    private var columnsWidth: CGFloat? {
        get { held.columnsWidth }
        nonmutating set { held.columnsWidth = newValue }
    }
    private var openCount: Int { held.openCount }

    private var drawn: AlbumGridSource { lists.drawn ?? source }
    private var list: AlbumList { drawn.list }
    private var sortCriteria: [BridgeSortCriterion] { drawn.sortCriteria }
    private var groupByArtist: Bool { drawn.groupByArtist }

    /// The open album's card: the one the person opened, else its first.
    private var openAlbumCard: AlbumGridCard? {
        guard let albumId = uiStore.selectedAlbumId else { return nil }
        return AlbumGridCard(
            albumId: albumId,
            sectionId: openedCard?.albumId == albumId
                ? openedCard?.sectionId : nil
        )
    }

    /// What the grid asks core to place: the open album under the drawn
    /// list's order, in the group the person opened it under.
    private var placeRequest: AlbumPlaceRequest? {
        openAlbumCard.map(drawn.placeRequest(of:))
    }

    /// The open album's request once core has answered it.
    private var answeredRequest: AlbumPlaceRequest? {
        guard let request = placeRequest,
            lists.openPlaces.place(request) != nil
        else { return nil }
        return request
    }

    /// Whether core answered that the list holds no card of the open album:
    /// the album left the list, whatever removed it.
    private var openAlbumLeftList: Bool {
        guard let request = placeRequest,
            case .some(.none) = lists.openPlaces.place(request)
        else { return false }
        return true
    }

    /// Where core places the open album's card, while that album is open.
    private var openPlace: BridgeAlbumPlace? {
        guard let request = answeredRequest,
            case .some(let place?) = lists.openPlaces.place(request)
        else { return nil }
        return place
    }

    /// The reveal and what core answered for where its album's card is: a
    /// reveal names the open album, so the open album's place is the card the
    /// grid scrolls to. The reveal starts again each time core places the
    /// card elsewhere before the grid has shown it.
    private var revealTarget: RevealTarget? {
        guard let reveal else { return nil }
        guard let request = placeRequest, request.albumId == reveal.albumId,
            let place = lists.openPlaces.place(request)
        else { return RevealTarget(reveal: reveal, place: .waiting) }
        return RevealTarget(
            reveal: reveal,
            place: place.map(RevealPlace.card) ?? .noCard
        )
    }

    /// The open album's card at the position core places it, once core has
    /// placed it: the detail that opens stands under it. Its slot is the
    /// slot of the detail that stands in its row, which shows the album in
    /// place.
    private var openCard: AlbumGridOpenCard? {
        guard let request = answeredRequest,
            case .some(let place?) = lists.openPlaces.place(request)
        else { return nil }
        // The detail that stands for this album keeps its slot's name.
        return AlbumGridOpenCard(
            albumId: request.albumId,
            position: Int(place.position),
            key: detailCard?.albumId == request.albumId
                ? detailCard?.key : nil
        )
    }

    /// The card of the detail that closes while another album's detail
    /// opens in another row: it keeps drawing its album under its card until
    /// the new detail has what it shows, and then closes as that one opens.
    private var closingCard: AlbumGridOpenCard? {
        guard let card = detailCard,
            card.albumId != uiStore.selectedAlbumId
        else { return nil }
        return card
    }

    /// The details the grid holds: the closing one, then the open one.
    private var openCards: [AlbumGridOpenCard] {
        [closingCard, openCard].compactMap { $0 }
    }

    private var contentRest: MainContentRest {
        guard let givenContentRest else {
            preconditionFailure("The album grid has no resting content width")
        }
        return givenContentRest
    }

    private var clock: MotionClock {
        guard let givenClock else {
            preconditionFailure("The album grid has no motion clock")
        }
        return givenClock
    }

    private var expandedSectionId: String? {
        openPlace?.sectionId
    }

    var body: some View {
        GeometryReader { geometry in
            let metrics = AlbumGridMetrics(
                width: (columnsWidth ?? contentRest.width) - scrollerWidth,
                fullWidth: fullWidth
            )
            // swiftlint:disable:next redundant_discardable_let
            let _ = connectViewport()
            AlbumGridView(
                viewport: viewport,
                clock: clock,
                input: AlbumGridInput(
                    fit: AlbumGridFit(
                        metrics: metrics,
                        layout: cells(columnCount:)
                    ),
                    heading: heading,
                    albumPlace: keptPlace,
                    slot: { cell in AnyView(slot(cell, metrics: metrics)) },
                    onBackgroundClick: {
                        if !selection.isEmpty {
                            selection.clear()
                        }
                    },
                    onEscape: {
                        guard !selection.isEmpty else { return false }
                        selection.clear()
                        return true
                    }
                )
            )
            .accessibilityIdentifier("album-grid")
            // The list sizes its window from the slots the grid fits before
            // any card arrives: every column of each row that fits.
            .onChange(
                of: AlbumGridScreen(
                    height: geometry.size.height,
                    rowHeight: metrics.rowHeight,
                    columns: metrics.columnCount
                ),
                initial: true
            ) { _, screen in
                screen.fit(list)
            }
            .onChange(of: contentRest, initial: true) { old, new in
                if old.sidePaneShown != new.sidePaneShown {
                    moveWithSidePane(to: new.width)
                }
                else {
                    columnsWidth = new.width
                }
            }
            // A view above that turns animations off, such as a shot's, makes
            // the grid's changes land at once.
            .transaction { viewport.animatesChanges = !$0.disablesAnimations }
            .modifier(
                AlbumGridListSwitch(
                    lists: lists,
                    source: source,
                    open: openAlbumCard,
                    viewport: viewport,
                    screen: AlbumGridScreen(geometry, metrics)
                )
            )
            // Rows coming or going above the album on top move it to
            // another position: core says where, and the grid keeps it
            // where it is on screen.
            .task(id: lists.kept.map(drawn.placeRequest(of:))) {
                guard let request = lists.kept.map(drawn.placeRequest(of:))
                else { return }
                await lists.keptPlaces.follow(request, in: library) {
                    place in
                    if place == nil {
                        // The album left the list; the anchor keeps its
                        // slot until the next scroll names another.
                        albumGridLogger.info(
                            "Core places no card for the album on top, \(request.albumId); the grid keeps its slot on top"
                        )
                    }
                } showError: { error in
                    uiStore.showError(error)
                }
            }
            .task(id: placeRequest) {
                guard let request = placeRequest else {
                    lists.openPlaces.clear()
                    return
                }
                await lists.openPlaces.follow(request, in: library) { error in
                    // The grid cannot show the album without its place.
                    endReveal(of: request.albumId)
                    uiStore.showError(error)
                }
            }
            .onChange(of: uiStore.selectedAlbumId) { closed, albumId in
                // Another album open, or none: the person moved on.
                if let reveal, reveal.albumId != albumId {
                    self.reveal = nil
                }
                // A detail that opens where none stood is a new slot.
                if closed == nil, albumId != nil {
                    held.openedDetail()
                }
                // Whoever opens or closes a detail, the rows change on the
                // detail's spring. A click on a card began it already.
                if !viewport.animating {
                    keepOpenCardInPlace()
                    viewport.animated(.own, armed: true) {}
                }
                if albumId == nil {
                    detailCard = nil
                    viewport.heights.details = [:]
                }
            }
            .onChange(of: openAlbumLeftList) { _, left in
                // The open album left the list: its detail closes on the
                // detail's spring and nothing stays selected.
                guard left else { return }
                uiStore.closeAlbumDetail()
            }
            .onChange(of: openCard) { _, card in
                // The detail stands under its album's card wherever core
                // places it.
                guard let card else { return }
                held.moveDetailCard(to: card)
            }
            .onReceive(uiStore.albumReveals.requests) { request in
                reveal = request
            }
            .onReceive(
                NotificationCenter.default.publisher(
                    for: NSScroller.preferredScrollerStyleDidChangeNotification
                )
            ) { _ in
                scrollerWidth = AlbumGridNSScrollView.scrollerWidth
            }
            .onChange(of: reveal) { _, reveal in
                // The reveal that ends has no row to wait for.
                if reveal == nil {
                    viewport.holdRowBelowContent(nil)
                    viewport.endRevealScroll()
                }
            }
            .task(id: revealTarget) {
                guard let target = revealTarget else { return }
                await show(target.reveal, at: target.place)
            }
        }
    }
}

/// How far the grid's scroll view reaches up over the heading, and starts its
/// content down, so the open tile's ring, which stands 1.5 pt higher than a
/// tile's padding, is not cut off at the scroll view's edge.
let albumGridRingReach: CGFloat = 2

/// A card drawn at the width its slot has, which changes on each frame of an
/// animated change.
private struct FramedWidth: View {
    let card: (CGFloat) -> AnyView

    var body: some View {
        GeometryReader { geometry in
            card(geometry.size.width)
        }
    }
}

/// A revealed track's row and where a layout puts it in the content.
struct PlacedRowFrame: Equatable {
    let trackId: String
    let frame: CGRect
}

/// A reveal, with what core answered for where its album's card is.
private struct RevealTarget: Equatable {
    let reveal: AlbumReveal
    let place: RevealPlace
}

/// What core answered for where the card of a reveal's album is.
private enum RevealPlace: Equatable {
    /// Core has not answered for the album yet.
    case waiting
    /// The grid shows no card of the album.
    case noCard
    case card(BridgeAlbumPlace)
}

extension MacAlbumGrid {
    /// The revealed track's row, where the detail's layout puts it in the
    /// detail's slot.
    private nonisolated static func rowInSlot(
        _ row: RevealedTrackRow?,
        in proxy: GeometryProxy
    ) -> PlacedRowFrame? {
        guard let row else { return nil }
        return PlacedRowFrame(trackId: row.trackId, frame: proxy[row.bounds])
    }

    /// The revealed track's row as the detail's layout leaves it, in the
    /// document, where the rows put the detail.
    ///
    /// The rows give a detail the last detail's height until the detail
    /// that opens has laid out, so a row near the end can sit below the
    /// content's bottom for a layout. The scroll bounds that layout gives
    /// stop short of the row, and a scroll to it would go nowhere; the row
    /// counts as placed once the content holds it.
    private func placeRevealedRow(
        _ row: PlacedRowFrame?,
        inDetailOf albumId: String
    ) {
        guard let row else {
            viewport.holdRowBelowContent(nil)
            takePlacedRow(nil)
            return
        }
        guard
            let frame = viewport.documentFrame(of: row, inDetailOf: albumId)
        else {
            albumGridLogger.debug(
                "reveal: row \(row.trackId) not placed: its detail is not laid out, or the content height \(String(describing: viewport.contentHeight)) stops short of it"
            )
            viewport.holdRowBelowContent(.init(albumId: albumId, row: row))
            takePlacedRow(nil)
            return
        }
        viewport.holdRowBelowContent(nil)
        takePlacedRow(placedRow(row.trackId, at: frame))
    }

    /// `trackId`'s row at `frame` in the document, in the scroll as it
    /// stands.
    private func placedRow(_ trackId: String, at frame: CGRect)
        -> PlacedTrackRow
    {
        PlacedTrackRow(trackId: trackId, frame: frame, scroll: viewport.scroll)
    }

    /// The revealed track's row as the detail's layout placed it, or nil
    /// while it is not placed.
    private func takePlacedRow(_ placed: PlacedTrackRow?) {
        albumGridLogger.debug(
            "placed row changed: \(String(describing: placed))"
        )
        if viewport.placeRevealedRow(placed) {
            revealArrived()
        }
        else if let placed,
            viewport.revealedRow(of: placed.trackId, arrived: true) != nil
        {
            showRevealedRow(placed)
        }
    }

    /// The grid's slots, each album read from the rows the list's view
    /// delivered last. The grid reads the delivery here, as it draws, so it
    /// draws its slots again when the next delivery arrives.
    private func cells(columnCount: Int) -> AlbumGridLayout {
        let delivered = list.delivered
        return AlbumGridLayout(
            shape: held.shapes.shape(
                totalCount: list.positionCount,
                grouping: groupByArtist
                    ? .byArtist(list.sections)
                    : .flat(
                        everyCardShowsArtistLine: list.everyCardShowsArtistLine
                    ),
                columnCount: columnCount
            ),
            idAt: { delivered?.row(at: $0)?.id },
            opens: openCards
        )
    }

    @ViewBuilder
    private func slot(
        _ cell: AlbumGridCell,
        metrics: AlbumGridMetrics
    ) -> some View {
        switch cell {
        case .heading(let section):
            MacArtistGroupHeading(
                name: section.title,
                picture: section.image,
                countLabel: section.countLine
            )
            .frame(width: metrics.rowWidth, alignment: .leading)
        case .album(let position, let albumId, let sectionId):
            FramedWidth(
                card: albumCard(
                    albumId,
                    position: position,
                    sectionId: sectionId
                )
            )
            .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                await list.holdPage(containing: position)
            }
        case .placeholder(let position, _):
            FramedWidth(card: { AnyView(AlbumCardPlaceholder(width: $0)) })
                .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                    await list.holdPage(containing: position)
                }
        case .detail(let albumId):
            detailSlot(albumId, metrics: metrics)
        case .filler, .sectionFiller:
            EmptyView()
        }
    }

    private func detailSlot(
        _ albumId: String,
        metrics: AlbumGridMetrics
    ) -> some View {
        AlbumExpansionSlot(
            albumId: albumId,
            width: metrics.rowWidth,
            expansionContent: expansionContent
        ) { height in
            detailReported(albumId, height: height)
        }
        .id(openCount)
        .environment(\.revealedTrackId, reveal?.trackId)
        // The row's place as each layout leaves it. An onChange of it acts
        // at most once a frame and loses a later place laid out in the same
        // frame, which the reveal measures the row at.
        .overlayPreferenceValue(RevealedTrackRowKey.self) { row in
            Color.clear
                .onGeometryChange(for: PlacedRowFrame?.self) { proxy in
                    Self.rowInSlot(row, in: proxy)
                } action: { frame in
                    placeRevealedRow(frame, inDetailOf: albumId)
                }
                .allowsHitTesting(false)
        }
    }

    /// The album's card, drawn from the row the grid's query returned at
    /// `position`, or its placeholder until that row's page lands, for the
    /// width its slot has. The card reads what it shows now, and the width
    /// when the slot is drawn.
    private func albumCard(
        _ albumId: String,
        position: Int,
        sectionId: String?
    ) -> (CGFloat) -> AnyView {
        guard let appearance = list.row(at: position) else {
            return { AnyView(AlbumCardPlaceholder(width: $0)) }
        }
        let album = appearance.album
        #if DEBUG
            motionRecorder?.title(album.title, ofAlbum: albumId)
        #endif
        let isExpanded =
            uiStore.selectedAlbumId == albumId
            && (!groupByArtist || expandedSectionId == sectionId)
        let menu = cardMenu(for: albumId)
        let payload = dragPayload(for: albumId)
        return { width in
            AnyView(
                MacAlbumTileContainer(
                    album: album,
                    artistNames: appearance.displayArtistLine?.text,
                    isExpanded: isExpanded,
                    selection: selection,
                    isUnplayable: appearance.primaryReleaseUnplayable,
                    width: width,
                    menu: menu,
                )
                .draggable(payload)
                .onTapGesture {
                    handleTap(
                        on: albumId,
                        position: position,
                        sectionId: sectionId,
                        isOpen: isExpanded
                    )
                }
            )
        }
    }
}

extension MacAlbumGrid {
    /// Shows what `reveal` names. The album: hold the page of the card at
    /// `place`, where core places it, and scroll the card to the top; the
    /// scroll comes last, so a cancelled task changes nothing. A track: its
    /// row, which exists only once the album's detail is laid out — scrolling
    /// to the album is what brings the detail into the rows the grid builds
    /// — so the grid scrolls to the row and flashes it once the row is laid
    /// out
    /// (`showRevealedRow`). The reveal ends once the grid has shown what it
    /// names.
    ///
    /// The album's page stays held until the reveal ends or core places the
    /// card elsewhere, either of which cancels this task: the rows on screen
    /// hold their own pages, and without the hold the far page the scroll
    /// goes to could be dropped before it gets there.
    private func show(_ reveal: AlbumReveal, at place: RevealPlace) async {
        viewport.endRevealScroll()
        let card: BridgeAlbumPlace
        switch place {
        case .waiting:
            // The grid shows the reveal once core answers.
            return
        case .noCard:
            // Nothing to show, so nothing for the reveal to wait for.
            albumGridLogger.warning(
                "No card of album \(reveal.albumId) under the current sort; ending its reveal"
            )
            endReveal(of: reveal.albumId)
            return
        case .card(let placed):
            card = placed
        }
        albumGridLogger.debug(
            "reveal of \(reveal.albumId), track \(String(describing: reveal.trackId)): showing it at \(String(describing: card))"
        )
        // The album's detail may already be laid out with the row in it.
        if let row = revealedRow(of: reveal) {
            albumGridLogger.debug(
                "reveal of \(reveal.albumId): the row is already laid out"
            )
            showRevealedRow(row)
            return
        }
        let index = Int(card.position)

        await list.withPage(containing: index) {
            if Task.isCancelled {
                return
            }
            if let row = revealedRow(of: reveal) {
                albumGridLogger.debug(
                    "reveal of \(reveal.albumId): the row is laid out once the page is held"
                )
                showRevealedRow(row)
                return
            }
            if uiStore.selectedAlbumId == reveal.albumId,
                viewport.isBuilt(detailOf: reveal.albumId)
            {
                // The album's detail is open and laid out: its row arrives
                // once the detail has the reveal, and the grid scrolls to
                // the row alone.
                albumGridLogger.debug(
                    "reveal of \(reveal.albumId): the detail is open; waiting for the row"
                )
                viewport.revealStaysAtAlbum()
            }
            else {
                albumGridLogger.debug(
                    "reveal of \(reveal.albumId): scrolling to the album at \(index)"
                )
                scrollToAlbum(reveal.albumId, at: index, in: card.sectionId)
            }
            await Task.untilCancelled()
        }
    }

    /// The row of the track `reveal` names, laid out.
    private func revealedRow(of reveal: AlbumReveal) -> PlacedTrackRow? {
        reveal.trackId.flatMap { viewport.revealedRow(of: $0) }
    }

    /// Scrolls the card of the revealed album `albumId`, at list position
    /// `index` in the group of the artist `sectionId`, to the top, which
    /// keeps it there from then on. The rows give the card's offset however
    /// far it is, so the grid arrives at the album once the scroll stands
    /// there.
    private func scrollToAlbum(
        _ albumId: String,
        at index: Int,
        in sectionId: String?
    ) {
        let card = AlbumGridViewport.RevealedCard(
            albumId: albumId,
            position: index,
            sectionId: sectionId
        )
        guard let offset = viewport.offset(of: card.slot) else {
            albumGridLogger.warning(
                "No slot at position \(index) for album \(albumId); ending its reveal"
            )
            endReveal(of: albumId)
            return
        }
        // The scroll comes to the card in the next layout pass, and the
        // pass tells the grid once it has come.
        let arrived = viewport.revealScrolls(to: card, at: offset)
        viewport.anchor(
            .album(albumId: albumId, position: index, sectionId: sectionId)
        )
        followAnchor()
        if arrived {
            revealArrived()
        }
    }

    /// The grid has scrolled to the revealed album, and come to rest there.
    /// An album revealed alone is shown, which ends its reveal. A track's row
    /// is measured from here: where the scroll stops, not on its way.
    private func revealArrived() {
        guard let reveal else { return }
        guard let trackId = reveal.trackId else {
            albumGridLogger.debug("reveal of \(reveal.albumId): shown")
            viewport.endRevealScroll()
            endReveal(of: reveal.albumId)
            return
        }
        if let row = viewport.revealedRow(of: trackId, arrived: true) {
            albumGridLogger.debug(
                "reveal of \(reveal.albumId): arrived at the album; the row is laid out"
            )
            showRevealedRow(row)
        }
        else {
            albumGridLogger.debug(
                "reveal of \(reveal.albumId): arrived at the album; waiting for the row"
            )
        }
    }

    /// Flashes the revealed track's row where it is in full view, as far as
    /// the scroll can bring it, which ends the reveal; otherwise scrolls it
    /// there. The grid measures the row again where it lays it out next: the
    /// heading above the grid collapses as the scroll leaves the content's
    /// top, which gives the scroll view another height.
    private func showRevealedRow(_ row: PlacedTrackRow) {
        guard let reveal, reveal.trackId == row.trackId else { return }
        guard let offset = row.scrollOffset else {
            albumGridLogger.debug(
                "reveal: row \(row.trackId) needs no scroll (\(String(describing: row))); flashing it"
            )
            viewport.endRevealScroll()
            endReveal(of: reveal.albumId)
            uiStore.flashTrack(row.trackId)
            return
        }
        albumGridLogger.debug(
            "reveal: scrolling to y \(offset) for row \(row.trackId)"
        )
        viewport.scrollsToRow(at: offset, inDetailOf: reveal.albumId)
    }

    /// Ends the reveal of `albumId`; a reveal of another album that came
    /// meanwhile stays.
    private func endReveal(of albumId: String) {
        if reveal?.albumId == albumId {
            reveal = nil
        }
    }

    /// Follows the place of the album the grid keeps on top, once the
    /// anchor names another album or none.
    private func followAnchor() {
        lists.keep(viewport.anchor?.shows)
    }

    /// Moves every card to its place in the columns of `width` on the side
    /// pane's spring, with the rows standing as far above their places as
    /// keeps the slot on top where it is on screen.
    private func moveWithSidePane(to width: CGFloat) {
        // The slot the person last scrolled to stays the one on top, so that
        // the pane closing brings back what it opened over. With none yet,
        // the slot on top now.
        if viewport.anchor == nil {
            viewport.anchorTopSlot()
            followAnchor()
        }
        viewport.animated(.pane) {
            columnsWidth = width
        }
    }

    #if DEBUG
        /// The grid came to rest with the detail standing as the open album
        /// asks: a UI test learns which change finished, once the pass that
        /// shows it is recorded.
        private func announceRest() {
            guard detailCard?.albumId == uiStore.selectedAlbumId else { return }
            let now = detailCard?.albumId
            let before = held.restedAlbum
            held.restedAlbum = now
            let event: UiTestEvent
            switch (before, now) {
            case (nil, let now?): event = .detailOpened(albumId: now)
            case (let before?, nil): event = .detailClosed(albumId: before)
            case (let before?, let now?) where before != now:
                event = .detailSwitched(albumId: now)
            default: return
            }
            event.emit(to: motionRecorder)
        }
    #endif

    /// The detail of `albumId` has laid out at `height`. The detail that
    /// stands in another row closes, and this one opens, on one spring; a
    /// detail that is closing reports the height it had, which is no news.
    private func detailReported(_ albumId: String, height: CGFloat) {
        guard uiStore.selectedAlbumId == albumId, let card = openCard,
            let layout = viewport.layout,
            let index = layout.index(of: .detail(albumId: albumId)),
            let key = layout.detailKey(atSlot: index)
        else { return }
        guard
            height != viewport.heights.details[key]
                || detailCard?.albumId != albumId
        else { return }
        viewport.animated(.own, armed: true) {
            viewport.heights.details = [key: height]
            detailCard = AlbumGridOpenCard(
                albumId: albumId,
                position: card.position,
                key: key
            )
        }
    }

    /// A detail closes: its album's card stays where it is on screen, as it
    /// does when the person clicks the card.
    private func keepOpenCardInPlace() {
        guard uiStore.selectedAlbumId == nil, let card = detailCard else {
            return
        }
        viewport.anchorCard(
            albumId: card.albumId,
            position: card.position,
            sectionId: openedCard?.albumId == card.albumId
                ? openedCard?.sectionId : nil
        )
        followAnchor()
    }

    /// Wires the viewport to this grid: what draws the grid again, and what
    /// follows the scroll.
    private func connectViewport() {
        viewport.onMove = { move in moved(move) }
        viewport.onPhase = { phase in scrollPhaseChanged(phase) }
        viewport.onRevealMoved = { card in
            guard let reveal, reveal.albumId == card.albumId else {
                albumGridLogger.debug(
                    "reveal of \(card.albumId) ended before its card moved"
                )
                return
            }
            scrollToAlbum(card.albumId, at: card.position, in: card.sectionId)
        }
        viewport.onRowRoom = { row, frame in
            takePlacedRow(placedRow(row.row.trackId, at: frame))
        }
        // The person scrolling ends the reveal: the grid no longer shows
        // what they asked to see.
        viewport.onWheel = { reveal = nil }
        #if DEBUG
            viewport.onRest = { announceRest() }
        #endif
    }

    /// Where core places the album the grid keeps on top, once it answers.
    private var keptPlace: (albumId: String, place: BridgeAlbumPlace)? {
        guard let kept = lists.kept,
            case .some(let place?) = lists.keptPlaces.place(
                drawn.placeRequest(of: kept)
            )
        else { return nil }
        return (kept.albumId, place)
    }

    /// The scroll moved: the card on top is the one the grid keeps, and a
    /// reveal that scrolls may have arrived.
    private func moved(_ move: AlbumGridScroll) {
        followAnchor()
        if let reveal {
            albumGridLogger.debug(
                "reveal of \(reveal.albumId): scroll to \(move.offset)"
            )
        }
        if viewport.revealArrivedInPlace() {
            revealArrived()
        }
        // The row's place in its detail does not change as the grid scrolls
        // to it, so the scroll's arrival is what measures the row again.
        if let row = viewport.rowAfterScroll() {
            showRevealedRow(row)
        }
    }

    private func scrollPhaseChanged(_ phase: ScrollPhase) {
        if let reveal {
            albumGridLogger.debug(
                "reveal of \(reveal.albumId): scroll phase \(String(describing: phase))"
            )
        }
        if viewport.setPhase(phase) {
            revealArrived()
        }
        if phase != .idle {
            reveal = nil
        }
        #if DEBUG
            if phase == .idle {
                UiTestEvent.scrollRested.emit(to: motionRecorder)
            }
        #endif
    }

    /// Cmd toggles the album in the selection, shift extends the range, and a
    /// plain click clears the selection and closes the album's detail when the
    /// card shows it open (`isOpen`), and opens it otherwise.
    private func handleTap(
        on albumId: String,
        position: Int,
        sectionId: String?,
        isOpen: Bool
    ) {
        let modifiers = NSEvent.modifierFlags
        if modifiers.contains(.command) {
            selection.setSelected(
                albumId,
                selected: !selection.contains(albumId),
                sectionId: sectionId
            )
            viewport.focus()
        }
        else if modifiers.contains(.shift) {
            let between = library.albumIdsBetween
            let sort = sortCriteria
            let grouped = groupByArtist
            selection.extendRange(
                to: albumId,
                sectionId: sectionId,
                readRange: { from, to in
                    try await between(
                        sort,
                        grouped,
                        from.albumId,
                        from.sectionId,
                        to.albumId,
                        to.sectionId
                    )
                },
                onFailure: { uiStore.showError($0) }
            )
            viewport.focus()
        }
        else {
            selection.clear()
            // The person chose what to look at.
            reveal = nil
            // The card the person clicked stays where it is on screen as its
            // detail opens or closes, whatever else moves.
            viewport.anchorCard(
                albumId: albumId,
                position: position,
                sectionId: sectionId
            )
            followAnchor()
            viewport.animated(.own) {
                openedCard = AlbumGridCard(
                    albumId: albumId,
                    sectionId: sectionId
                )
                uiStore.selectAlbum(isOpen ? nil : albumId)
            }
        }
    }

    /// The card's menu, acting on the whole selection when the card is in it.
    private func cardMenu(for albumId: String) -> AlbumCardMenu {
        let targets = selection.targets(for: albumId)
        return AlbumCardMenu(
            targetCount: targets.count,
            onPlay: { onPlay(targets) },
            onAddToQueue: { onAddToQueue(targets) },
            onAddNext: { onAddNext(targets) },
            onDelete: targets.count == 1 ? { onDeleteAlbum(albumId) } : nil
        )
    }

    /// The card's drag payload: the whole selection when the card is in it.
    private func dragPayload(for albumId: String) -> String {
        AlbumDragPayload.encode(selection.targets(for: albumId))
    }
}
