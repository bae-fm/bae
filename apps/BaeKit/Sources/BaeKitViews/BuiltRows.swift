import BaeKit
import SwiftUI
import os.log

#if canImport(AppKit)
    public typealias PlatformView = NSView
    public typealias PlatformScrollView = NSScrollView
    private typealias PlatformViewRepresentable = NSViewRepresentable
#else
    public typealias PlatformView = UIView
    public typealias PlatformScrollView = UIScrollView
    private typealias PlatformViewRepresentable = UIViewRepresentable
#endif

private let logger = Logger.bae("BuiltRows")

/// The built rows of a scroll view, each with a view behind it (`builtRow`)
/// that says where it is, so that the scroll view can put one back where it
/// was as rows come or go above it. `Mark` says what a row is.
///
/// The scroll view's offset moves at once, through AppKit's and UIKit's public
/// API, so the rows are in place in the frame that first shows the change and
/// the person's scroll goes on. SwiftUI's `ScrollPosition` does neither during
/// a scroll: on the iPhone it ends a coast, and the next step of a drag drops
/// what it scrolled; on a Mac it scrolls back to its row some events later.
///
/// SwiftUI documents no such view: this relies on a `ScrollView` or a `List`
/// being the platform's scroll view with the view behind each built row inside
/// it. Where that is not so, a bug report says it, and the scroll view works
/// but keeps no row.
@MainActor
public final class BuiltRows<Mark: Equatable> {
    /// What SwiftUI view the rows are in.
    public enum Container {
        /// A `ScrollView`, whose rows SwiftUI lays out itself.
        case scrollView
        /// A `List`, whose rows are the cells of a collection view.
        case list
    }

    public struct Row {
        public let mark: Mark
        /// Where the row is from the scroll view's top left, as it is
        /// scrolled.
        public let frame: CGRect
        /// How far the row's top is below the content's.
        let fromStart: CGFloat
        /// How far the end of the content is below the row's top.
        fileprivate let toEnd: CGFloat

        /// The row once the content has moved down by `distance`.
        func moved(down distance: CGFloat) -> Row {
            Row(
                mark: mark,
                frame: frame.offsetBy(dx: 0, dy: distance),
                fromStart: fromStart,
                toEnd: toEnd
            )
        }
    }

    /// A row, and how many rows further down than it the row put back is.
    public struct Placed {
        let frame: CGRect
        let down: Int

        public init(_ row: Row, down: Int) {
            frame = row.frame
            self.down = down
        }
    }

    /// How `putBack` left a row.
    public enum Outcome {
        case inPlace
        /// The row is gone, and the scroll view keeps its offset.
        case gone
        /// No built row says how far down the row is, or scrolling towards it
        /// built none nearer to it.
        case notReached
    }

    private let container: Container
    private let views = NSHashTable<BuiltRowView<Mark>>.weakObjects()
    /// Whether a row that no scroll view can keep was reported, which each of
    /// them would be.
    private var reportedUnkept = false

    public private(set) weak var scrollView: PlatformScrollView?
    private var watch: ScrollWatch?
    /// Hears which scroll view the rows are in, as the first is added to it.
    var onJoin: (PlatformScrollView) -> Void = { _ in }

    /// Advances when a row may have come to stand elsewhere in the content: a
    /// row's view was added or took another row's mark, or the content
    /// changed size. A scroll leaves the rows where they are in the content.
    private(set) var layoutRevision = 0
    private var changesContinuation: AsyncStream<Void>.Continuation?

    public init(in container: Container) {
        self.container = container
    }

    fileprivate func add(
        _ view: BuiltRowView<Mark>,
        reportingTo bugReports: BugReports?
    ) {
        #if canImport(AppKit)
            let scroll = view.enclosingScrollView
        #else
            let scroll = view.scrollViewAncestor
        #endif
        guard let scroll else {
            reportUnkept(view, "a row is in no scroll view", to: bugReports)
            return
        }
        if scroll !== scrollView {
            #if canImport(AppKit)
                guard let content = scroll.documentView else {
                    reportUnkept(
                        view,
                        "the scroll view that a row is in has no content",
                        to: bugReports
                    )
                    return
                }
                watch = ScrollWatch(
                    clip: scroll.contentView,
                    content: content,
                    onScroll: { [weak self] in self?.changed() },
                    onResize: { [weak self] in self?.layoutChanged() }
                )
            #else
                watch = ScrollWatch(
                    scroll,
                    onScroll: { [weak self] in self?.changed() },
                    onResize: { [weak self] in self?.layoutChanged() }
                )
            #endif
            scrollView = scroll
            onJoin(scroll)
        }
        views.add(view)
        layoutChanged()
    }

    private func reportUnkept(
        _ view: BuiltRowView<Mark>,
        _ problem: StaticString,
        to bugReports: BugReports?
    ) {
        guard !reportedUnkept else { return }
        reportedUnkept = true
        logger.reportBug(
            operation: "find the scroll view of a list's rows",
            detail: AppBug(problem, localDetail: "the row \(view.mark)"),
            to: bugReports
        )
    }

