import AppKit
import BaeKit
import Observation

/// The grid's album cards: what each shows, its selection's tint, the ⋯
/// button of the card under the pointer, and the pages the cards hold.
extension AlbumGridDocumentView {
    /// The tile for `cell`, showing what the input gives it, made when the
    /// grid had none; nil when the list holds no row there.
    func cardView(
        for cell: AlbumGridCell,
        existing: MacAlbumTile?,
        metrics: AlbumGridMetrics,
        input: AlbumGridInput,
        redraw: Bool
    ) -> MacAlbumTile? {
        guard let given = input.card(cell) else { return nil }
        var props = given.props
        props.hover = moreMenu.card == cell.id
        guard let tile = existing else {
            let tile = MacAlbumTile(
                props,
                actions: given.actions,
                decodeSide: metrics.coverSide,
                images: input.images
            )
            tile.colors = cardColors
            recordContent(props, of: cell)
            return tile
        }
        tile.colors = cardColors
        guard redraw else { return tile }
        var shown = props
        shown.selected = tile.props.selected
        shown.hover = tile.props.hover
        if shown != tile.props {
            recordContent(props, of: cell)
        }
        tile.props = props
        tile.decodeSide = metrics.coverSide
        tile.actions = given.actions
        return tile
    }

    /// Records that a tile takes words or a cover it did not show.
    private func recordContent(
        _ props: MacAlbumTile.Props,
        of cell: AlbumGridCell
    ) {
        #if DEBUG
            guard case .album(_, let albumId, _) = cell else { return }
            recorder?.did(.cardContent)
            recorder?.title(props.title, ofAlbum: albumId)
        #endif
    }

    /// The grid's tiles, by their slots.
    var cards: [AlbumGridCell.Identity: MacAlbumTile] {
        slots.compactMapValues(\.card)
    }

    /// Sets each tile's `selected` from the selection, now and whenever the
    /// selection changes, so that a change of it draws only the tiles whose
    /// tint changed.
    func followSelection() {
        guard !followsSelection, let selection = input?.selection else {
            return
        }
        followsSelection = true
        withObservationTracking {
            for (id, tile) in cards {
                guard case .album(let albumId, _) = id else { continue }
                tile.props.selected = selection.contains(albumId)
            }
        } onChange: { [weak self] in
            Task { @MainActor in
                guard let self else { return }
                self.followsSelection = false
                self.followSelection()
                // The ⋯ menu acts on the selection as it stands.
                self.showMoreMenu(over: self.moreMenu.card)
            }
        }
    }

    /// Holds the pages of the cards and placeholders of `built`.
    func holdPages(of built: [AlbumGridRows.Slot], input: AlbumGridInput) {
        var positions: Set<Int> = []
        for slot in built {
            switch slot.cell {
            case .album(let position, _, _), .placeholder(let position, _):
                positions.insert(position)
            case .heading, .sectionFiller, .detail, .filler:
                break
            }
        }
        pageHolds.hold(positions, of: input.list)
    }

    // MARK: The ⋯ button

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        guard trackingAreas.isEmpty else { return }
        addTrackingArea(
            NSTrackingArea(
                rect: .zero,
                options: [
                    .mouseMoved, .mouseEnteredAndExited, .activeInActiveApp,
                    .inVisibleRect,
                ],
                owner: self
            )
        )
    }

    override func mouseMoved(with event: NSEvent) {
        hover(at: convert(event.locationInWindow, from: nil))
    }

    override func mouseEntered(with event: NSEvent) {
        hover(at: convert(event.locationInWindow, from: nil))
    }

    override func mouseExited(with _: NSEvent) {
        hover(at: nil)
    }

    /// Shows the ⋯ button over the card whose place the rows give under
    /// `point`, or none.
    func hover(at point: CGPoint?) {
        let id = point.flatMap { point in
            cards.first { $0.value.modelFrame.contains(point) }?.key
        }
        if id != moreMenu.card {
            showMoreMenu(over: id)
        }
    }

    /// The pointer may stand over another card once a pass has moved the
    /// cards or the scroll, or once the ⋯ menu has closed.
    func hoverWherePointerIs() {
        guard let window, NSApp.isActive else {
            hover(at: nil)
            return
        }
        let point = convert(window.mouseLocationOutsideOfEventStream, from: nil)
        hover(at: visibleRect.contains(point) ? point : nil)
    }

    /// Shows the ⋯ button on the tile `id`, with that tile's menu, or
    /// takes it away.
    private func showMoreMenu(over id: AlbumGridCell.Identity?) {
        guard let id, let tile = cards[id] else {
            moreMenu.hide()
            return
        }
        moreMenu.show(
            on: tile,
            id: id,
            menu: tile.actions.menu(),
            hosted: hosted
        )
    }
}
