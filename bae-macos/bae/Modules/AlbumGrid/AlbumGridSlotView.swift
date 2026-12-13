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
        case detail(NSHostingController<AnyView>)

        var view: NSView {
            switch self {
            case .heading(let view): view
            case .detail(let controller): controller.view
            }
        }
    }

    private let host: Host

    /// Whether a click that makes the window active also reaches the slot:
    /// the artist headings'.
    var takesFirstClick: Bool {
        get {
            if case .heading(let hosting) = host {
                return hosting.takesFirstClick
            }
            return false
        }
        set {
            if case .heading(let hosting) = host {
                hosting.takesFirstClick = newValue
            }
        }
    }

    /// The width the slot's view lays out at, when it is not the slot's own:
    /// the width of a heading's or the detail's row.
    var contentWidth: CGFloat? {
        didSet {
            if contentWidth != oldValue { placeHosting() }
        }
    }

    /// Set for the detail's slot, which shows only what its frame covers, in
    /// the shape of the panel's frame; nil for every other slot.
    var reveal: AlbumGridDetailReveal? {
        didSet {
            guard reveal != oldValue else { return }
            shapeLayer()
            placeHosting()
        }
    }

    /// Set for the pinned strip, which stands over the cards and headings.
    var pinsHeading = false

    /// The height the slot's view lays out at now.
    var contentHeight: CGFloat { host.view.frame.height }

    /// What `rootView` was last built to show, and the environment it was
    /// given; nil for a view whose root its grid sets on its own, as the
    /// pinned strip's.
    var drawn: (shows: AlbumGridSlotContent.Shows, hosted: HostedEnvironment?)?

    var rootView: AnyView {
        get {
            switch host {
            case .heading(let view): view.rootView
            case .detail(let controller): controller.rootView
            }
        }
        set {
            switch host {
            case .heading(let view): view.rootView = newValue
            case .detail(let controller): controller.rootView = newValue
            }
        }
    }

    init(root: AnyView, isDetail: Bool = false) {
        if isDetail {
            let controller = NSHostingController(rootView: root)
            controller.sizingOptions = []
            controller.safeAreaRegions = []
            host = .detail(controller)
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
    }

    /// Measures the detail at its row's width before the grid places it.
    func detailHeight(at width: CGFloat) -> CGFloat {
        guard case .detail(let controller) = host else {
            preconditionFailure("Only a detail needs a measured height")
        }
        return controller.sizeThatFits(in: CGSize(width: width, height: 0))
            .height
    }

    /// Gives the slot's layer the shape, fill and border of the panel's
    /// frame, and the plain layer of a card, heading or filler without one.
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

    /// Runs when the panel starts or stops reporting its frame, which no
    /// layout pass of the grid follows.
    var onPanelFrame: (() -> Void)?

    /// `root` with a report of the panel's frame to this slot.
    func reportingFrame(of root: AnyView) -> some View {
        root.onPreferenceChange(MacAlbumPanelFrameKey.self) {
            [weak self] frame in
            self?.reveal?.frame = frame
            self?.onPanelFrame?()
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
        host.view.frame = CGRect(
            x: 0,
            y: 0,
            width: contentWidth ?? bounds.width,
            height: reveal?.fullHeight ?? bounds.height
        )
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }
}
