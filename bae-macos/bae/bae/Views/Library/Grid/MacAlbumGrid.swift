import BaeKit
import Combine
import SwiftUI
import os.log

private let albumGridLogger = Logger.bae("MacAlbumGrid")

// swiftlint:disable:next type_body_length
struct MacAlbumGrid<ExpansionContent: View>: View {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library
    /// The main window's content as it is once the side pane comes to rest.
    @Environment(\.mainContentRest)
    private var contentRest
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
    @ViewBuilder
    let expansionContent: (_ albumId: String) -> ExpansionContent

    /// Focused on a selection click, so Esc works right after it.
    @FocusState
    private var gridFocused: Bool
    /// Scrolls the grid's scroll view to an offset the rows work out
    /// (`AlbumGridViewport.offset(of:delta:)`).
    @State
    private var scroller = AlbumGridScroller()
    @State
    private var viewport = AlbumGridViewport()
    /// The heights of the rows the column widths do not give, as measured.
    @State
    private var rowHeights = AlbumGridRowHeights()
    /// The span of the content, from the top of the first row, whose rows
    /// the grid builds: the visible area and a margin around it.
    @State
    private var builtSpan: ClosedRange<CGFloat>?
    /// The card the person opened or a reveal scrolled to. An album grouped
    /// by artist has a card in each of its artists' groups, and its detail
    /// opens under the one opened; an album selected elsewhere opens under
    /// its first card.
    @State
    private var openedCard: AlbumGridCard?
    /// The width the columns are laid out for: the main window's content's
    /// width once the side pane comes to rest, so that the cards move to
    /// their final columns on the pane's spring. Nil outside the main
    /// window, where the grid's own width gives the columns.
    @State
    private var columnsWidth: CGFloat?
    /// The cards' move with the side pane, while it lasts.
    @State
    private var paneMotion: AlbumGridPaneMotion?
    /// The list the grid draws, which is `source` once the grid can place
    /// it, and where core places the kept and open cards.
    @State
    private var lists = AlbumGridLists()
    /// The reveal the grid took from `UiStore.albumReveals` and has not
    /// shown yet. It follows where core places the album's card, and ends
    /// once the grid has shown the card or flashed the row, or sooner when
    /// the grid holds no card of the album, cannot read where the card is,
    /// or the person scrolls, clicks a card or opens another album.
    @State
    private var reveal: AlbumReveal?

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

