import AppKit

/// A picture of a row that moves or fades with no view of the table's own: it
/// takes no pointer and no focus, and accessibility doesn't see it.
final class QueueRowPicture: NSView {
    /// The id of the entry of the row it shows, nil for other rows and unread
    /// ones.
    let entryId: String?
    private let image: NSImage

    init(of image: NSImage, frame: NSRect, entryId: String?) {
        self.image = image
        self.entryId = entryId
        super.init(frame: frame)
        wantsLayer = true
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override var wantsUpdateLayer: Bool { true }

    override func updateLayer() {
        layer?.contents = image
    }

    override func hitTest(_: NSPoint) -> NSView? { nil }

    override func isAccessibilityElement() -> Bool { false }
}
