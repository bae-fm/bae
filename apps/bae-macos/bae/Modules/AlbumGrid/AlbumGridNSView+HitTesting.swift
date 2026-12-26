import AppKit

extension AlbumGridNSView {
    /// While a motion runs, each of the grid's views has the frame the motion
    /// ends at, and the screen draws it on the way there, so a press goes to
    /// what is drawn under the pointer. The window also asks for points beside
    /// the grid's frame, where the side pane's toggle still draws a card.
    ///
    /// The heading, the pinned strip, the artists' headings and the details
    /// take presses by their frames, so a press on one of them gets AppKit's
    /// answer, unless that is a card: the card is under what is drawn. So the
    /// detail that opens where another still closes takes the press.
    ///
    /// A card's ⋯ button is SwiftUI, which places a press by frames too. It
    /// takes a press where it is drawn and its frame is. The grid's own view
    /// takes a press on a button drawn away from its frame.
    override func hitTest(_ point: NSPoint) -> NSView? {
        guard !document.springs.isEmpty else { return super.hitTest(point) }
        let here = convert(point, from: superview)
        guard (bounds.minY..<bounds.maxY).contains(here.y) else { return nil }
        let framed = super.hitTest(point)
        if framed is NSScroller { return framed }
        let inWindow = convert(here, to: nil)
        let onView = ([heading] + document.hostedViews)
            .contains { document.draws($0.layer, at: inWindow) }
        guard onView else {
            guard let card = card(drawnAt: inWindow) else { return document }
            guard let button = card.optionsButton, button.superview === card,
                document.draws(button.layer, at: inWindow)
            else { return card }
            return framed?.isDescendant(of: button) == true ? framed : self
        }
        if let framed,
            sequence(first: framed, next: \.superview)
                .contains(where: { $0 is MacAlbumTile })
        {
            return document
        }
        return framed
    }

    /// A press that the grid's own view takes while a motion runs does
    /// nothing.
    override func mouseDown(with event: NSEvent) {
        guard document.springs.isEmpty else { return }
        super.mouseDown(with: event)
    }

    /// The card drawn topmost at `point`, in the window's coordinates.
    private func card(drawnAt point: NSPoint) -> MacAlbumTile? {
        // The scroll view's clip view masks the cards, and a motion draws it
        // away from its frame too.
        guard document.draws(scrollView.contentView.layer, at: point) else {
            return nil
        }
        return document.subviews.reversed().lazy
            .compactMap { $0 as? MacAlbumTile }
            .first { document.draws($0.layer, at: point) }
    }
}
