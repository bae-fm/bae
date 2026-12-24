import AppKit

extension NSScrollView {
    /// Sends `selector` to `observer` each time the clip view's bounds or
    /// frame changes, as when the content scrolls or the view is resized.
    public func observeClipViewChanges(
        _ observer: Any,
        selector: Selector
    ) {
        let clipView = contentView
        clipView.postsBoundsChangedNotifications = true
        clipView.postsFrameChangedNotifications = true
        for name in [
            NSView.boundsDidChangeNotification,
            NSView.frameDidChangeNotification,
        ] {
            NotificationCenter.default.addObserver(
                observer,
                selector: selector,
                name: name,
                object: clipView
            )
        }
    }
}
