import AppKit
import SwiftUI

/// Sets the grid's scroll offset on its AppKit scroll view, in the layout
/// pass that gives the content its new height.
///
/// A scroll that SwiftUI applies lands before AppKit sizes the content, so
/// for one frame the scroll view shows the new offset over the old height:
/// short of where it was asked to stop, or past the content's end. Setting
/// the clip view's origin when the document view takes its new frame puts
/// the offset and the height on screen in the same frame.
@MainActor
final class AlbumGridScroller {
    private weak var scrollView: NSScrollView?
    private var observation: NSObjectProtocol?
    /// The offset asked for, until the content reaches it, and whether it
    /// waits for the content's next height whether or not it reaches it.
    private var pending: (offset: CGFloat, onResize: Bool)?

    /// Scrolls to `offset` at once when the content reaches it, or else when
    /// the content next takes a new height, as far as that height reaches.
    func scroll(to offset: CGFloat) {
        pending = (offset, onResize: false)
        apply(resized: false)
    }

    /// Scrolls to `offset` when the content next takes a new height, so
    /// that the content's new layout and the offset reach the screen in the
    /// same frame.
    func scrollWhenResized(to offset: CGFloat) {
        pending = (offset, onResize: true)
    }

    fileprivate func attach(_ scrollView: NSScrollView?) {
        guard let scrollView, scrollView !== self.scrollView,
            let document = scrollView.documentView
        else { return }
        self.scrollView = scrollView
        observation.map(NotificationCenter.default.removeObserver)
        document.postsFrameChangedNotifications = true
        observation = NotificationCenter.default.addObserver(
            forName: NSView.frameDidChangeNotification,
            object: document,
            queue: nil
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.apply(resized: true) }
        }
        apply(resized: false)
    }

    private func apply(resized: Bool) {
        guard let (offset, onResize) = pending, let scrollView,
            let document = scrollView.documentView
        else { return }
        let clip = scrollView.contentView
        let end = max(0, document.frame.height - clip.bounds.height)
        // The content has not yet taken the height the offset waits for.
        guard resized || (!onResize && offset <= end + 1) else { return }
        pending = nil
        let target = min(offset, end)
        guard abs(clip.bounds.origin.y - target) >= 0.5 else { return }
        clip.setBoundsOrigin(NSPoint(x: clip.bounds.origin.x, y: target))
        scrollView.reflectScrolledClipView(clip)
    }
}

extension View {
    /// Hands `scroller` the AppKit scroll view this view's content is in.
    func albumGridScroller(_ scroller: AlbumGridScroller) -> some View {
        background(AlbumGridScrollerAccess(scroller: scroller))
    }
}

private struct AlbumGridScrollerAccess: NSViewRepresentable {
    let scroller: AlbumGridScroller

    func makeNSView(context: Context) -> NSView {
        AttachingView(scroller: scroller)
    }

    func updateNSView(_ view: NSView, context: Context) {
        scroller.attach(view.enclosingScrollView)
    }

    private final class AttachingView: NSView {
        let scroller: AlbumGridScroller

        init(scroller: AlbumGridScroller) {
            self.scroller = scroller
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { nil }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            scroller.attach(enclosingScrollView)
        }
    }
}
