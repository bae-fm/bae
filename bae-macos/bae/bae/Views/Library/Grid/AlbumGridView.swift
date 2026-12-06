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

    func makeNSView(context: Context) -> AlbumGridNSView {
        AlbumGridNSView(viewport: viewport, clock: clock)
    }

    func updateNSView(_ view: AlbumGridNSView, context: Context) {
        #if DEBUG
            context.environment.motionRecorder?.did(.gridInput)
        #endif
        view.scrollView.onEscape = input.onEscape
        view.document.recorder = context.environment.motionRecorder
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
    /// The heading, which the pass places by its frame and draws at the
    /// collapse it places it at.
    private let heading = NSHostingView(rootView: AnyView(EmptyView()))
    /// The heading at its full size and collapsed, which measure its two
    /// heights.
    private let openHeading = NSHostingView<AnyView>.intrinsic()
    private let collapsedHeading = NSHostingView<AnyView>.intrinsic()
    /// The heading the grid's last input gives, once it has one.
    private var source: AlbumGridHeadingSource?

    init(viewport: AlbumGridViewport, clock: MotionClock) {
        document = AlbumGridDocumentView(clock: clock)
        super.init(frame: .zero)
        heading.sizingOptions = []
        heading.safeAreaRegions = []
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

    /// Takes what the grid draws next, and measures the heading it gives;
    /// the next layout pass draws them.
    func take(_ input: AlbumGridInput, hosted: HostedEnvironment) {
        openHeading.rootView = measured(input.heading(0), hosted: hosted)
        collapsedHeading.rootView = measured(input.heading(1), hosted: hosted)
        source = AlbumGridHeadingSource(
            content: input.heading,
            hosted: hosted,
            openHeight: openHeading.fittingSize.height,
            collapsedHeight: collapsedHeading.fittingSize.height
        )
        document.take(input, hosted: hosted)
    }

    /// `content`, drawn to be measured and never shown: it reports nothing
    /// to a test's recording, which reads the heading the grid shows.
    private func measured(_ content: AnyView, hosted: HostedEnvironment)
        -> AnyView
    {
        hosted.install(on: AnyView(content.environment(\.motionRecorder, nil)))
    }

    override func layout() {
        super.layout()
        guard let source, let input = document.input else { return }
        let area = AlbumGridArea(
            height: bounds.height,
            openHeading: source.openHeight,
            collapsedHeading: source.collapsedHeight,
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
            paneShown: rest?.sidePaneShown ?? false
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
        if var source, source.drawnCollapse != collapse {
            source.drawnCollapse = collapse
            self.source = source
            heading.rootView = source.hosted.install(
                on: AnyView(
                    source.content(collapse)
                        .frame(
                            maxWidth: .infinity,
                            maxHeight: .infinity,
                            alignment: .top
                        )
                )
            )
        }
        let height = area.headingHeight(collapse: collapse)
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

/// The heading the grid's input gives: what draws it at a collapse, the
/// environment it draws in, and its heights, measured from it.
private struct AlbumGridHeadingSource {
    let content: (CGFloat) -> AnyView
    let hosted: HostedEnvironment
    /// The heading's height at its full size.
    let openHeight: CGFloat
    /// The heading's height once it has collapsed.
    let collapsedHeight: CGFloat
    /// The collapse the heading view draws this content at, nil until it
    /// has drawn it.
    var drawnCollapse: CGFloat?
}
