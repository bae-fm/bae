import AppKit
import BaeKit
import SwiftUI

/// The colours of the detail's panel as its view draws them in its
/// environment: the fill and the border, which the slot's layer draws at the
/// slot's frame.
struct PanelFramePaint: Equatable {
    let fill: CGColor
    let border: CGColor
}

struct PanelFramePaintKey: PreferenceKey {
    static let defaultValue: PanelFramePaint? = nil

    static func reduce(
        value: inout PanelFramePaint?,
        nextValue: () -> PanelFramePaint?
    ) {
        value = nextValue() ?? value
    }
}

/// One slot of the grid: the SwiftUI view of a card, a heading or the detail,
/// which the grid's document places by its frame. A card lays out at its
/// slot's size. A heading and the detail lay out across the row the grid's
/// rows give them, which an animated change moves the slot toward: they keep
/// that width while the slot's frame moves. The detail lays out once at the
/// height its rows end it at, and its slot reveals it: the slot's layer is
/// the panel's rounded rectangle with its fill and border, at the slot's
/// frame on every frame, which clips what it reveals.
final class AlbumGridSlotView: NSView {
    private let hosting: NSHostingView<AnyView>

    /// The width the slot's view lays out at, when it is not the slot's own:
    /// the width of a heading's or the detail's row.
    var contentWidth: CGFloat? {
        didSet {
            if contentWidth != oldValue { placeHosting() }
        }
    }

    /// The height the slot's view lays out at, when it is not the slot's own:
    /// the height the detail's row ends at, however far its slot has come.
    var fullHeight: CGFloat? {
        didSet {
            if fullHeight != oldValue { placeHosting() }
        }
    }

    /// Whether the slot shows only what its frame covers, in the shape of
    /// the detail's panel: the detail, whose row opens and closes on its
    /// spring.
    var clipsContent = false {
        didSet { shapeLayer() }
    }

    /// The height the slot's view lays out at now.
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

    /// Gives the slot's layer the panel's shape, fill and border when the
    /// slot clips, and the plain layer of a card, heading or filler when it
    /// does not.
    private func shapeLayer() {
        guard let layer else { return }
        layer.masksToBounds = clipsContent
        layer.cornerRadius = clipsContent ? ThemeRadius.panel : 0
        layer.borderWidth = clipsContent ? 1 : 0
        paintLayer()
    }

    /// The colours the detail's view reports, which fill and outline the
    /// slot's layer.
    var paint: PanelFramePaint? {
        didSet { paintLayer() }
    }

    private func paintLayer() {
        let paint = clipsContent ? paint : nil
        layer?.backgroundColor = paint?.fill
        layer?.borderColor = paint?.border
    }

    /// `root` with a report of the panel's colours to this slot.
    func reportingPaint(of root: AnyView) -> some View {
        root.onPreferenceChange(PanelFramePaintKey.self) {
            [weak self] paint in
            self?.paint = paint
        }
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

    /// Lays the slot's view out at its content height and width, in the same
    /// pass as the slot's frame: the slot's own height, unless the slot
    /// reveals a view that lays out at its full height.
    private func placeHosting() {
        hosting.frame = CGRect(
            x: 0,
            y: 0,
            width: contentWidth ?? bounds.width,
            height: fullHeight ?? bounds.height
        )
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }
}
