import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os

/// What the library's heading shows: Back, when the Library has somewhere to
/// go back to, then the view's name and the view's controls, which a page
/// opened in place leaves out. The heading replaces Back when its destination
/// changes. The controls read what they show from observable stores.
public enum MacLibraryHeadingContent {
    case backAlone(Back)
    case full(back: Back?, controls: AnyView)

    public struct Back {
        let id: AnyHashable
        let view: AnyView

        public init(id: some Hashable, view: AnyView) {
            self.id = AnyHashable(id)
            self.view = view
        }
    }
}

/// The library's collapsing heading, sized between full and compact by the
/// collapse its owner sets: the album grid sets the collapse it works out in
/// its own layout pass. The heading lays out its paddings and the view's name
/// from the collapse in its own layout pass. Back, the name's button and the
/// controls are hosting views whose roots do not change with the collapse,
/// placed by their frames in a row that lines the name and the controls up on
/// the name's baseline and centres Back on the row's height, so a scroll that
/// collapses the heading changes no SwiftUI view.
public final class MacLibraryHeading: NSView {
    /// The row's inset from each side, which lines it up with the album art:
    /// the container's padding plus the card's inset.
    private static let horizontalPadding =
        LibraryContentContainer.horizontalPadding + ThemeSpace.compact

    public override var isFlipped: Bool { true }

    /// 0 at full size, 1 collapsed.
    public var collapse: CGFloat = 0 {
        didSet {
            if collapse != oldValue { needsLayout = true }
        }
    }
    /// Runs when what the heading shows changes its height.
    public var onResize: () -> Void = {}

    /// Back, the name and the controls, in the order they read.
    private let row = HeadingRow()
    private let back = NSHostingView(rootView: AnyView(EmptyView()))
    private let words = LibraryModeTitleWords()
    private let titleButton = NSHostingView(rootView: AnyView(EmptyView()))
    private let trailing = ResizeReportingHostingView()
    /// Where the controls' line stands from their top, which their root
    /// reports as it measures them.
    private let trailingLine = TrailingLine.Mark()
    /// What the heading gave its hosting views their roots for, nil before
    /// the first.
    private var drawn: Drawing?

    private struct Drawing {
        let shape: Shape
        let hosted: HostedEnvironment
    }

    /// Which parts the heading shows: none for a grid with no heading, Back
    /// alone over a page opened in place, or Back, the name and the controls.
    private enum Shape: Equatable {
        case hidden
        case backAlone(AnyHashable)
        case full(back: AnyHashable?)

        init(_ content: MacLibraryHeadingContent?) {
            switch content {
            case nil: self = .hidden
            case .backAlone(let back): self = .backAlone(back.id)
            case .full(let back, _): self = .full(back: back?.id)
            }
        }

        var hasBack: Bool {
            switch self {
            case .hidden: false
            case .backAlone: true
            case .full(let back): back != nil
            }
        }
    }

    #if DEBUG
        /// The recording of a UI test, which reads where the row stands on
        /// each layout pass of the album grid while the heading is in a
        /// window.
        public var recorder: MotionRecorderHandle? {
            didSet { recorder?.headingMoved(row) }
        }

