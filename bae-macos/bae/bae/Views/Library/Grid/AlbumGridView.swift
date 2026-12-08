import AppKit
import BaeKit
import SwiftUI

/// The album grid's view, with the library's heading above the grid: an
/// AppKit view the grid owns, so that a change of the rows, the scroll offset
/// that goes with it and the heading's collapse reach the screen in one
/// layout pass.
struct AlbumGridView: NSViewRepresentable {
    let viewport: AlbumGridViewport
    /// The window's clock, which drives the grid's motions.
    let clock: MotionClock
    let input: AlbumGridInput
    @Environment(BugReports.self)
    private var bugReports

    func makeNSView(context: Context) -> AlbumGridNSView {
        AlbumGridNSView(viewport: viewport, clock: clock)
    }

    func updateNSView(_ view: AlbumGridNSView, context: Context) {
        #if DEBUG
            context.environment.motionRecorder?.did(.gridInput)
        #endif
        view.scrollView.onEscape = input.onEscape
        view.document.recorder = context.environment.motionRecorder
        view.document.bugReporter = bugReports
        view.document.cardColors = AlbumCardColors(in: context.environment)
        #if DEBUG
            view.heading.recorder = context.environment.motionRecorder
        #endif
        view.take(input, hosted: context.environment.hostedEnvironment)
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
    /// The heading, which the pass places by its frame and lays out at the
    /// collapse it places it at.
    let heading = LibraryHeadingNSView()

    init(viewport: AlbumGridViewport, clock: MotionClock) {
        document = AlbumGridDocumentView(clock: clock)
        super.init(frame: .zero)
        heading.onResize = { [weak self] in self?.needsLayout = true }
        document.viewport = viewport
        document.gridView = self
        document.autoresizingMask = [.width]
        scrollView.documentView = document
        // The scroll view reaches up over the heading's last points: it stands
        // in front, so that the open card's ring shows there.
        addSubview(heading)
        addSubview(scrollView)
        scrollView.attach(viewport) { [weak self] in
            self?.needsLayout = true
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
        needsLayout = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        needsLayout = true
    }

    /// The window, or its screen, changed: the heading's height rounds to
    /// the new pixels.
    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        needsLayout = true
    }

    /// Takes what the grid draws next, with the heading it gives; the next
    /// layout pass draws them.
    func take(_ input: AlbumGridInput, hosted: HostedEnvironment) {
        heading.show(input.heading, hosted: hosted)
        document.take(input, hosted: hosted)
    }

    override func layout() {
        super.layout()
        guard let input = document.input else { return }
        let area = AlbumGridArea(
            height: bounds.height,
            openHeading: heading.height(collapse: 0),
            collapsedHeading: heading.height(collapse: 1),
            scale: window?.backingScaleFactor
        )
        // The columns of the width the grid has once the side pane comes to
        // rest, which the pane's motion moves the cards to as soon as it
        // starts; outside the main window the grid stands at rest.
        let rest = document.clock.contentRest
        let metrics = AlbumGridMetrics(
            width: bounds.width - (rest?.narrowing ?? 0)
                - AlbumGridNSScrollView.scrollerWidth,
            fullWidth: input.fullWidth
        )
        document.viewport?
            .fit(
                AlbumGridScreen(
                    height: bounds.height,
                    rowHeight: metrics.rowHeight,
                    columns: metrics.columnCount
                )
            )
        document.pass(
            area: area,
            metrics: metrics,
            paneShown: rest?.sidePaneShown ?? false,
            edges: edgeLayers
        ) { collapse, inset in
            placeHeading(collapse: collapse, inset: inset, in: area)
        }
    }

    /// Places the heading collapsed by `collapse`, `inset` points in from
    /// each side, and the scroll view under it.
    private func placeHeading(
        collapse: CGFloat,
        inset: CGFloat,
        in area: AlbumGridArea
    ) {
        let height = area.headingHeight(collapse: collapse)
        heading.collapse = collapse
        heading.frame = CGRect(
            x: inset,
            y: 0,
            width: max(0, bounds.width - 2 * inset),
            height: height
        )
        heading.layoutSubtreeIfNeeded()
        let top = height - albumGridRingReach
        let frame = CGRect(
            x: 0,
            y: top,
            width: bounds.width,
            height: max(0, bounds.height - top)
        )
        if scrollView.frame != frame {
            scrollView.frame = frame
            scrollView.tile()
        }
    }
}
