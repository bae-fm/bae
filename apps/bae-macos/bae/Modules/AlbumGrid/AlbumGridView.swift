import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let albumGridViewLogger = Logger.bae("AlbumGridView")

#if DEBUG
    extension EnvironmentValues {
        /// Whether the album grid moves its changes on springs. A host that
        /// holds its views still, such as a test's or a shot's, turns this
        /// off. A transaction that turns animations off does not: SwiftUI
        /// also runs one as it inserts the grid.
        @Entry
        public var albumGridAnimates = true
    }
#endif

/// The album grid's view, with the library's heading above the grid: an
/// AppKit view the grid owns, so that a change of the rows, the scroll offset
/// that goes with it and the heading's collapse reach the screen in one
/// layout pass.
struct AlbumGridView: NSViewRepresentable {
    let viewport: AlbumGridViewport
    /// The window's side pane motion, nil outside the main window.
    let sidePane: SidePaneMotion?
    /// What the library's heading above the grid shows, nil for a grid with
    /// no heading.
    let heading: MacLibraryHeadingContent?
    /// The Esc key, which returns whether it did anything.
    let onEscape: () -> Bool
    /// Reads what the grid draws, which the grid's layout pass does.
    let input: () -> AlbumGridInput
    @Environment(BugReports.self)
    private var bugReports

    func makeNSView(context: Context) -> AlbumGridNSView {
        AlbumGridNSView(viewport: viewport, sidePane: sidePane)
    }

    func updateNSView(_ view: AlbumGridNSView, context: Context) {
        view.scrollView.onEscape = onEscape
        view.document.recorder = context.environment.motionRecorder
        view.document.bugReporter = bugReports
        view.document.cardColors = AlbumCardColors(in: context.environment)
        view.document.locale = context.environment.locale
        #if DEBUG
            view.heading.recorder = context.environment.motionRecorder
        #endif
        view.follow(
            heading: heading,
            input: input,
            hosted: context.environment.hostedEnvironment
        )
    }

    static func dismantleNSView(_ view: AlbumGridNSView, coordinator: ()) {
        MainActor.assumeIsolated { view.document.dismantle() }
    }

    /// The grid fills the area it is offered. Without this, SwiftUI measures
    /// the AppKit view through AppKit's sizing, and each `needsLayout` the
    /// grid sets for its own pass asks the window's root for its size again.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: AlbumGridNSView,
        context: Context
    ) -> CGSize? {
        proposal.replacingUnspecifiedDimensions()
    }
}

/// The grid's area: the library's heading at its top and the grid's scroll
/// view under it. Its layout pass is the grid's pass
/// (`AlbumGridDocumentView.pass`), which places the heading and the scroll
/// view under it with the slots and the scroll offset. The pass works out the
/// columns from the view's own width, as a window resize and the side pane
/// leave it, so that no change of the width reaches SwiftUI.
final class AlbumGridNSView: NSView {
    override var isFlipped: Bool { true }

    let scrollView = AlbumGridNSScrollView()
    let document: AlbumGridDocumentView
    /// The window's side pane motion, nil outside the main window.
    private let sidePane: SidePaneMotion?
    /// The heading, which the pass places by its frame and lays out at the
    /// collapse it places it at.
    let heading = MacLibraryHeading()
    /// Whether the grid's layout pass runs. AppKit drops a `needsLayout`
    /// that a view sets while it lays out, and the pass sets what asks for
    /// the next one, such as the frame of a row in an album's detail that
    /// the pass lays out.
    private var passState = PassState.idle
    /// How many passes in a row one layout runs before it gives up: a grid
    /// whose every pass asks for another never comes to rest.
    private static let passesPerLayout = 8

    private enum PassState: Equatable {
        case idle
        /// A pass runs; `again` is whether something asked for another
        /// once it ends.
        case running(again: Bool)
    }