    /// Gives one element at once, and one after the scroll view scrolls,
    /// `layoutRevision` advances or `changed` is called. Changes that come
    /// before the caller takes the element give one. SwiftUI's
    /// `onScrollGeometryChange` drops the later of many changes in one frame,
    /// the last one included, so this watches the scroll view.
    public func changes() -> AsyncStream<Void> {
        let (changes, continuation) = AsyncStream<Void>
            .makeStream(bufferingPolicy: .bufferingNewest(1))
        changesContinuation = continuation
        continuation.yield()
        return changes
    }

    public func changed() {
        changesContinuation?.yield()
    }

    fileprivate func layoutChanged() {
        layoutRevision += 1
        changed()
    }

    /// The rows the scroll view has built and shows, on screen or not.
    public var rows: [Row] {
        rows { $0.isShown(in: $1) }
    }

    /// The rows inside the scroll view that it hides. A row's view that left
    /// the scroll view is not among them: it has no place there.
    var hiddenRows: [Row] {
        rows { $0.isDescendant(of: $1) && !$0.isShown(in: $1) }
    }

    private func rows(
        where included: (BuiltRowView<Mark>, PlatformScrollView) -> Bool
    ) -> [Row] {
        guard let scrollView, let end = scrollView.endAsScrolled else {
            return []
        }
        return views.allObjects
            .filter { included($0, scrollView) }
            .map {
                let frame = scrollView.frameAsScrolled(of: $0)
                return Row(
                    mark: $0.mark,
                    frame: frame,
                    fromStart: frame.minY - scrollView.startAsScrolled,
                    toEnd: end - frame.minY
                )
            }
    }

    /// Lay out the rows as they are now, and scroll until `kept` is as far
    /// below the top as it was. `placing` gives the built rows that say how
    /// far down `kept` now is, with 0 for `kept` itself, and leaves out the
    /// others, or nil when `kept` is gone. The scroll view keeps its offset
    /// when no built row says where `kept` is.
    public func putBack(_ kept: Row, placing: ([Row]) -> [Placed]?) -> Outcome {
        guard let scrollView else { return .gone }
        layOut(in: scrollView)
        let start = scrollView.startAsScrolled
        guard var placed = placing(rows) else { return .gone }
        // More arrived above the row than the scroll view builds at once, and
        // none of it says where the row is, so look as far from the end as
        // the row was.
        if placed.isEmpty, let end = scrollView.endAsScrolled {
            scroll(by: end - kept.toEnd - kept.frame.minY, in: scrollView)
            placed = placing(rows) ?? []
        }
        // The scroll view builds the rows near the screen alone and estimates
        // the heights of the rest, so a row that moved far is reached through
        // the rows that each scroll builds nearer to it.
        var distance = Int.max
        while let nearest = placed.min(by: { abs($0.down) < abs($1.down) }) {
            if nearest.down != 0, abs(nearest.down) >= distance {
                return .notReached
            }
            distance = abs(nearest.down)
            let top =
                nearest.frame.minY
                + CGFloat(nearest.down) * Self.spacing(of: placed)
            scroll(by: top - kept.frame.minY, in: scrollView)
            if nearest.down == 0 { return .inPlace }
            placed = placing(rows) ?? []
        }
        scroll(by: scrollView.startAsScrolled - start, in: scrollView)
        return .notReached
    }

    private func scroll(by distance: CGFloat, in scrollView: PlatformScrollView)
    {
        guard distance != 0 else { return }
        scrollView.scrollRows(by: distance, endingCoast: container == .list)
        layOut(in: scrollView)
    }

    /// How far apart two rows next to each other start, over the built rows:
    /// in a grid, a line's share for each of its tiles.
    private static func spacing(of placed: [Placed]) -> CGFloat {
        guard let last = placed.min(by: { $0.down < $1.down }),
            let first = placed.max(by: { $0.down < $1.down })
        else { return 0 }
        guard first.down != last.down else { return last.frame.height }
        return (last.frame.minY - first.frame.minY)
            / CGFloat(first.down - last.down)
    }

    /// Lay out the rows now, not later in the frame.
    private func layOut(in scrollView: PlatformScrollView) {
        #if canImport(AppKit)
            // The rows of a `ScrollView` are laid out by the hosting view
            // around it.
            scrollView.window?.contentView?.layoutSubtreeIfNeeded()
        #else
            guard container == .list else {
                scrollView.window?.layoutIfNeeded()
                return
            }
            // SwiftUI can change the rows while the window lays out, and asking
            // the window for a layout then does nothing. The `List` still lays
            // out its cells, which puts them at their new places.
            scrollView.layoutIfNeeded()
            // A cell that the `List` uses again for another row gives its view
            // that row's mark once the cell's content lays out, which the
            // scroll view's own layout can leave for a later turn of the run
            // loop.
            for view in views.allObjects where view.isShown(in: scrollView) {
                var content: UIView = view
                while content !== scrollView, let next = content.superview {
                    content.setNeedsLayout()
                    content = next
                }
            }
            scrollView.layoutIfNeeded()
        #endif
    }
}

