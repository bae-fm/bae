import AppKit
import SwiftUI

/// The scroll view, which tells the viewport how the person scrolls it and
/// takes the keys the grid acts on.
final class AlbumGridNSScrollView: NSScrollView {
    private weak var viewport: AlbumGridViewport?
    private let observers = NotificationObservers()
    /// Handles the Esc key; returns whether it did.
    var onEscape: () -> Bool = { false }

    var document: AlbumGridDocumentView? {
        documentView as? AlbumGridDocumentView
    }

    init() {
        super.init(frame: .zero)
        hasVerticalScroller = true
        hasHorizontalScroller = false
        autohidesScrollers = true
        drawsBackground = false
        borderType = .noBorder
        automaticallyAdjustsContentInsets = false
        contentInsets = NSEdgeInsetsZero
        contentView.drawsBackground = false
        contentView.postsBoundsChangedNotifications = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// The width the vertical scroller takes from the grid's columns: a
    /// legacy scroller shows beside the content and takes its width, and an
    /// overlay scroller shows over the content and takes none. A legacy
    /// scroller takes its width also while the cards fit and it hides: a
    /// column count that followed its showing would change the content's
    /// height, which decides whether it shows.
    static var scrollerWidth: CGFloat {
        guard NSScroller.preferredScrollerStyle == .legacy else { return 0 }
        return NSScroller.scrollerWidth(for: .regular, scrollerStyle: .legacy)
    }

    override var acceptsFirstResponder: Bool { true }

    /// AppKit does not place a vertical scroller by the view's direction, so
    /// from right to left the scroll view puts it at the left, and the clip
    /// view in the width it leaves at the right.
    override func tile() {
        super.tile()
        guard userInterfaceLayoutDirection == .rightToLeft,
            let verticalScroller
        else { return }
        verticalScroller.frame.origin.x = 0
        contentView.frame.origin.x = bounds.width - contentView.frame.width
    }

    override func keyDown(with event: NSEvent) {
        // Esc
        if event.keyCode == 53, onEscape() {
            return
        }
        super.keyDown(with: event)
    }

    /// Reports to `viewport` how the person scrolls, and gives it what
    /// makes the grid lay out again (`requestLayout`).
    @MainActor
    func attach(
        _ viewport: AlbumGridViewport,
        requestLayout: @escaping () -> Void
    ) {
        self.viewport = viewport
        viewport.attached()
        viewport.requestLayout = requestLayout
        viewport.beginMotion = { [weak self] sidePaneMoved in
            self?.document?.beginMotion(sidePaneMoved: sidePaneMoved)
        }
        viewport.focus = { [weak self] in
            guard let self else { return }
            self.window?.makeFirstResponder(self)
        }
        viewport.armMotion = { [weak self] in
            self?.document?.armMotion()
        }
        viewport.reportBug = { [weak self] operation, detail in
            guard let document = self?.document else { return }
            let error = document.reportBug(
                operation: operation,
                detail: detail
            )
            // The grid can find the bug while SwiftUI draws it, where the
            // store that shows errors can't change.
            Task { @MainActor in document.input?.showError(error) }
        }
        let center = NotificationCenter.default
        observers.tokens = [
            center.addObserver(
                forName: NSView.boundsDidChangeNotification,
                object: contentView,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self, let viewport = self.viewport else { return }
                    viewport.clipMoved(
                        to: self.contentView.bounds.origin.y,
                        in: self
                    )
                }
            },
            center.addObserver(
                forName: NSScrollView.willStartLiveScrollNotification,
                object: self,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    self?.viewport?.onPhase(.interacting)
                }
            },
            center.addObserver(
                forName: NSScrollView.didEndLiveScrollNotification,
                object: self,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated { self?.viewport?.onPhase(.idle) }
            },
        ]
    }

    override func scrollWheel(with event: NSEvent) {
        viewport?.onWheel()
        super.scrollWheel(with: event)
    }
}

/// Removes its notification observers once the scroll view is gone.
private final class NotificationObservers {
    var tokens: [NSObjectProtocol] = []

    deinit {
        tokens.forEach(NotificationCenter.default.removeObserver)
    }
}
