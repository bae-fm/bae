import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import MacComponents
import MacServices
import SwiftUI
import os.log

private let albumGridLogger = Logger.bae("MacAlbumGrid")

public struct MacAlbumGrid<ExpansionContent: View>: View {
    @CountsBody(MacAlbumGrid.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library
    @Environment(ImageStore.self)
    private var images
    /// The window's side pane motion, which a host outside the main window
    /// gives none.
    @Environment(\.sidePaneMotion)
    private var sidePane
    @Environment(\.accessibilityReduceMotion)
    private var reducesMotion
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
    /// What the library's heading above the grid shows, which the grid
    /// places with its rows; none by default.
    var heading: MacLibraryHeadingContent?
    /// The open album's detail. The detail's slot keeps the view this gave
    /// it until the slot shows another album, so
    /// what the view shows that changes, it reads from observable stores.
    let expansionContent: (String, AlbumPageReader) -> ExpansionContent

    public init(
        source: AlbumGridSource,
        fullWidth: Bool,
        selection: AlbumGridSelection,
        onPlay: @escaping ([String]) -> Void,
        onAddToQueue: @escaping ([String]) -> Void,
        onAddNext: @escaping ([String]) -> Void,
        onDeleteAlbum: @escaping (String) -> Void,
        state: AlbumGridState? = nil,
        heading: MacLibraryHeadingContent? = nil,
        @ViewBuilder expansionContent:
            @escaping (String, AlbumPageReader) -> ExpansionContent
    ) {
        self.source = source
        self.fullWidth = fullWidth
        self.selection = selection
        self.onPlay = onPlay
        self.onAddToQueue = onAddToQueue
        self.onAddNext = onAddNext
        self.onDeleteAlbum = onDeleteAlbum
        self.state = state
        self.heading = heading
        self.expansionContent = expansionContent
    }

    @State
    private var ownState = AlbumGridState()
    /// The recorder of the window's motion, when a test made one.
    @Environment(\.motionRecorder)
    private var motionRecorder: MotionRecorderHandle?
    #if DEBUG
        /// Counts a reveal's scroll until its task starts, so that a test's
        /// window has not settled before then.
        @Environment(\.windowPendingWork)
        private var pendingWork
    #endif
    /// The reveal the grid took from `UiStore.albumReveals` and has not
    /// shown yet. It follows where core places the album's card, and ends
    /// once the grid has shown the card or flashed the row, or sooner when
    /// the grid holds no card of the album, cannot read where the card is,
    /// or the person scrolls, clicks a card or opens another album.
    private var reveal: AlbumReveal? { revealedTrack.reveal }
    /// Holds `reveal`, which the detail's rows read for their track, so that
    /// the detail's slot is not built again as the reveal starts or ends.
    @State
    private var revealedTrack = RevealedTrack()

    private var held: AlbumGridState { state ?? ownState }
    private var viewport: AlbumGridViewport { held.viewport }
    private var lists: AlbumGridLists { held.lists }
    private var openedCard: BridgeAlbumCard? {
        get { held.openedCard }
        nonmutating set { held.openedCard = newValue }
    }
    private var detailCard: AlbumGridOpenCard? { held.placedDetail?.card }
    private var openCount: Int { held.openCount }

    private var drawn: AlbumGridSource { lists.drawn ?? source }
    private var list: AlbumList { drawn.list }
    private var sortCriteria: [BridgeSortCriterion] { drawn.sortCriteria }
    private var groupByArtist: Bool { drawn.groupByArtist }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = connectViewport()
        let shown = details.shown
        let delivered = list.delivered
        let rows = lists.rows(
            of: drawn,
            open: openAlbumCard,
            details: shown.places,
            in: viewport,
            models: held.models
        )
        let anchorMark = lists.anchorMark(of: drawn, in: viewport)
        AlbumGridView(
            viewport: viewport,
            sidePane: sidePane,
            input: AlbumGridInput(
                model: models(),
                // The grid reads the list here, as it draws, so it draws its
                // slots again when the next delivery arrives.
                loadedCard: list.loadedCards(),
                anchorMark: anchorMark,
                drawnCard: shown.drawn?.card,
                opening: rows == .draws ? opening(of: shown) : .waits,
                fullWidth: fullWidth,
                heading: heading,
                albumPlace: {
                    lists.keptPlace(among: shown.places, of: drawn)
                },
                stoppedPlace: { lists.stoppedPlace(of: drawn, in: viewport) },
                card: { cell in card(cell, in: delivered) },
                slot: { cell in
                    slotContent(
                        cell,
                        opening: shown.open?.page,
                        closing: shown.drawn?.page
                    )
                },
                strip: { section in
                    AnyView(
                        MacArtistGroupHeading(
                            name: section.title,
                            picture: section.image,
                            pinned: true,
                            open: { uiStore.openPerson(section.id) }
                        )
                        // The scroll view reaches up over the library
                        // heading's last points, above the strip, where the
                        // covers would show through.
                        .background(alignment: .top) {
                            Rectangle()
                                .fill(Theme.background)
                                .frame(height: albumGridRingReach)
                                .offset(y: -albumGridRingReach)
                        }
                    )
                },
                list: list,
                selection: selection,
                images: images,
                onBackgroundClick: {
                    if !selection.isEmpty {
                        selection.clear()
                    }
                },
                onEscape: {
                    guard !selection.isEmpty else { return false }
                    selection.clear()
                    return true
                },
                showError: { uiStore.showError($0) }
            )
        )
        .accessibilityIdentifier("album-grid")
        // A view above that turns animations off, such as a shot's, makes
        // the grid's changes land at once.
        .transaction { viewport.animatesChanges = !$0.disablesAnimations }
        .modifier(Reads(grid: self, rows: rows, details: shown.places))
        .onDisappear {
            endReveal()
            if state == nil {
                held.closeDetail()
            }
            else {
                held.leaveGrid()
            }
        }
        .onReceive(uiStore.albumReveals.requests) { request in
            // An album opened from outside the grid clears the picks, as a
            // plain click on a card does.
            selection.clear()
            revealedTrack.begin(request)
            updateRevealPlace()
        }
        .countsLayout(countsBody)
    }
}