extension PlatformScrollView {
    /// How much of the top lies under a bar or a heading over the content.
    var topInset: CGFloat {
        #if canImport(AppKit)
            contentView.contentInsets.top
        #else
            adjustedContentInset.top
        #endif
    }

    /// Show the content from its top.
    func scrollToTop() {
        #if canImport(AppKit)
            scrollVertically(to: -topInset)
        #else
            setContentOffset(
                CGPoint(x: contentOffset.x, y: -topInset),
                animated: false
            )
        #endif
    }

    /// `view`'s frame from this view's top left, as the content is scrolled.
    fileprivate func frameAsScrolled(of view: PlatformView) -> CGRect {
        let frame = view.convert(view.bounds, to: self)
        #if canImport(AppKit)
            return frame
        #else
            return frame.offsetBy(dx: -bounds.minX, dy: -bounds.minY)
        #endif
    }

    /// How far the end of the content is below this view's top, as it is
    /// scrolled; nil in a view without content, which has no rows.
    fileprivate var endAsScrolled: CGFloat? {
        #if canImport(AppKit)
            documentView.map { $0.frame.height + startAsScrolled }
        #else
            contentSize.height + startAsScrolled
        #endif
    }

    /// How far the content's top is below this view's top, as it is scrolled.
    var startAsScrolled: CGFloat {
        #if canImport(AppKit)
            -contentView.bounds.minY
        #else
            -bounds.minY
        #endif
    }

    /// Scroll `distance` further down at once. The person's scroll goes on
    /// from there, unless it coasts and `endingCoast`. In a `List` the next
    /// step of a coast can start from the offset before the change instead,
    /// and so lose the rows' place.
    fileprivate func scrollRows(by distance: CGFloat, endingCoast: Bool) {
        #if canImport(AppKit)
            scrollVertically(to: contentView.bounds.minY + distance)
        #else
            if endingCoast, isDecelerating { stopScrollingAndZooming() }
            let target = contentOffset.y + distance
            // A scroll past an end comes back by itself.
            guard endingCoast || !(isTracking || isDecelerating) else {
                contentOffset.y = target
                return
            }
            let end =
                contentSize.height + adjustedContentInset.bottom - bounds.height
            contentOffset.y = max(-topInset, min(end, target))
        #endif
    }
}

extension View {
    /// Mark a row whose place `rows` gives.
    public func builtRow<Mark: Equatable>(
        _ mark: Mark,
        in rows: BuiltRows<Mark>
    )
        -> some View
    {
        // The guides are where a view's top and leading edges are without them.
        // With them, the background asks the row for its size alone.
        alignmentGuide(.leading) { _ in 0 }
            .alignmentGuide(.top) { _ in 0 }
            .background(alignment: .topLeading) {
                BuiltRowAnchor(mark: mark, rows: rows)
            }
    }
}

/// The view behind a row, which says where the row is in its scroll view.
private struct BuiltRowAnchor<Mark: Equatable>: PlatformViewRepresentable {
    let mark: Mark
    let rows: BuiltRows<Mark>

    @Environment(BugReports.self)
    private var bugReports: BugReports?

    #if canImport(AppKit)
        func makeNSView(context _: Context) -> BuiltRowView<Mark> { make() }

        func updateNSView(_ view: BuiltRowView<Mark>, context _: Context) {
            view.mark = mark
        }
    #else
        func makeUIView(context _: Context) -> BuiltRowView<Mark> { make() }

        func updateUIView(_ view: BuiltRowView<Mark>, context _: Context) {
            view.mark = mark
        }
    #endif

    private func make() -> BuiltRowView<Mark> {
        BuiltRowView(mark: mark, rows: rows, bugReports: bugReports)
    }
}

private final class BuiltRowView<Mark: Equatable>: PlatformView {
    var mark: Mark {
        didSet { if mark != oldValue { rows.layoutChanged() } }
    }
    private let rows: BuiltRows<Mark>
    private let bugReports: BugReports?

    init(mark: Mark, rows: BuiltRows<Mark>, bugReports: BugReports?) {
        self.mark = mark
        self.rows = rows
        self.bugReports = bugReports
        super.init(frame: .zero)
        #if !canImport(AppKit)
            isUserInteractionEnabled = false
        #endif
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) { nil }

    #if canImport(AppKit)
        /// It takes no clicks: the row it stands behind does.
        override func hitTest(_: NSPoint) -> NSView? { nil }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            join()
        }
    #else
        override func didMoveToWindow() {
            super.didMoveToWindow()
            join()
        }
    #endif

    private func join() {
        if window != nil { rows.add(self, reportingTo: bugReports) }
    }

    /// Whether the row shows in `scroll`: a `List` hides a row's view that it
    /// keeps to use again.
    func isShown(in scroll: PlatformScrollView) -> Bool {
        var view: PlatformView = self
        while view !== scroll {
            guard !view.isHidden, let next = view.superview else {
                return false
            }
            view = next
        }
        return true
    }
}
