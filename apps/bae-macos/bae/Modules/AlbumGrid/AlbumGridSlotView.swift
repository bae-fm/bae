import AppKit
import BaeKitViews
import SwiftUI

/// What the detail's slot reveals its panel with.
struct AlbumGridDetailReveal: Equatable {
    /// The height the detail's view lays out at: the height its row ends at,
    /// however far its slot has come.
    var fullHeight: CGFloat
    /// The panel's frame, once the panel shows and reports it.
    var frame: MacAlbumPanelFrame?
}

/// One slot of the grid: the SwiftUI view of a card, a heading or the detail,
/// which the grid's document places by its frame. A card lays out at its
/// slot's size. A heading and the detail lay out across the row the grid's
/// rows give them, which an animated change moves the slot toward: they keep
/// that width while the slot's frame moves. The detail lays out once at the
/// height its rows end it at, and its slot reveals it: the slot's layer draws
/// the panel's frame at the slot's frame on every frame, and clips to it.
final class AlbumGridSlotView: NSView {
    /// The slot's SwiftUI view, which takes a click on an inactive window as
    /// a click on the view, as a card does, when the slot is one the person
    /// opens an artist with.
    private final class Hosting: NSHostingView<AnyView> {
        var takesFirstClick = false

        override func acceptsFirstMouse(for event: NSEvent?) -> Bool {
            takesFirstClick || super.acceptsFirstMouse(for: event)
        }
    }

    @MainActor
    private enum Host {
        case heading(Hosting)
        case detail(DetailHost)

        var view: NSView {
            switch self {
            case .heading(let view): view
            case .detail(let detail): detail.controller.view
            }
        }
    }

    @MainActor
    final class DetailHost {
        let controller: NSHostingController<AnyView>
        var reveal = AlbumGridDetailReveal(fullHeight: 0)
        /// Whether the detail is closing, which turns its controls off.
        let departure = Departure()
        let onPanelFrame: () -> Void

        init(root: AnyView, onPanelFrame: @escaping () -> Void) {
            controller = NSHostingController(rootView: root)
            controller.sizingOptions = []
            controller.safeAreaRegions = []
            self.onPanelFrame = onPanelFrame
        }

        /// Measures the content at the width of its grid row.
        func height(at width: CGFloat) -> CGFloat {
            controller.sizeThatFits(in: CGSize(width: width, height: 0)).height
        }
    }

    private let host: Host

    var detailHost: DetailHost? {
        if case .detail(let detail) = host { return detail }
        return nil
    }

    /// Lets an artist heading take the click that activates the window.
    func takeFirstClick() {
        if case .heading(let hosting) = host { hosting.takesFirstClick = true }
    }

    /// The direction the grid reads in, whose leading edge the slot's view
    /// keeps at the slot's.
    var layoutDirection = LayoutDirection.leftToRight {
        didSet {
            if layoutDirection != oldValue { placeHosting() }
        }
    }

    /// The layers a motion moves with the slot: the slot's own, and from
    /// right to left its view's too, whose x changes with the slot's width.
    var motionLayers: [CALayer] {
        let layers =
            layoutDirection == .rightToLeft
            ? [layer, host.view.layer] : [layer]
        return layers.compactMap(\.self)
    }

    /// The width the slot's view lays out at, when it is not the slot's own:
    /// the width of a heading's or the detail's row.
    var contentWidth: CGFloat? {
        didSet {
            if contentWidth != oldValue { placeHosting() }
        }
    }

    /// The frame and height the detail's slot uses to reveal its content.
    var reveal: AlbumGridDetailReveal? { detailHost?.reveal }

    func setDetailHeight(_ height: CGFloat) {
        guard let detailHost, detailHost.reveal.fullHeight != height else {
            return
        }
        detailHost.reveal.fullHeight = height
        placeHosting()
    }

    /// Set for the pinned strip, which stands over the cards and headings.
    var pinsHeading = false

    /// The height the slot's view lays out at now.
    var contentHeight: CGFloat { host.view.frame.height }

    /// What `rootView` was last built to show, and the environment it was
    /// given; nil before the grid gives the view its first root.
    var drawn: DrawnContent?

    struct DrawnContent {
        var cell: AlbumGridCell
        let shows: AlbumGridSlotContent.Shows
        let hosted: HostedEnvironment?
        var inputNumber: Int
    }

    func setRoot(_ root: AnyView) {
        switch host {
        case .heading(let view): view.rootView = root
        case .detail(let detail): detail.controller.rootView = root
        }
    }

    init(root: AnyView, onPanelFrame: (() -> Void)? = nil) {
        if let onPanelFrame {
            host = .detail(DetailHost(root: root, onPanelFrame: onPanelFrame))
        }
        else {
            let view = Hosting(rootView: root)
            view.sizingOptions = []
            view.safeAreaRegions = []
            host = .heading(view)
        }
        super.init(frame: .zero)
        wantsLayer = true
        addSubview(host.view)
        if detailHost != nil { shapeLayer() }
    }

    /// Gives the slot's layer the shape, fill and border of the panel's
    /// frame, and the plain layer of a card or heading without one.
    private func shapeLayer() {
        guard let layer else {
            preconditionFailure("a slot's view has no layer")
        }
        layer.masksToBounds = reveal != nil
        layer.cornerRadius = reveal?.frame?.cornerRadius ?? 0
        layer.borderWidth = reveal?.frame?.borderWidth ?? 0
        layer.borderColor = reveal?.frame?.border
        layer.backgroundColor = reveal?.frame?.fill
    }

    /// Reports a change of the panel's frame to the slot and its shadow.
    func reportingFrame(of root: AnyView) -> some View {
        root.onPreferenceChange(MacAlbumPanelFrameKey.self) {
            [weak self] frame in
            guard let self, let detailHost = self.detailHost else { return }
            if frame != detailHost.reveal.frame {
                detailHost.reveal.frame = frame
                self.shapeLayer()
            }
            detailHost.onPanelFrame()
        }
    }

    /// A card draws outside its frame: its cover's shadow reaches below the
    /// card, and the open card's ring stands outside its cover. The card's
    /// own SwiftUI clip bounds what it shows.
    override var clipsToBounds: Bool {
        get { reveal != nil }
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
        let view = host.view
        let frame = layoutDirection.placed(
            CGRect(
                x: 0,
                y: 0,
                width: contentWidth ?? bounds.width,
                height: reveal?.fullHeight ?? bounds.height
            ),
            inWidth: bounds.width
        )
        if view.frame != frame { view.frame = frame }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }
}