    /// Where core places the open album's card, while that album is open.
    private var openAnswer:
        (request: AlbumPlaceRequest, place: BridgeAlbumPlace)?
    {
        guard let request = placeRequest,
            case .some(let place?) = lists.openPlaces.place(request)
        else { return nil }
        return (request, place)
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

    /// The open album's card at the position core places it.
    private var openCard: AlbumGridOpenCard? {
        openAnswer.map {
            AlbumGridOpenCard(
                albumId: $0.request.albumId,
                position: Int($0.place.position)
            )
        }
    }

    private var expandedSectionId: String? {
        openAnswer?.place.sectionId
    }

    var body: some View {
        GeometryReader { geometry in
            let metrics = AlbumGridMetrics(
                width: columnsWidth ?? geometry.size.width,
                fullWidth: fullWidth
            )
            let shift = paneMotion?.shift ?? 0
            let layout = cells(columnCount: metrics.columnCount)
            let rows = AlbumGridRows(
                layout: layout,
                metrics: metrics,
                heights: rowHeights
            )
            // swiftlint:disable:next redundant_discardable_let
            let _ = viewport.lay(rows, of: layout)
            ScrollView {
                // Every row at the place its height and the rows above give
                // it, and only the rows in and near view built, each slot
                // keyed by album: a new column count moves each card to its
                // new place instead of making new cards in other rows.
                // While the cards move with the side pane, every row stands
                // `shift` higher, so the slot on top stays where it is.
                AlbumGridPlacement(
                    size: CGSize(
                        width: metrics.rowWidth,
                        height: (rows?.height ?? 0) - shift
                    )
                ) {
                    if let rows {
                        let span = builtSpan ?? 0...geometry.size.height * 2
                        ForEach(
                            rows.slots(
                                of: layout,
                                in: (span.lowerBound + shift)...(span.upperBound
                                    + shift)
                            )
                        ) { built in
                            slot(built.cell, metrics: metrics)
                                .albumGridSlotFrame(
                                    built.frame.offsetBy(dx: 0, dy: -shift),
                                    sizesItself: built.cell.spansRow
                                )
                        }
                    }
                }
                .background {
                    AlbumGridRowHeightProbes(
                        cardWidth: metrics.cardWidth,
                        heights: $rowHeights
                    )
                }
                .albumGridScroller(scroller)
                .padding(
                    .horizontal,
                    LibraryContentContainer.horizontalPadding
                )
                .padding(.bottom, AlbumGridRows.bottomPadding)
                .padding(.top, albumGridRingReach)
                // The library's capped column, centred in the width the
                // columns are laid out for.
                .padding(.leading, metrics.leadingInset)
                .frame(maxWidth: .infinity, alignment: .leading)
                .coordinateSpace(.named(albumGridContentSpace))
                // A click on the empty background clears the selection.
                .contentShape(Rectangle())
                .onTapGesture {
                    if !selection.isEmpty {
                        selection.clear()
                    }
                }
                // The row's place as each layout leaves it. An onChange of
                // it acts at most once a frame and loses a later place laid
                // out in the same frame, which the reveal measures the row at.
                .overlayPreferenceValue(RevealedTrackRowKey.self) { row in
                    Color.clear
                        .onGeometryChange(
                            for: PlacedTrackRow?.self
                        ) { proxy in
                            Self.placedTrackRow(row, in: proxy)
                        } action: { placed in
                            albumGridLogger.debug(
                                "placed row changed: \(String(describing: placed))"
                            )
                            if viewport.placeRevealedRow(placed) {
                                revealArrived()
                            }
                            else if let placed,
                                viewport.revealedRow(
                                    of: placed.trackId,
                                    arrived: true
                                )
                                    != nil
                            {
                                showRevealedRow(placed)
                            }
                        }
                        .allowsHitTesting(false)
                }
            }
            .accessibilityIdentifier("album-grid")
            .onScrollGeometryChange(for: AlbumGridScroll.self) { geometry in
                let top = -geometry.contentInsets.top
                let bottom =
                    geometry.contentSize.height + geometry.contentInsets.bottom
                    - geometry.containerSize.height
                return AlbumGridScroll(
                    offset: geometry.contentOffset.y,
                    visibleHeight: geometry.containerSize.height,
                    offsets: top...max(top, bottom)
                )
            } action: { _, scroll in
                let keep = viewport.setScroll(scroll)
                followAnchor()
                build(around: scroll.offset, showing: scroll.visibleHeight)
                // The cards' move with the side pane keeps the slot on top.
                if let keep, paneMotion == nil {
                    self.scroll(to: keep)
                }
                if let reveal {
                    albumGridLogger.debug(
                        "reveal of \(reveal.albumId): scroll \(String(describing: scroll))"
                    )
                }
                if viewport.revealArrivedInPlace() {
                    revealArrived()
                }
            }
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
            // A change of the rows keeps the slot on top where it is on
            // screen, and a new column count puts it on top.
            .onChange(
                of: AlbumGridRowsChange(
                    columnCount: metrics.columnCount,
                    rows: rows?.rows,
                    revision: list.contentRevision,
                    openAlbumId: openCard?.albumId
                )
            ) { old, new in
                // The slot on top in the new rows stands above the detail
                // that opens, or is that detail, so it stays where it is as
                // the detail grows; one that closes leaves the scroll where
                // it is.
                if new.openAlbumId != old.openAlbumId {
                    viewport.anchorTopSlot()
                    followAnchor()
                }
                keepAnchor(
                    columnChanged: old.columnCount != new.columnCount,
                    resized: old.height != new.height
                )
            }
            .onChange(of: contentRest, initial: true) { old, new in
                guard let new else {
                    columnsWidth = nil
                    return
                }
                if let old, old.sidePaneShown != new.sidePaneShown {
                    moveWithSidePane(to: new.width)
                }
                else {
                    columnsWidth = new.width
                }
            }
            // The person scrolling ends the reveal: the grid no longer shows
            // what they asked to see.
            .onScrollPhaseChange { _, phase in
                if let reveal {
                    albumGridLogger.debug(
                        "reveal of \(reveal.albumId): scroll phase \(String(describing: phase))"
                    )
                }
                if viewport.setPhase(phase) {
                    revealArrived()
                }
                switch phase {
                case .tracking, .interacting, .decelerating:
                    reveal = nil
                default:
                    break
                }
            }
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
                    guard let place else {
                        // The album left the list; the anchor keeps its
                        // slot until the next scroll names another.
                        albumGridLogger.info(
                            "Core places no card for the album on top, \(request.albumId); the grid keeps its slot on top"
                        )
                        return
                    }
                    viewport.moveAnchoredAlbum(
                        request.albumId,
                        to: Int(place.position),
                        sectionId: place.sectionId
                    )
                    keepAnchor(columnChanged: false)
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
            .onChange(of: uiStore.selectedAlbumId) { _, albumId in
                // Another album open, or none: the person moved on.
                if let reveal, reveal.albumId != albumId {
                    self.reveal = nil
                }
                // The detail that opens keeps its row closed until it has
                // what it shows.
                if albumId != nil {
                    withAnimation(.albumDetail) { rowHeights.detail = nil }
                }
            }
            .reportsHeaderScroll(id: "albumGrid")
            .focusable()
            .focusEffectDisabled()
            .focused($gridFocused)
            .onKeyPress(.escape) {
                guard !selection.isEmpty else {
                    return .ignored
                }
                selection.clear()
                return .handled
            }
            .onReceive(uiStore.albumReveals.requests) { request in
                reveal = request
            }
            .task(id: revealTarget) {
                guard let target = revealTarget else { return }
                await show(target.reveal, at: target.place)
            }
        }
        // The grid reaches up over the heading's last points, and its
        // content starts that far down, so the open tile's ring, which
        // stands 1.5 pt higher than a tile's padding, is not cut off at the
        // scroll view's edge.
        .padding(.top, -albumGridRingReach)
    }
}

/// How far the grid reaches up over the heading, and starts its content down.
let albumGridRingReach: CGFloat = 2

/// The grid content's coordinate space, in which a scroll to an offset
/// measures.
private let albumGridContentSpace = "albumGridContent"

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
    /// Read the row and viewport from the same layout. Scroll callbacks can
    /// arrive from another layout and must not position the row.
    ///
    /// The rows give a detail the last detail's height until the detail
    /// that opens has laid out, so a row near the end can sit below the
    /// content's bottom for a layout. The scroll bounds that layout gives
    /// stop short of the row, and a scroll to it would go nowhere; the row
    /// counts as placed once the content holds it.
    private nonisolated static func placedTrackRow(
        _ row: RevealedTrackRow?,
        in proxy: GeometryProxy
    ) -> PlacedTrackRow? {
        guard let row else { return nil }
        guard let bounds = proxy.bounds(of: .scrollView) else {
            preconditionFailure("The album grid must be inside its scroll view")
        }
        let frame = proxy[row.bounds]
        guard frame.maxY <= proxy.size.height + 0.5 else {
            albumGridLogger.debug(
                "reveal: row \(row.trackId) laid out below the content: row \(String(describing: frame)), content height \(proxy.size.height), scroll view \(String(describing: bounds)); not placed"
            )
            return nil
        }
        albumGridLogger.debug(
            "reveal: row \(row.trackId) placed: row \(String(describing: frame)), content height \(proxy.size.height), scroll view \(String(describing: bounds))"
        )
        return PlacedTrackRow(
            trackId: row.trackId,
            frame: frame,
            scroll: AlbumGridScroll(
                offset: bounds.minY,
                visibleHeight: bounds.height,
                offsets: 0...max(0, proxy.size.height - bounds.height)
            )
        )
    }

