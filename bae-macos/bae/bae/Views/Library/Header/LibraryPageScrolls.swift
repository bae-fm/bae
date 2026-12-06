import AppKit
import BaeKit
import SwiftUI
import os.log

private let libraryPageScrollsLogger = Logger.bae("LibraryPageScrolls")

/// The scroll views of the Library's page, which the heading over the page
/// follows (`LibraryPageHeading`): the heading collapses as far as the scroll
/// view that leads stands from its top, and is expanded over a page with
/// none, such as a view that shows its empty state. The scroll view the person
/// moved last leads, and so does a view's list as it appears at the scroll it
/// keeps; a pane that appears beside it, such as a detail, leads once it
/// moves.
@MainActor
final class LibraryPageScrolls {
    /// The page's scroll views, the one that leads first.
    private var scrolls: [Held] = []
    /// Runs when another scroll view leads, or the one that leads moves.
    var onChange: () -> Void = {}

    /// A scroll view of the page, which the page's views hold.
    private struct Held {
        weak var view: NSScrollView?
    }

    /// How far the heading collapses: as far as the scroll view that leads
    /// stands from its top, and not at all over a page with no scroll view.
    var collapse: CGFloat {
        guard let leading = scrolls.lazy.compactMap(\.view).first else {
            return 0
        }
        return CGFloat(
            HeaderCollapse.progress(atOffset: Self.offset(of: leading))
        )
    }

    /// `scrollView` appeared on the page; it leads at once if `leads`.
    func appeared(_ scrollView: NSScrollView, leads: Bool) {
        drop(scrollView)
        if leads {
            scrolls.insert(Held(view: scrollView), at: 0)
        }
        else {
            scrolls.append(Held(view: scrollView))
        }
        onChange()
    }

    /// The person, or the view, moved `scrollView`: it leads.
    func moved(_ scrollView: NSScrollView) {
        drop(scrollView)
        scrolls.insert(Held(view: scrollView), at: 0)
        onChange()
    }

    /// `scrollView` left the page.
    func disappeared(_ scrollView: NSScrollView) {
        drop(scrollView)
        onChange()
    }

    /// Forgets `scrollView`, and the scroll views that are gone.
    private func drop(_ scrollView: NSScrollView) {
        scrolls.removeAll { $0.view == nil || $0.view === scrollView }
    }

    /// How far `scrollView` stands from its content's top, within the span
    /// it scrolls: the elastic overscroll at either end is not scrolling, and
    /// the snap back from the bottom edge must not count as a move up.
    static func offset(of scrollView: NSScrollView) -> Double {
        let clip = scrollView.contentView
        let insets = clip.contentInsets
        // A scroll view with no document has nothing to scroll.
        guard let document = scrollView.documentView else { return 0 }
        let offset = clip.bounds.minY + insets.top
        let span =
            document.frame.height + insets.top + insets.bottom
            - clip.bounds.height
        return Double(min(max(offset, 0), max(span, 0)))
    }
}

extension EnvironmentValues {
    /// The scroll views that the heading over the Library's page follows;
    /// nil where no heading follows a page.
    @Entry
    var libraryPageScrolls: LibraryPageScrolls?
}

extension View {
    /// Makes the heading over the Library's page follow the scroll view
    /// that this view scrolls in: apply it to the content inside the
    /// `ScrollView`. With `kept`, the scroll view keeps each place it stands
    /// there, and leads the heading as it appears, at the scroll it keeps.
    /// No-op where no heading follows a page (`libraryPageScrolls`).
    func collapsesLibraryHeading(keeping kept: KeptScroll? = nil) -> some View {
        background(LibraryScrollFollower(kept: kept))
    }
}

/// Stands in a scroll view's content, and tells the page's scroll views where
/// its scroll view stands.
private struct LibraryScrollFollower: NSViewRepresentable {
    let kept: KeptScroll?

    @Environment(BugReports.self)
    private var bugReports

    func makeNSView(context: Context) -> LibraryScrollFollowerView {
        LibraryScrollFollowerView(bugReports: bugReports)
    }

    func updateNSView(_ view: LibraryScrollFollowerView, context: Context) {
        view.follow(
            in: context.environment.libraryPageScrolls,
            keeping: kept
        )
    }
}

/// Follows the scroll view that encloses it while it is in a window: it
/// tells the page's scroll views, where a heading follows them, as the
/// scroll view appears, moves and leaves, and `kept` each place it stands.
private final class LibraryScrollFollowerView: NSView {
    private let bugReports: BugReports
    private weak var scrolls: LibraryPageScrolls?
    private var kept: KeptScroll?
    /// The scroll view it follows, while it is in a window.
    private weak var scrollView: NSScrollView?
    /// Where the scroll view stood when it last told of it.
    private var offset: Double = 0

    init(bugReports: BugReports) {
        self.bugReports = bugReports
        super.init(frame: .zero)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    func follow(in scrolls: LibraryPageScrolls?, keeping kept: KeptScroll?) {
        self.kept = kept
        guard scrolls !== self.scrolls else { return }
        leave()
        self.scrolls = scrolls
        join()
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if window == nil {
            leave()
        }
        else {
            join()
        }
    }

    /// It takes no clicks: the content it stands behind does.
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    private func join() {
        guard scrollView == nil, window != nil else { return }
        guard let scrollView = enclosingScrollView else {
            libraryPageScrollsLogger.reportBug(
                operation: "follow a library page's scroll view",
                detail:
                    "a view that collapses the library heading stands in no scroll view",
                to: bugReports
            )
            return
        }
        self.scrollView = scrollView
        offset = LibraryPageScrolls.offset(of: scrollView)
        scrollView.contentView.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(clipMoved),
            name: NSView.boundsDidChangeNotification,
            object: scrollView.contentView
        )
        scrolls?.appeared(scrollView, leads: kept != nil)
    }

    private func leave() {
        guard let scrollView else { return }
        NotificationCenter.default.removeObserver(
            self,
            name: NSView.boundsDidChangeNotification,
            object: scrollView.contentView
        )
        self.scrollView = nil
        scrolls?.disappeared(scrollView)
    }

    /// The clip view's bounds changed: a scroll, or a change of the room the
    /// scroll view has, which moves where it stands only at the content's
    /// end.
    @objc
    private func clipMoved() {
        guard let scrollView else { return }
        let offset = LibraryPageScrolls.offset(of: scrollView)
        guard offset != self.offset else { return }
        self.offset = offset
        kept?.scrolled(to: offset)
        scrolls?.moved(scrollView)
    }
}
