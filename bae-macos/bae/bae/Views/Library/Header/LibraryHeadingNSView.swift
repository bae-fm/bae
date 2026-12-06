import AppKit
import BaeKit
import SwiftUI

/// What the library's heading shows: Back, when the Library has somewhere to
/// go back to, then the view's name and the view's controls, which a page
/// opened in place leaves out.
struct LibraryHeadingContent {
    /// The Back the heading shows first. The Library passes `MacLibraryBack`,
    /// which shows nothing while there is nowhere to go back to.
    let back: AnyView
    /// The view's controls, at the heading's end, which the heading shows
    /// after the view's name; nil over a page opened in place, where the
    /// heading shows Back alone.
    let controls: AnyView?
}

/// The library's collapsing heading, sized between full and compact by the
/// collapse its owner sets: the album grid sets the collapse it works out in
/// its own layout pass. The heading lays out its paddings and the view's name
/// from the collapse in its own layout pass. Back, the name's button and the
/// controls are hosting views whose roots do not change with the collapse,
/// placed by their frames in a row that lines them up on the name's
/// baseline, so a scroll that collapses the heading changes no SwiftUI view.
final class LibraryHeadingNSView: NSView {
    /// The row's inset from each side, which lines it up with the album art:
    /// the container's padding plus the card's inset.
    private static let horizontalPadding =
        LibraryContentContainer.horizontalPadding + ThemeSpace.compact

    override var isFlipped: Bool { true }

    /// 0 at full size, 1 collapsed.
    var collapse: CGFloat = 0 {
        didSet {
            if collapse != oldValue { needsLayout = true }
        }
    }
    /// Runs when what the heading shows changes its height.
    var onResize: () -> Void = {}

    /// Back, the name and the controls, in the order they read.
    private let row = HeadingRow()
    private let back = HeadingHost(rootView: AnyView(EmptyView()))
    private let words = LibraryModeTitleWords()
    private let titleButton = NSHostingView(rootView: AnyView(EmptyView()))
    private let trailing = HeadingHost(rootView: AnyView(EmptyView()))
    /// Where the controls' line stands from their top, which their root
    /// reports as it measures them.
    private let trailingLine = TrailingLine.Mark()
    /// What the heading shows, nil for a grid with no heading.
    private var content: LibraryHeadingContent?

    #if DEBUG
        /// The recording of a UI test, which reads where the row stands on
        /// each layout pass of the album grid.
        var recorder: MotionRecorderHandle? {
            didSet { recorder?.heading = row }
        }
    #endif

