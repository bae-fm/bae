import AppKit
import BaeKit
import OSLog

/// How far the pointer moves with the button down before a press of a card
/// becomes a drag of it.
private let dragThreshold: CGFloat = 3

private let logger = Logger.bae("MacAlbumTile")

extension MacAlbumTile: NSDraggingSource {
    /// A click on a card in a window in the background acts on the card, as
    /// one in the front window does.
    override func acceptsFirstMouse(for _: NSEvent?) -> Bool { true }

    override func mouseDown(with event: NSEvent) {
        press = Press(
            at: event.locationInWindow,
            onRetryFace: face == .failed
                && drawsCover(at: event.locationInWindow)
        )
        dragging = false
    }

    override func mouseDragged(with event: NSEvent) {
        guard let press, !dragging else { return }
        let moved = hypot(
            event.locationInWindow.x - press.at.x,
            event.locationInWindow.y - press.at.y
        )
        guard moved > dragThreshold else { return }
        dragging = true
        let item = NSDraggingItem(
            pasteboardWriter: actions.payload() as NSString
        )
        item.setDraggingFrame(bounds, contents: picture())
        beginDraggingSession(with: [item], event: event, source: self)
    }

    /// A press that ends with no drag is a click: on the retry face of a
    /// cover that failed to load, it loads the cover again, and anywhere
    /// else on the card it goes to the grid with its modifier keys. The
    /// card can be on its way somewhere else, so the release is not held to
    /// the tile's frame: a pointer that left the press drags.
    override func mouseUp(with event: NSEvent) {
        defer {
            press = nil
            dragging = false
        }
        guard let press, !dragging else { return }
        if press.onRetryFace {
            retryCover()
            return
        }
        actions.tap(event.modifierFlags)
    }

    /// Whether the screen draws the tile's cover at `point`, in the window's
    /// coordinates.
    private func drawsCover(at point: NSPoint) -> Bool {
        guard let grid = superview as? AlbumGridDocumentView else {
            logger.reportBug(
                operation: "press an album's card",
                detail: "the card is in no album grid",
                to: nil
            )
            return false
        }
        return grid.draws(cover, at: point)
    }

    override func menu(for _: NSEvent) -> NSMenu? {
        actions.menu().contextMenu()
    }

    func draggingSession(
        _: NSDraggingSession,
        sourceOperationMaskFor _: NSDraggingContext
    ) -> NSDragOperation {
        .copy
    }

    /// A picture of the card's layers at the card's size, which a drag
    /// shows under the pointer.
    private func picture() -> NSImage {
        // The tile's layers stand in its flipped geometry, which a flipped
        // picture draws upright. The picture leaves out the options button.
        let parts = [tint, ringBacking, coverShadow, cover, ring, text]
        return NSImage(size: bounds.size, flipped: true) { _ in
            guard let context = NSGraphicsContext.current?.cgContext else {
                return false
            }
            for part in parts where !part.isHidden {
                context.saveGState()
                context.translateBy(x: part.frame.minX, y: part.frame.minY)
                part.render(in: context)
                context.restoreGState()
            }
            return true
        }
    }
}