    init(viewport: AlbumGridViewport, sidePane: SidePaneMotion?) {
        self.sidePane = sidePane
        document = AlbumGridDocumentView(sidePane: sidePane)
        super.init(frame: .zero)
        heading.onResize = { [weak self] in self?.requestPass() }
        document.viewport = viewport
        document.gridView = self
        document.autoresizingMask = [.width]
        scrollView.documentView = document
        // The scroll view reaches up over the heading's last points: it stands
        // in front, so that the open card's ring shows there.
        addSubview(heading)
        addSubview(scrollView)
        scrollView.attach(viewport) { [weak self] in
            self?.requestPass()
        }
        // The columns leave room for a scroller that stands beside them.
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(scrollerStyleChanged),
            name: NSScroller.preferredScrollerStyleDidChangeNotification,
            object: nil
        )
    }

    /// The layers a change of the grid's own moves with the cards: the
    /// heading's, and the scroll view's and its clip view's, whose top edge
    /// the cards pass under.
    var edgeLayers: [CALayer] {
        (heading.motionLayers + [
            scrollView.layer, scrollView.contentView.layer,
        ])
        .compactMap(\.self)
    }

    @objc
    private func scrollerStyleChanged() {
        requestPass()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        countX(from: document.direction)
        requestPass()
    }

    /// The grid in a window moves with the side pane on the compositor, so
    /// the window sets the content's width once, for where the pane ends.
    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard let sidePane else { return }
        if window != nil {
            sidePane.registerCompositorView(self)
        }
        else {
            sidePane.unregisterCompositorView(self)
        }
    }

    /// A drag of the window's edge has ended: the pass gives the tiles the
    /// side their covers decode at.
    override func viewDidEndLiveResize() {
        super.viewDidEndLiveResize()
        requestPass()
    }

    /// The window, or its screen, changed: the heading's height rounds to
    /// the new pixels.
    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        requestPass()
    }

    /// Takes the heading, how to read what the grid draws, and the
    /// environment both are drawn in; the next layout pass draws them.
    func follow(
        heading content: MacLibraryHeadingContent?,
        input: @escaping () -> AlbumGridInput,
        hosted: HostedEnvironment
    ) {
        heading.show(content, hosted: hosted)
        document.follow(input, hosted: hosted)
        countX(from: document.direction)
        // A scroller that takes space stands at the side where a row ends.
        let direction: NSUserInterfaceLayoutDirection =
            document.direction == .rightToLeft ? .rightToLeft : .leftToRight
        if scrollView.userInterfaceLayoutDirection != direction {
            scrollView.userInterfaceLayoutDirection = direction
            scrollView.tile()
        }
    }

    /// Asks for the grid's layout pass: the next one, or another once the
    /// one that runs ends.
    func requestPass() {
        switch passState {
        case .idle: needsLayout = true
        case .running: passState = .running(again: true)
        }
    }

    override func layout() {
        super.layout()
        defer { passState = .idle }
        for _ in 0..<Self.passesPerLayout {
            passState = .running(again: false)
            pass()
            if passState == .running(again: false) { return }
        }
        albumGridViewLogger.reportBug(
            operation: "lay the album grid out",
            detail: AppBug(
                "each layout pass of the limit asked for another, and the grid stopped at the last",
                localDetail: "\(Self.passesPerLayout) passes in a row"
            ),
            to: document.bugReporter
        )
    }

    /// Lays the heading, the scroll view and the slots out for the input the
    /// grid took last, once it has read it again where it has changed. A grid
    /// whose rows are of a list it no longer draws lays nothing out.
    private func pass() {
        document.readInput()
        guard let input = document.input, !document.lacksDrawnRows else {
            return
        }
        let area = BridgeAlbumGridArea(
            height: bounds.height,
            openHeading: heading.height(collapse: 0),
            collapsedHeading: heading.height(collapse: 1),
            collapseTrack: HeaderCollapse.trackDistance,
            scale: window.map { Double($0.backingScaleFactor) }
        )
        // The window gives the grid the width it has once the side pane comes
        // to rest, so the cards take their columns as the pane starts to
        // move.
        let metrics = bridgeAlbumGridColumns(
            width: bounds.width - AlbumGridNSScrollView.scrollerWidth,
            fullWidth: input.fullWidth
        )
        document.viewport?
            .onScreen(
                AlbumGridScreen(
                    height: bounds.height,
                    rowHeight: metrics.rowHeight,
                    columns: Int(metrics.columns)
                )
            )
        document.pass(
            input,
            area: area,
            metrics: metrics,
            edges: edgeLayers
        ) { place, height in
            placeHeading(place, height: height, in: area)
        }
    }

    /// Places the heading collapsed and inset as `place` says, `height` high,
    /// at its full height when there are no rows to settle it, and the scroll
    /// view under it.
    private func placeHeading(
        _ place: AlbumGridHeadingPlace,
        height: CGFloat?,
        in area: BridgeAlbumGridArea
    ) {
        let height =
            height
            ?? CGFloat(area.openHeading)
            .inWholePixels(at: window?.backingScaleFactor)
        heading.collapse = place.collapse
        heading.frame = document.direction.placed(
            CGRect(
                x: place.inset,
                y: 0,
                width: max(0, bounds.width - 2 * place.inset),
                height: height
            ),
            inWidth: 0
        )
        heading.layoutSubtreeIfNeeded()
        let top = height - albumGridRingReach
        let frame = document.direction.placed(
            CGRect(
                x: 0,
                y: top,
                width: bounds.width,
                height: max(0, bounds.height - top)
            ),
            inWidth: 0
        )
        if scrollView.frame != frame {
            scrollView.frame = frame
            scrollView.tile()
        }
    }
}
