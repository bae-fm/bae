import AppKit
import BaeKit
import Observation

/// The grid's album cards: what each shows, its selection's tint, the ⋯
/// button of the card under the pointer, and the pages the cards hold.
extension AlbumGridDocumentView {
    /// The card for `cell`, at `position` of the list, showing what the
    /// input gives it, made when the grid had none; nil when the list holds
    /// no row there.
    func cardView(
        for cell: AlbumGridCell,
        existing: AlbumCardView?,
        metrics: AlbumGridMetrics,
        input: AlbumGridInput,
        redraw: Bool
    ) -> AlbumCardView? {
        guard let given = input.card(cell) else { return nil }
        let card = existing ?? AlbumCardView(images: input.images)
        card.colors = cardColors
        guard existing == nil || redraw else { return card }
        if card.content != given.content {
            #if DEBUG
                recorder?.did(.cardContent)
                recorder?
                    .title(
                        given.content.album.title,
                        ofAlbum: given.content.album.id
                    )
            #endif
        }
        card.show(given.content, decodeSide: metrics.coverSide)
        card.actions = given.actions
        card.isSelected = input.selection.contains(given.content.album.id)
        return card
    }

    /// The grid's cards, by their slots.
    var cards: [AlbumGridCell.Identity: AlbumCardView] {
        slots.compactMapValues(\.card)
    }

    /// Sets each card's tint from the selection, now and whenever the
    /// selection changes, so that a change of it draws only the cards whose
    /// tint changed.
    func followSelection() {
        guard !followsSelection, let selection = input?.selection else {
            return
        }
        followsSelection = true
        withObservationTracking {
            for card in cards.values {
                guard let albumId = card.content?.album.id else { continue }
                card.isSelected = selection.contains(albumId)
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
        placeMoreMenu()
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

    /// Puts the ⋯ button over the card `id`, with that card's menu, or
    /// takes it away.
    private func showMoreMenu(over id: AlbumGridCell.Identity?) {
        guard let id, let actions = cards[id]?.actions else {
            moreMenu.hide()
            return
        }
        moreMenu.show(over: id, menu: actions.menu(), hosted: hosted)
    }

    /// Moves the ⋯ button with its card.
    func placeMoreMenu() {
        guard let id = moreMenu.card else { return }
        guard let card = cards[id] else {
            moreMenu.hide()
            return
        }
        moreMenu.place(over: card.frame, layout: card.cardLayout)
    }
}
