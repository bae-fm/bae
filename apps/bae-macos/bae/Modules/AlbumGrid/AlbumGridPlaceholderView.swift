import AppKit
import BaeKit

/// What the grid shows at a place whose album the list has not read: a still
/// square in the missing-art colour where a card's cover stands, the tile a
/// card shows while its cover loads. It takes no pointer, so a click there
/// reaches the document.
final class AlbumGridPlaceholderView: NSView {
    override var isFlipped: Bool { true }

    let cover: CALayer = StillLayer.make()
    var colors: AlbumCardColors? {
        didSet { cover.backgroundColor = colors?.missingArt }
    }

    init() {
        super.init(frame: .zero)
        wantsLayer = true
        layerContentsRedrawPolicy = .never
        guard let layer else {
            preconditionFailure("a placeholder's view has no layer")
        }
        cover.cornerRadius = ThemeRadius.cover
        layer.addSublayer(cover)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        // The cover's frame is the same whatever lines a card shows under it.
        cover.frame =
            AlbumCardLayout(width: newSize.width, showsArtistLine: false).cover
    }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }
}