extension MacAlbumGrid {
    /// The open album's card: the one the person opened, else its first.
    private var openAlbumCard: BridgeAlbumCard? {
        guard let albumId = uiStore.selectedAlbumId else { return nil }
        return BridgeAlbumCard(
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
    private var openPlace: BridgeAlbumPlace? {
        guard let request = placeRequest,
            case .some(let place?) = lists.openPlaces.place(request)
        else { return nil }
        return place
    }

    /// Start scrolling when the request has a card, and follow its place
    /// until the grid shows it.
    private func updateRevealPlace() {
        guard let reveal else { return }
        guard let request = placeRequest, request.albumId == reveal.albumId,
            let place = lists.openPlaces.place(request)
        else {
            revealedTrack.waitForPlace()
            viewport.endRevealScroll()
            return
        }
        guard let place else {
            albumGridLogger.warning(
                "No card of album \(reveal.albumId) under the current sort; ending its reveal"
            )
            endReveal(of: reveal.albumId)
            return
        }
        #if DEBUG
            var scheduled = pendingWork?.begin(.scheduledRead)
        #endif
        revealedTrack.show(at: place) {
            #if DEBUG
                _ = scheduled.take()
            #endif
            await show(reveal, at: place)
        }
    }

    /// The details the grid draws and where.
    private var details: AlbumGridDetails {
        AlbumGridDetails(held: held, source: drawn, openCard: openAlbumCard)
    }

    private func opening(
        of shown: AlbumGridDetails.Shown
    ) -> AlbumGridInput.Opening {
        switch shown {
        case .waits:
            .waits
        case .draws(let open, _, _):
            .draws(
                open.map { detail in
                    AlbumGridInput.OpenDetail(
                        card: detail.card,
                        reader: ObjectIdentifier(detail.page.reader),
                        listing: detail.listing
                    ) { card in
                        held.placeDetail(
                            card,
                            page: detail.page,
                            listing: detail.listing
                        )
                    }
                }
            )
        }
    }

    /// What the grid asks core to place for the drawn detail's card.
    private var drawnPlaceRequest: AlbumPlaceRequest? {
        held.drawnCard.map(drawn.placeRequest(of:))
    }

    /// The group whose card of `albumId` shows the album's detail under it:
    /// the drawn detail's, or until the grid draws it, core's.
    private func openSectionId(of albumId: String) -> String? {
        if let drawn = held.placedDetail, drawn.card.albumId == albumId {
            return drawn.listing.sectionId
        }
        return openPlace?.sectionId
    }
}

extension MacAlbumGrid {
    /// Follows the selection and the card places independently of drawing
    /// the grid. Opening a read leaves the current rows where they are.
    private struct Reads: ViewModifier {
        let grid: MacAlbumGrid
        /// What the grid does with the rows its drawn list has now.
        let rows: AlbumGridRowsAnswer
        /// Where the details that the grid shows are.
        let details: [(card: BridgeAlbumCard, place: BridgeAlbumPlace)]

        func body(content: Content) -> some View {
            // Read here, so that a scroll that leaves the detail on top lets
            // its row go without drawing the grid again.
            let keptRow = grid.lists.keptRow(
                for: rows,
                details: details,
                of: grid.list
            )
            content
                .modifier(
                    AlbumGridListSwitch(
                        lists: grid.lists,
                        source: grid.source,
                        open: grid.openAlbumCard,
                        viewport: grid.viewport,
                        models: grid.held.models
                    )
                )
                .readTask(id: grid.lists.keptRequest(in: grid.drawn)) {
                    await grid.lists.followKept(
                        in: grid.drawn,
                        library: grid.library,
                        viewport: grid.viewport,
                        showError: { grid.uiStore.showError($0) }
                    )
                }
                .readTask(id: grid.lists.stoppedRequest(in: grid.drawn)) {
                    await grid.lists.followStopped(
                        in: grid.drawn,
                        library: grid.library,
                        showError: { grid.uiStore.showError($0) }
                    )
                }
                .readTask(id: keptRow, reads: keptRow != nil) {
                    await keptRow?.load(in: grid.list)
                }
                .readTask(id: grid.placeRequest) {
                    await grid.followOpenPlace()
                }
                .readTask(id: grid.drawnPlaceRequest) {
                    await grid.followDrawnPlace()
                }
                .onChange(of: grid.listMarks, initial: true) {
                    grid.list.setMarkedCards($1.cards)
                }
                .modifier(AlbumGridPageChoice(read: grid.readPage))
                .onChange(of: grid.uiStore.selectedAlbumId, initial: true) {
                    grid.detailSelectionChanged(from: $0, to: $1)
                }
        }
    }

    /// The cards the drawn list marks, with the list that takes them.
    private struct ListMarks: Equatable {
        // periphery:ignore - compared, never read: a list that replaces the
        // drawn one takes the cards again.
        let epoch: LoadEpoch
        let cards: [BridgeAlbumCard]
    }

    private var listMarks: ListMarks {
        var cards = details.listCards
        if let kept = lists.kept, !cards.contains(kept) {
            cards.append(kept)
        }
        return ListMarks(epoch: list.loadEpoch, cards: cards)
    }

    /// Follows the place of the drawn detail's card, which stays drawn while
    /// another album opens.
    private func followDrawnPlace() async {
        guard let request = drawnPlaceRequest else { return }
        await lists.openPlaces.follow(request, in: library) { error in
            // The open album's follow shows the failure of its own request.
            if request != placeRequest { uiStore.showError(error) }
        }
    }

    /// Follows the chosen card and closes the detail when its card leaves.
    private func followOpenPlace() async {
        updateRevealPlace()
        guard let request = placeRequest else {
            lists.openPlaces.forgetLatest()
            return
        }
        await lists.openPlaces.follow(request, in: library) { place in
            guard placeRequest == request else { return }
            updateRevealPlace()
            if place == nil {
                uiStore.closeAlbumDetail(ifSelected: request.albumId)
            }
        } showError: { error in
            // The grid cannot show the album without its place.
            endReveal(of: request.albumId)
            uiStore.showError(error)
        }
    }

    private func detailSelectionChanged(
        from closed: String?,
        to albumId: String?
    ) {
        // Another album open, or none: the person moved on.
        if reveal?.albumId != albumId { endReveal() }
        guard closed != albumId || (albumId == nil && detailCard != nil)
        else { return }
        // A detail that opens where none stood is a new slot.
        if closed == nil, albumId != nil {
            held.openedDetail()
        }
        if albumId == nil {
            // A detail that closes from outside the grid takes the
            // same spring as one closed by a click on its card.
            if !viewport.animating {
                keepOpenCardInPlace()
                viewport.animated(armed: true) {
                    viewport.releaseDetailAnchor()
                }
            }
            held.closeDetail()
        }
    }
}

/// How far the grid's scroll view reaches up over the heading, and starts its
/// content down, so the open tile's ring, which stands 1.5 pt higher than a
/// tile's padding, is not cut off at the scroll view's edge.
let albumGridRingReach: CGFloat = 2

/// A revealed track's row and where a layout puts it in the content.
struct PlacedRowFrame: Equatable {
    let trackId: String
    let frame: CGRect

    /// The revealed track's row, where the detail's layout puts it in the
    /// detail's slot.
    static func inSlot(
        _ row: RevealedTrackRow?,
        in proxy: GeometryProxy
    ) -> PlacedRowFrame? {
        guard let row else { return nil }
        return PlacedRowFrame(trackId: row.trackId, frame: proxy[row.bounds])
    }
}

extension MacAlbumGrid {
    /// The revealed track's row as the detail's layout leaves it, in the
    /// document, where the rows put the detail.
    ///
    /// A later change in the detail can place a track below the content's
    /// bottom before the grid applies the new height. The row counts as
    /// placed once the content holds it and the scroll can reach it.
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

    /// The list's model at any columns; the grid's AppKit view picks the
    /// column count.
    private func models()
        -> (_ metrics: BridgeAlbumGridMetrics) -> AlbumGridModel
    {
        let totalCount = list.positionCount
        let grouping = drawn.grouping
        let models = held.models
        return { metrics in
            models.model(
                totalCount: totalCount,
                grouping: grouping,
                metrics: metrics
            )
        }
    }

    /// What the slot of a heading's or the detail's `cell` shows.
    private func slotContent(
        _ cell: AlbumGridCell,
        opening: AlbumGridState.Page?,
        closing: AlbumGridState.Page?
    ) -> AlbumGridSlotContent? {
        var shows = AlbumGridSlotContent.Shows(cell: cell)
        switch cell {
        case .detail(let albumId):
            guard
                let page = opening?.albumId == albumId ? opening : closing,
                page.albumId == albumId
            else { return nil }
            shows.detail = AlbumGridSlotContent.Detail(
                openCount: openCount,
                reader: ObjectIdentifier(page.reader)
            )
            return AlbumGridSlotContent(shows: shows) {
                AnyView(detailSlot(albumId, reader: page.reader))
            }
        case .heading(let section):
            return AlbumGridSlotContent(shows: shows) {
                AnyView(
                    MacArtistGroupHeading(
                        name: section.title,
                        picture: section.image,
                        open: { uiStore.openPerson(section.id) }
                    )
                    .frame(maxWidth: .infinity, alignment: .leading)
                )
            }
        case .album, .placeholder:
            return nil
        }
    }

    private func detailSlot(_ albumId: String, reader: AlbumPageReader)
        -> some View
    {
        AlbumExpansionSlot(
            content: expansionContent(albumId, reader)
        ) { height in
            guard reader.hasContent else { return }
            detailReported(albumId, height: height)
        }
        .id(openCount)
        .environment(\.revealedTrack, revealedTrack)
        // The row's place as each layout leaves it. An onChange of it acts
        // at most once a frame and loses a later place laid out in the same
        // frame, which the reveal measures the row at.
        .overlayPreferenceValue(RevealedTrackRowKey.self) { row in
            Color.clear
                .onGeometryChange(for: PlacedRowFrame?.self) { proxy in
                    PlacedRowFrame.inSlot(row, in: proxy)
                } action: { frame in
                    placeRevealedRow(frame, inDetailOf: albumId)
                }
                .allowsHitTesting(false)
        }
        .stoppingAlignmentQuestions()
    }

    private func readPage(_ request: BridgeAlbumDetailRequest) {
        held.readPage(request, in: library) { [uiStore] albumId in
            uiStore.closeAlbumDetail(ifSelected: albumId)
        }
    }

    /// What the tile of an album's `cell` shows, from the row `delivered`
    /// has at its position, and what it does with its input; nil for any
    /// other cell, or until that row's page lands. The grid's document sets
    /// `hover`.
    private func card(
        _ cell: AlbumGridCell,
        in delivered: ListViewDelivery<BridgeAlbumAppearance>?
    ) -> (props: MacAlbumTile.Props, actions: MacAlbumTile.Actions)? {
        guard case .album(let position, let albumId, let sectionId) = cell,
            let appearance = delivered?.row(at: position)
        else { return nil }
        let album = appearance.album
        return (
            MacAlbumTile.Props(
                title: album.title,
                artist: appearance.displayArtistLine?.text,
                year: album.year,
                cover: album.cover,
                open: isOpen(albumId, in: sectionId),
                selected: selection.contains(albumId),
                unplayable: appearance.primaryReleaseUnplayable,
                hover: false
            ),
            MacAlbumTile.Actions(
                tap: { modifiers in
                    handleTap(
                        on: albumId,
                        position: position,
                        sectionId: sectionId,
                        modifiers: modifiers
                    )
                },
                menu: { cardMenu(for: albumId) },
                payload: { dragPayload(for: albumId) }
            )
        )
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
    private func show(_ reveal: AlbumReveal, at card: BridgeAlbumPlace) async {
        viewport.endRevealScroll()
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
            if reveal.trackId != nil,
                uiStore.selectedAlbumId == reveal.albumId,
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
    /// there. Where the content's end stops the scroll short of the card, the
    /// album's detail, as it opens, brings the card the rest of the way on
    /// its spring, and the grid arrives at the album then.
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
        guard let place = viewport.revealOffset(of: card) else {
            albumGridLogger.warning(
                "No slot at position \(index) for album \(albumId); ending its reveal"
            )
            endReveal(of: albumId)
            return
        }
        // The scroll comes to the card in the next layout pass, and the
        // pass tells the grid once it has come.
        let arrived = viewport.revealScrolls(
            to: card,
            at: place.offset,
            stopsShort: place.stopsShort
        )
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
            endReveal(of: reveal.albumId)
            uiStore.flashTrack(row.trackId)
            #if DEBUG
                UiTestEvent.trackRevealed.emit(to: motionRecorder)
            #endif
            return
        }
        albumGridLogger.debug(
            "reveal: scrolling to y \(offset) for row \(row.trackId)"
        )
        viewport.scrollsToRow(at: offset, inDetailOf: reveal.albumId)
    }

    /// Ends the reveal and releases its scroll and page hold.
    private func endReveal(of albumId: String? = nil) {
        guard revealedTrack.end(of: albumId) else { return }
        viewport.holdRowBelowContent(nil)
        viewport.endRevealScroll()
    }

    /// Follows the place of the album the grid keeps on top, and of the one
    /// its columns stopped short of, once either is another album or none.
    private func followAnchor() {
        lists.keep(viewport.state)
    }

    /// The open detail has changed height since the grid placed it.
    private func detailReported(_ albumId: String, height: CGFloat) {
        guard height > 0, uiStore.selectedAlbumId == albumId,
            let detail = viewport.drawn?.names.detail,
            detail.albumId == albumId,
            let laid = viewport.heights.details[detail.key], height != laid
        else { return }
        viewport.animated(armed: true) {
            viewport.heights.details[detail.key] = height
        }
    }

    /// A detail closes: its album's card stays where it is on screen, as it
    /// does when the person clicks the card. An album that left the list has
    /// no card to keep: the slot on top stays, with the way back to what a
    /// change of the width stopped short of. Core places such an album
    /// nowhere, and its page's reads find it gone, in either order.
    private func keepOpenCardInPlace() {
        guard let detail = held.placedDetail,
            !detail.page.reader.isMissing,
            drawnPlaceRequest.flatMap(lists.openPlaces.answer) != .some(nil)
        else { return }
        viewport.anchorCard(
            albumId: detail.card.albumId,
            position: detail.card.position,
            sectionId: detail.listing.sectionId
        )
        followAnchor()
    }

    /// Wires the viewport to this grid: what draws the grid again, and what
    /// follows the scroll.
    private func connectViewport() {
        viewport.reducesMotion = reducesMotion
        viewport.onMove = { move in moved(move) }
        viewport.onAnchor = { followAnchor() }
        // The list sizes its window from the slots the grid fits before any
        // card arrives: every column of each row that fits.
        viewport.onScreen = { screen in
            lists.measured(screen, drawing: list)
        }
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
        viewport.onWheel = { endReveal() }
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
            endReveal()
        }
        #if DEBUG
            if phase == .idle {
                UiTestEvent.scrollRested.emit(to: motionRecorder)
            }
        #endif
    }

    /// Cmd toggles the album in the selection, shift extends the range, and a
    /// plain click clears the selection and closes the album's detail when the
    /// tile shows it open, and opens it otherwise.
    private func handleTap(
        on albumId: String,
        position: Int,
        sectionId: String?,
        modifiers: NSEvent.ModifierFlags
    ) {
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
                counting: library.unanswered,
                onFailure: { uiStore.showError($0) }
            )
            viewport.focus()
        }
        else {
            selection.clear()
            // The person chose what to look at.
            endReveal()
            // The card the person clicked stays where it is on screen as its
            // detail opens or closes, whatever else moves.
            viewport.anchorCard(
                albumId: albumId,
                position: position,
                sectionId: sectionId
            )
            followAnchor()
            openedCard = BridgeAlbumCard(albumId: albumId, sectionId: sectionId)
            if isOpen(albumId, in: sectionId) {
                viewport.animated { uiStore.closeAlbumDetail() }
            }
            else {
                uiStore.selectAlbum(albumId)
                readPage(uiStore.albumPageRequest(for: albumId))
            }
        }
    }

    /// Whether the card of `albumId` in the group of `sectionId` shows its
    /// album's detail open under it.
    private func isOpen(_ albumId: String, in sectionId: String?) -> Bool {
        uiStore.selectedAlbumId == albumId
            && (!groupByArtist || openSectionId(of: albumId) == sectionId)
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
