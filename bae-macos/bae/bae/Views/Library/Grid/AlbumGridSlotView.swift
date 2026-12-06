import AppKit
import SwiftUI

/// One slot of the grid: the SwiftUI view of a card, a heading or the detail,
/// which the grid's document places by its frame. A card lays out at its
/// slot's size. A heading and the detail lay out across the row the grid's
/// rows give them, which an animated change moves the slot toward: they keep
/// that width while the slot's frame moves, and the detail shows only what
/// its frame covers.
final class AlbumGridSlotView: NSView {
    private let hosting: NSHostingView<AnyView>

    /// The width the slot's view lays out at, when it is not the slot's own:
    /// the width of a heading's or the detail's row.
    var contentWidth: CGFloat? {
        didSet {
            if contentWidth != oldValue { placeHosting() }
        }
    }

    /// Whether the slot shows only what its frame covers: the detail, whose
    /// row opens and closes on its spring.
    var clipsContent = false

    /// The height the slot's view lays out at.
    var contentHeight: CGFloat { hosting.frame.height }

    var rootView: AnyView {
        get { hosting.rootView }
        set { hosting.rootView = newValue }
    }

    init(root: AnyView) {
        hosting = NSHostingView(rootView: root)
        super.init(frame: .zero)
        hosting.sizingOptions = []
        hosting.safeAreaRegions = []
        wantsLayer = true
        addSubview(hosting)
    }

    /// A card draws outside its frame: its cover's shadow reaches below the
    /// card, and the open card's ring stands outside its cover. The card's
    /// own SwiftUI clip bounds what it shows.
    override var clipsToBounds: Bool {
        get { clipsContent }
        set {}
    }

    override var isFlipped: Bool { true }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        placeHosting()
    }

    /// Lays the slot's view out at the slot's height and its content width,
    /// in the same pass as the slot's frame.
    private func placeHosting() {
        hosting.frame = CGRect(
            x: 0,
            y: 0,
            width: contentWidth ?? bounds.width,
            height: bounds.height
        )
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }
}