    /// The grid's slots, each album read from the rows the list's view
    /// delivered last. The grid reads the delivery here, as it draws, so it
    /// draws its slots again when the next delivery arrives.
    private func cells(columnCount: Int) -> AlbumGridLayout {
        let delivered = list.delivered
        return AlbumGridLayout(
            totalCount: list.positionCount,
            sections: groupByArtist ? list.sections : [],
            everyCardShowsArtistLine: list.everyCardShowsArtistLine,
            columnCount: columnCount,
            idAt: { delivered?.row(at: $0)?.id },
            open: openCard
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
            albumCard(
                albumId,
                position: position,
                sectionId: sectionId,
                width: metrics.cardWidth
            )
            .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                await list.holdPage(containing: position)
            }
        case .placeholder(let position, _):
            AlbumCardPlaceholder(width: metrics.cardWidth)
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
            guard height != rowHeights.detail else { return }
            // The row opens on the detail's spring once the detail has what
            // it shows.
            if rowHeights.detail == nil {
                withAnimation(.albumDetail) {
                    rowHeights.detail = height
                }
            }
            else {
                rowHeights.detail = height
            }
        }
        .environment(\.revealedTrackId, reveal?.trackId)
        .transition(.opacity)
    }

    /// Builds the rows a screen above and below the visible area at
    /// `offset`, once the visible area comes within half a screen of the
    /// span's edge.
    private func build(around offset: CGFloat, showing height: CGFloat) {
        let top = offset - albumGridRingReach
        let needed = (top - height / 2)...(top + height * 1.5)
        if let builtSpan, builtSpan.lowerBound <= needed.lowerBound,
            builtSpan.upperBound >= needed.upperBound
        {
            return
        }
        builtSpan = (top - height)...(top + height * 2)
    }

    /// The album's card, drawn from the row the grid's query returned at
    /// `position`, or its placeholder until that row's page lands.
    @ViewBuilder
    private func albumCard(
        _ albumId: String,
        position: Int,
        sectionId: String?,
        width: CGFloat
    ) -> some View {
        if let appearance = list.row(at: position) {
            let album = appearance.album
            MacAlbumTileContainer(
                album: album,
                artistNames: appearance.displayArtistLine?.text,
                isExpanded: uiStore.selectedAlbumId == albumId
                    && (!groupByArtist || expandedSectionId == sectionId),
                isSelected: selection.contains(albumId),
                isUnplayable: appearance.primaryReleaseUnplayable,
                width: width,
                menu: cardMenu(for: albumId),
            )
            .draggable(dragPayload(for: albumId))
            .onTapGesture {
                handleTap(on: albumId, sectionId: sectionId)
            }
        }
        else {
            AlbumCardPlaceholder(width: width)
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
            albumGridLogger.debug(
                "reveal of \(reveal.albumId): scrolling to the album at \(index)"
            )
            scrollToAlbum(reveal.albumId, at: index, in: card.sectionId)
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
        let slot = AlbumGridSlot.position(index, sectionId: sectionId)
        guard let offset = viewport.offset(of: slot) else {
            albumGridLogger.warning(
                "No slot at position \(index) for album \(albumId); ending its reveal"
            )
            endReveal(of: albumId)
            return
        }
        viewport.anchor(
            .album(albumId: albumId, position: index, sectionId: sectionId)
        )
        followAnchor()
        if viewport.revealScrolls(to: offset) {
            revealArrived()
            return
        }
        scroll(to: offset)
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
    /// header above the grid folds away as the grid leaves its top, resizing
    /// the grid under the scroll.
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
        viewport.revealScrollsToRow()
        // The person sees the row on top: the slot there is the anchor.
        scroll(to: offset, keepingAnchor: false)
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

    /// Keeps the slot on top where it is on screen as the rows change, and
    /// on top for a new column count. While the cards move with the side
    /// pane, the rows stand shifted so that the slot on top stays where it
    /// is, and the move's end puts the anchor back.
    ///
    /// When the rows take a new height, the scroll lands in the layout that
    /// gives the content that height, so the rows and the offset reach the
    /// screen in the same frame.
    private func keepAnchor(columnChanged: Bool, resized: Bool = false) {
        guard viewport.anchor != nil, paneMotion == nil else { return }
        if columnChanged {
            viewport.putAnchorOnTop()
        }
        guard let offset = viewport.keptOffset() else { return }
        if resized {
            scrollWhenResized(to: offset)
        }
        else {
            scroll(to: offset)
        }
    }

    /// Moves every card to its place in the columns of `width` on the side
    /// pane's spring, with the rows standing as far above their places as
    /// keeps the slot on top where it is on screen.
    private func moveWithSidePane(to width: CGFloat) {
        let metrics = AlbumGridMetrics(width: width, fullWidth: fullWidth)
        let layout = cells(columnCount: metrics.columnCount)
        let offset = viewport.scroll.offset
        // The slot the person last scrolled to stays the one on top, so that
        // the pane closing brings back what it opened over. With none yet,
        // the slot on top now.
        if viewport.anchor == nil {
            viewport.anchorTopSlot()
            followAnchor()
        }
        var shift: CGFloat = 0
        if let anchor = viewport.anchor {
            if let index = layout.index(of: anchor.slot),
                let target = AlbumGridRows(
                    layout: layout,
                    metrics: metrics,
                    heights: rowHeights
                )?
                .offset(
                    ofSlot: index,
                    delta: anchor.delta,
                    visibleHeight: viewport.scroll.visibleHeight
                )
            {
                shift = target - offset
            }
            else {
                albumGridLogger.warning(
                    "No place for the slot on top, \(String(describing: anchor.slot)), in the columns of width \(width); the cards move without keeping it on top"
                )
            }
        }
        let motion = AlbumGridPaneMotion(
            number: (paneMotion?.number ?? 0) + 1,
            shift: shift
        )
        // The move ends once the spring has stopped, so that the rows take
        // their places where the cards stand.
        withAnimation(QueuePanelMotion.spring, completionCriteria: .removed) {
            columnsWidth = width
            paneMotion = motion
        } completion: {
            endPaneMotion(motion)
        }
    }

    /// The rows take their places and the scroll moves to keep the anchor
    /// where it is, in the same frame, so nothing moves on screen. An anchor
    /// with no place in the rows leaves the scroll where it is.
    private func endPaneMotion(_ motion: AlbumGridPaneMotion) {
        guard paneMotion == motion else { return }
        var still = Transaction()
        still.disablesAnimations = true
        withTransaction(still) { paneMotion = nil }
        guard let anchor = viewport.anchor else { return }
        if let offset = viewport.anchorOffset {
            scrollWhenResized(to: offset)
        }
        else {
            albumGridLogger.warning(
                "No place for the slot on top, \(String(describing: anchor.slot)), as the cards' move with the side pane ends; the scroll stays where it is"
            )
        }
    }

    /// Scrolls to content offset `offset` in the layout that gives the
    /// content its next height, keeping the anchor, and builds the rows
    /// there in the same turn.
    private func scrollWhenResized(to offset: CGFloat) {
        guard abs(offset - viewport.scroll.offset) >= 0.5 else { return }
        viewport.scrolls(to: offset)
        build(around: offset, showing: viewport.scroll.visibleHeight)
        scroller.scrollWhenResized(to: offset)
    }

    /// Scrolls to content offset `offset` on the AppKit scroll view, with no
    /// animation, in the layout that gives the content the height the
    /// offset needs, and builds the rows there in the same turn.
    private func scroll(to offset: CGFloat, keepingAnchor: Bool = true) {
        guard abs(offset - viewport.scroll.offset) >= 0.5 else { return }
        if keepingAnchor {
            viewport.scrolls(to: offset)
        }
        build(around: offset, showing: viewport.scroll.visibleHeight)
        scroller.scroll(to: offset)
    }

    /// Cmd toggles the album in the selection, shift extends the range, and a
    /// plain click clears the selection and toggles the album's detail.
    private func handleTap(on albumId: String, sectionId: String?) {
        let modifiers = NSEvent.modifierFlags
        if modifiers.contains(.command) {
            selection.setSelected(
                albumId,
                selected: !selection.contains(albumId),
                sectionId: sectionId
            )
            gridFocused = true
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
            gridFocused = true
        }
        else {
            selection.clear()
            // The person chose what to look at.
            reveal = nil
            withAnimation(.albumDetail) {
                let isOpen =
                    uiStore.selectedAlbumId == albumId
                    && (!groupByArtist || expandedSectionId == sectionId)
                openedCard = AlbumGridCard(
                    albumId: albumId,
                    sectionId: sectionId
                )
                uiStore.selectAlbum(
                    isOpen ? nil : albumId
                )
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

#if DEBUG
    // MARK: - Previews

    private struct GridPreview: View {
        let width: CGFloat
        let height: CGFloat
        private let sortCriteria: [BridgeSortCriterion] = [
            BridgeSortCriterion(field: .dateAdded, direction: .descending)
        ]

        var body: some View {
            let list = AlbumList.preview(albums: PreviewData.albums)
            MacAlbumGrid(
                source: AlbumGridSource(list: list, sortCriteria: sortCriteria),
                fullWidth: false,
                selection: AlbumGridSelection(),
                onPlay: { _ in },
                onAddToQueue: { _ in },
                onAddNext: { _ in },
                onDeleteAlbum: { _ in },
            ) { albumId in
                AlbumDetailView(albumId: albumId)
            }
            .frame(width: width, height: height)
            // The production grid is backdropped by LibraryView's page
            // gradient; previews stand in with the flat base color.
            .background(Theme.background)
        }
    }

    #Preview("Grid \u{2014} Wide") {
        GridPreview(width: 1100, height: 700)
            .albumDetailPreviewEnvironment()
            // A preview has no main window, which is what nil says.
            .environment(\.mainContentRest, nil)
    }

    #Preview("Grid \u{2014} Medium") {
        GridPreview(width: 700, height: 600)
            .albumDetailPreviewEnvironment()
            // A preview has no main window, which is what nil says.
            .environment(\.mainContentRest, nil)
    }

    #Preview("Grid \u{2014} Narrow") {
        GridPreview(width: 400, height: 600)
            .albumDetailPreviewEnvironment()
            // A preview has no main window, which is what nil says.
            .environment(\.mainContentRest, nil)
    }
#endif
