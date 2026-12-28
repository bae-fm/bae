import AppKit
import BaeKit
import Observation

/// The grid's album cards: what each shows, its selection's tint, the ⋯
/// button of the card under the pointer, and the pages the cards hold.
extension AlbumGridDocumentView {
    /// The tile for `cell`, the cell of the album `albumId`, showing what
    /// the input gives it, made when the grid had none; nil when the list
    /// holds no row there.
    func cardView(
        for cell: AlbumGridCell,
        albumId: String,
        metrics: BridgeAlbumGridMetrics,
        input: AlbumGridInput,
        redraw: Bool
    ) -> MacAlbumTile? {
        guard let given = input.card(cell) else { return nil }
        let props = given.props
        guard let tile = slots[cell.id]?.card else {
            let tile = MacAlbumTile(
                props,
                actions: given.actions,
                decodeSide: metrics.coverSide,
                locale: locale,
                images: input.images,
                bugReporter: bugReporter
            )
            tile.colors = cardColors
            tile.layoutDirection = direction
            recordContent(props, ofAlbum: albumId)
            return tile
        }
        tile.colors = cardColors
        tile.layoutDirection = direction
        tile.locale = locale
        // A drag of the window's edge changes the covers' side at each step,
        // so the tiles take it when the drag ends.
        if !inLiveResize {
            tile.decodeSide = metrics.coverSide
        }
        guard redraw else { return tile }
        var shown = props
        shown.selected = tile.props.selected
        shown.hover = tile.props.hover
        if shown != tile.props {
            recordContent(props, ofAlbum: albumId)
            tile.props = shown
        }
        select(tile, props.selected)
        tile.actions = given.actions
        return tile
    }

    /// Records that a tile takes words or a cover it did not show.
    private func recordContent(
        _ props: MacAlbumTile.Props,
        ofAlbum albumId: String
    ) {
        #if DEBUG
            recorder?.did(.cardContent)
            recorder?.title(props.title, ofAlbum: albumId)
        #endif
    }

    /// Puts `tile` in the selection or takes it out.
    private func select(_ tile: MacAlbumTile, _ selected: Bool) {
        guard tile.props.selected != selected else { return }
        #if DEBUG
            recorder?.did(.cardTint)
        #endif
        tile.props.selected = selected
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
            for case .card(let tile, let albumId) in slots.values {
                select(tile, selection.contains(albumId))
            }
        } onChange: { [weak self] in
            Task { @MainActor in
                guard let self else { return }
                self.followsSelection = false
                self.followSelection()
                // The ⋯ menu acts on the selection as it stands.
                self.showMoreMenu(on: self.moreMenu.tile)
            }
        }
    }

    /// Holds the pages of the cards and placeholders of `built`.
    func holdPages(of built: [AlbumGridPlacedCell], input: AlbumGridInput) {
        var positions: Set<Int> = []
        for slot in built {
            switch slot.cell {
            case .album(let position, _, _), .placeholder(let position, _):
                positions.insert(position)
            case .heading, .detail:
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

    /// Shows the ⋯ button on the tile whose place the rows give under
    /// `point`, or on none. A tile built again for the same album takes the
    /// button too.
    func hover(at point: CGPoint?) {
        let tile = point.flatMap { point in
            cards.values.first { $0.modelFrame.contains(point) }
        }
        if tile !== moreMenu.tile {
            showMoreMenu(on: tile)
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

    /// Shows the ⋯ button on `tile` or takes it away.
    private func showMoreMenu(on tile: MacAlbumTile?) {
        guard let tile else {
            moreMenu.hide()
            return
        }
        moreMenu.show(on: tile, hosted: hosted)
    }
}
