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
    override func hitTest(_ point: NSPoint) -> NSView? {
        guard !document.springs.isEmpty else { return super.hitTest(point) }
        let here = convert(point, from: superview)
        guard (bounds.minY..<bounds.maxY).contains(here.y) else { return nil }
        let framed = super.hitTest(point)
        if framed is NSScroller { return framed }
        let inWindow = convert(here, to: nil)
        let onView = ([heading] + document.hostedViews)
            .contains { document.draws($0.layer, at: inWindow) }
        guard onView else { return card(drawnAt: inWindow) ?? document }
        if let framed,
            sequence(first: framed, next: \.superview)
                .contains(where: { $0 is MacAlbumTile })
        {
            return document
        }
        return framed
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
