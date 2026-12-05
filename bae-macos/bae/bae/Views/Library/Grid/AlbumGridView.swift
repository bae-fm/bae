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
        view.scrollView.onEscape = input.onEscape
        view.document.recorder = context.environment.motionRecorder
        view.take(input, hosted: context.environment.hostedEnvironment)
    }
}

/// The grid's area: the library's heading at its top and the grid's scroll
/// view under it. Its layout pass is the grid's pass
/// (`AlbumGridDocumentView.pass`), which places the heading and the scroll
/// view under it with the slots and the scroll offset.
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
    /// The heading's heights, once the grid has its input.
    private var headingHeights: (open: CGFloat, collapsed: CGFloat)?
    /// The heading the grid's input gives, and what it draws with.
    private var headingContent: ((CGFloat) -> AnyView)?
    private var hosted: HostedEnvironment?
    /// The collapse the heading draws, nil once a new input asks it to draw
    /// again.
    private var drawnCollapse: CGFloat?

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
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        needsLayout = true
    }

    /// Takes what the grid draws next, and measures the heading it gives;
    /// the next layout pass draws them.
    func take(_ input: AlbumGridInput, hosted: HostedEnvironment) {
        headingContent = input.heading
        self.hosted = hosted
        drawnCollapse = nil
        openHeading.rootView = measured(input.heading(0), hosted: hosted)
        collapsedHeading.rootView = measured(input.heading(1), hosted: hosted)
        headingHeights = (
            openHeading.fittingSize.height,
            collapsedHeading.fittingSize.height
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
        guard let headingHeights else { return }
        let area = AlbumGridArea(
            height: bounds.height,
            openHeading: headingHeights.open,
            collapsedHeading: headingHeights.collapsed,
            scale: window?.backingScaleFactor ?? 2
        )
        document.pass(area: area) { collapse, inset in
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
        if collapse != drawnCollapse, let headingContent, let hosted {
            drawnCollapse = collapse
            heading.rootView = hosted.install(
                on: AnyView(
                    headingContent(collapse)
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