    override init(frame: CGRect) {
        super.init(frame: frame)
        titleButton.sizingOptions = []
        titleButton.safeAreaRegions = []
        addSubview(row)
        row.addSubview(back)
        row.addSubview(titleButton)
        row.addSubview(trailing)
        let resized: () -> Void = { [weak self] in self?.contentResized() }
        back.onResize = resized
        trailing.onResize = resized
        words.onResize = resized
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Shows `content`, drawn with `hosted`, or no heading for nil.
    func show(_ content: LibraryHeadingContent?, hosted: HostedEnvironment) {
        self.content = content
        defer { contentResized() }
        guard let content else {
            row.isHidden = true
            for host in [back, titleButton, trailing] {
                host.rootView = AnyView(EmptyView())
            }
            return
        }
        row.isHidden = false
        back.rootView = hosted.install(on: content.back)
        guard let controls = content.controls else {
            titleButton.isHidden = true
            trailing.isHidden = true
            titleButton.rootView = AnyView(EmptyView())
            trailing.rootView = AnyView(EmptyView())
            return
        }
        titleButton.isHidden = false
        trailing.isHidden = false
        titleButton.rootView = hosted.install(
            on: AnyView(LibraryModeHeading(words: words))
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

    /// The heading's height at `collapse`: its paddings and its row.
    func height(collapse: CGFloat) -> CGFloat {
        guard content != nil else { return 0 }
        return Self.top(collapse) + lineUp(collapse: collapse).height
            + Self.bottom(collapse)
    }

    override var intrinsicContentSize: NSSize {
        NSSize(
            width: NSView.noIntrinsicMetric,
            height: height(collapse: collapse)
        )
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        contentResized()
    }

    override func layout() {
        super.layout()
        guard content != nil else { return }
        let scale = window?.backingScaleFactor
        let line = lineUp(collapse: collapse)
        let width = max(0, bounds.width - 2 * Self.horizontalPadding)
        row.frame = CGRect(
            x: Self.horizontalPadding,
            y: Self.pixels(Self.top(collapse), scale),
            width: width,
            height: line.height
        )
        func place(_ view: NSView, x: CGFloat, top: CGFloat, size: CGSize) {
            view.frame = CGRect(
                origin: CGPoint(
                    x: Self.pixels(x, scale),
                    y: Self.pixels(top, scale)
                ),
                size: size
            )
        }
        var leading: CGFloat = 0
        if let back = line.back {
            place(
                self.back,
                x: 0,
                top: line.baseline - back.height / 2,
                size: back
            )
            leading = back.width + ThemeSpace.related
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
        invalidateIntrinsicContentSize()
        needsLayout = true
        onResize()
    }

    /// The row at `collapse`, as a stack that lines its items up on their
    /// first text baselines lays them out: Back centred on the name's
    /// baseline, and the controls' line, the bottom of a checkbox's box or
    /// their first baseline, on it too.
    private func lineUp(collapse: CGFloat) -> RowLine {
        let scale = window?.backingScaleFactor
        var above: CGFloat = 0
        var below: CGFloat = 0
        let backSize = back.intrinsicContentSize
        let shownBack = backSize.width > 0 ? backSize : nil
        if let shownBack {
            above = shownBack.height / 2
            below = shownBack.height / 2
        }
        var mode: RowLine.Mode?
        if content?.controls != nil {
            let titleSize = words.size(collapse: collapse, scale: scale)
            let titleBaseline = words.baseline(
                collapse: collapse,
                scale: scale
            )
            let trailingSize = trailing.intrinsicContentSize
            let line = trailingLine.fromTop
            above = max(above, titleBaseline, line)
            below = max(
                below,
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
            height: above + below,
            back: shownBack,
            mode: mode
        )
    }

    /// The top padding at `collapse`, which shrinks as the heading collapses.
    private static func top(_ collapse: CGFloat) -> CGFloat {
        between(2 * ThemeSpace.page, ThemeSpace.group, collapse)
    }

    /// The bottom padding at `collapse`, which shrinks too, so the compact
    /// heading stands low in its band.
    private static func bottom(_ collapse: CGFloat) -> CGFloat {
        between(ThemeSpace.page, ThemeSpace.group, collapse)
    }

    private static func between(
        _ full: CGFloat,
        _ collapsed: CGFloat,
        _ collapse: CGFloat
    ) -> CGFloat {
        full + (collapsed - full) * collapse
    }

    /// `value` in whole pixels at `scale`; as it is with no window.
    private static func pixels(_ value: CGFloat, _ scale: CGFloat?) -> CGFloat {
        guard let scale else { return value }
        return (value * scale).rounded() / scale
    }
}

/// Where the row's items stand at a collapse.
private struct RowLine {
    /// The items' shared line, from the row's top.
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

/// A hosting view of the heading that tells the heading when its content's
/// size changes, as Back's does once the title of the place it goes back to
/// arrives.
private final class HeadingHost: NSHostingView<AnyView> {
    var onResize: () -> Void = {}

    required init(rootView: AnyView) {
        super.init(rootView: rootView)
        sizingOptions = [.intrinsicContentSize]
        safeAreaRegions = []
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func invalidateIntrinsicContentSize() {
        super.invalidateIntrinsicContentSize()
        onResize()
    }
}

/// Lays out the heading's controls as they are, and keeps where their line
/// stands from their top as it measures them: the bottom of a checkbox's box
/// when they hold one, else their first baseline. The heading lines that up
/// with the name's baseline.
private struct TrailingLine: Layout {
    /// Where the line stands, as the last measure found it.
    final class Mark {
        var fromTop: CGFloat = 0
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