        /// A heading that leaves the window gives the recording up, and the
        /// one that comes in takes it: as the Library swaps the page's heading
        /// for the grid's, SwiftUI can update the leaving one last.
        override public func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            recorder?.headingMoved(row)
        }
    #endif

    override init(frame: CGRect) {
        super.init(frame: frame)
        back.sizingOptions = []
        back.safeAreaRegions = []
        titleButton.sizingOptions = []
        titleButton.safeAreaRegions = []
        addSubview(row)
        row.addSubview(back)
        row.addSubview(titleButton)
        row.addSubview(trailing)
        let resized: () -> Void = { [weak self] in self?.contentResized() }
        trailing.onResize = resized
        words.onResize = resized
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Shows `content`, drawn with `hosted`, or no heading for nil. The
    /// hosting views take new roots only when the heading shows other parts or
    /// its environment changes.
    public func show(
        _ content: MacLibraryHeadingContent?,
        hosted: HostedEnvironment
    ) {
        let shape = Shape(content)
        let sameEnvironment = drawn?.hosted.installsTheSame(as: hosted) == true
        let wasFull = full
        let wasHidden = drawn?.shape == .hidden
        let hadBack = drawn?.shape.hasBack == true
        guard drawn?.shape != shape || !sameEnvironment else { return }
        drawn = Drawing(shape: shape, hosted: hosted)
        words.direction = hosted.layoutDirection
        defer {
            if !sameEnvironment || wasFull != full
                || wasHidden != (shape == .hidden) || hadBack != shape.hasBack
            {
                contentResized()
            }
        }
        let backContent: MacLibraryHeadingContent.Back?
        switch content {
        case .backAlone(let back), .full(let back?, _): backContent = back
        case nil, .full(nil, _): backContent = nil
        }
        back.rootView =
            backContent.map { hosted.install(on: $0.view) }
            ?? AnyView(EmptyView())
        back.isHidden = !shape.hasBack
        row.isHidden = shape == .hidden
        guard case .full(_, let controls) = content else {
            titleButton.isHidden = true
            trailing.isHidden = true
            titleButton.rootView = AnyView(EmptyView())
            trailing.rootView = AnyView(EmptyView())
            return
        }
        // Changing only Back leaves the view name and controls installed.
        guard !wasFull || !sameEnvironment else { return }
        titleButton.isHidden = false
        trailing.isHidden = false
        titleButton.rootView = hosted.install(
            on: AnyView(MacLibraryHeadingViewMenu(words: words))
        )
        trailing.rootView = hosted.install(
            on: AnyView(
                TrailingLine(mark: trailingLine) {
                    HStack(spacing: ThemeSpace.related) {
                        controls
                    }
                }
            )
        )
    }

    /// The layers of the heading and of the views it places in its row,
    /// and of the views that draw the name, which a motion moves from where
    /// they stood: the name's layer grows or shrinks to its new size on the
    /// compositor, with the name drawn once at the size the motion ends at.
    var motionLayers: [CALayer?] {
        [layer, row.layer, back.layer, titleButton.layer, trailing.layer]
            + words.layers
    }

    /// The heading's height at `collapse`: its paddings and its row.
    public func height(collapse: CGFloat) -> CGFloat {
        guard let drawn, drawn.shape != .hidden else { return 0 }
        return top(collapse) + lineUp(collapse: collapse).height
            + bottom(collapse)
    }

    public override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        contentResized()
    }

    public override func layout() {
        super.layout()
        guard let drawn, drawn.shape != .hidden else { return }
        let scale = window?.backingScaleFactor
        let line = lineUp(collapse: collapse)
        let width = max(0, bounds.width - 2 * inset)
        let direction = drawn.hosted.layoutDirection
        row.frame = CGRect(
            x: inset,
            y: top(collapse).inWholePixels(at: scale),
            width: width,
            height: line.height
        )
        // `x` counts from the row's leading edge.
        func place(_ view: NSView, x: CGFloat, top: CGFloat, size: CGSize) {
            let placed = direction.placed(
                CGRect(origin: CGPoint(x: x, y: top), size: size),
                inWidth: width
            )
            view.frame = CGRect(
                origin: CGPoint(
                    x: placed.minX.inWholePixels(at: scale),
                    y: top.inWholePixels(at: scale)
                ),
                size: size
            )
        }
        var leading: CGFloat = 0
        if let back = line.back {
            place(
                self.back,
                x: 0,
                top: (line.height - back.height) / 2,
                size: back
            )
            leading = back.width + ThemeSpace.group
        }
        else {
            self.back.frame = .zero
        }
        guard let mode = line.mode else { return }
        place(
            titleButton,
            x: leading,
            top: line.baseline - mode.titleBaseline,
            size: mode.title
        )
        words.collapse = collapse
        place(
            trailing,
            x: width - mode.trailing.width,
            top: line.baseline - mode.trailingLine,
            size: mode.trailing
        )
    }

    /// What the heading shows changed its size: the heading lays out again,
    /// and so does its owner, whose layout reads the heading's height.
    private func contentResized() {
        needsLayout = true
        onResize()
    }

    /// The row at `collapse`: the controls' line, the bottom of a checkbox's
    /// box or their first baseline, on the name's baseline, and a height that
    /// holds Back too.
    private func lineUp(collapse: CGFloat) -> RowLine {
        let scale = window?.backingScaleFactor
        var above: CGFloat = 0
        var below: CGFloat = 0
        let backSide = MacBackButton.side
        let shownBack =
            drawn?.shape.hasBack == true
            ? CGSize(width: backSide, height: backSide) : nil
        var mode: RowLine.Mode?
        if full {
            let titleSize = words.size(collapse: collapse, scale: scale)
            let titleBaseline = words.baseline(
                collapse: collapse,
                scale: scale
            )
            let trailingSize = trailing.intrinsicContentSize
            let line = trailingLine.fromTop
            above = max(titleBaseline, line)
            below = max(
                titleSize.height - titleBaseline,
                trailingSize.height - line
            )
            mode = RowLine.Mode(
                title: titleSize,
                titleBaseline: titleBaseline,
                trailing: trailingSize,
                trailingLine: line
            )
        }
        return RowLine(
            baseline: above,
            height: max(above + below, shownBack?.height ?? 0),
            back: shownBack,
            mode: mode
        )
    }

    /// Whether the heading shows Back alone, over a page opened in place.
    /// Such a heading keeps its compact paddings at every collapse, and lines
    /// Back up with the page's card, a section gap in from the column's edge.
    private var backAlone: Bool {
        if case .backAlone = drawn?.shape { return true }
        return false
    }

    private var full: Bool {
        if case .full = drawn?.shape { return true }
        return false
    }

    /// The row's inset from each side.
    private var inset: CGFloat {
        backAlone ? ThemeSpace.section : Self.horizontalPadding
    }

    /// The top padding at `collapse`, which shrinks as the heading collapses.
    private func top(_ collapse: CGFloat) -> CGFloat {
        HeaderCollapse.between(
            2 * ThemeSpace.page,
            ThemeSpace.group,
            at: backAlone ? 1 : collapse
        )
    }

    /// The bottom padding at `collapse`, which shrinks too, so the compact
    /// heading stands low in its band.
    private func bottom(_ collapse: CGFloat) -> CGFloat {
        HeaderCollapse.between(
            ThemeSpace.page,
            ThemeSpace.group,
            at: backAlone ? 1 : collapse
        )
    }

}

/// Where the row's items stand at a collapse.
private struct RowLine {
    /// The name's and the controls' shared line, from the row's top.
    let baseline: CGFloat
    let height: CGFloat
    /// Back's size, nil while it shows nothing.
    let back: CGSize?
    /// The name and the controls, nil when the heading leaves them out.
    let mode: Mode?

    struct Mode {
        let title: CGSize
        /// The name's baseline, from the button's top.
        let titleBaseline: CGFloat
        let trailing: CGSize
        /// The controls' line, from their top.
        let trailingLine: CGFloat
    }
}

/// The heading's row: Back, the name and the controls, placed by their
/// frames from its top.
private final class HeadingRow: NSView {
    override var isFlipped: Bool { true }
}

/// Lays out the heading's controls as they are, and keeps where their line
/// stands from their top as it measures them: the bottom of a checkbox's box
/// when they hold one, else their first baseline. The heading lines that up
/// with the name's baseline.
private struct TrailingLine: Layout {
    /// Where the line stands, as the last measure found it. The nonisolated
    /// layout writes it and the heading reads it on the main actor, so a lock
    /// guards it.
    final class Mark: Sendable {
        private let measured = OSAllocatedUnfairLock<CGFloat>(initialState: 0)

        var fromTop: CGFloat {
            get { measured.withLock { $0 } }
            set { measured.withLock { $0 = newValue } }
        }
    }

    let mark: Mark

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        guard let child = subviews.first else { return .zero }
        let dimensions = child.dimensions(in: proposal)
        mark.fromTop =
            dimensions[explicit: AccentCheckboxStyle.boxBottomAlignment]
            ?? dimensions[.firstTextBaseline]
        return CGSize(width: dimensions.width, height: dimensions.height)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        subviews.first?
            .place(
                at: bounds.origin,
                anchor: .topLeading,
                proposal: proposal
            )
    }
}
