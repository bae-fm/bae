#if canImport(AppKit)
    import AppKit
#else
    import UIKit
#endif

/// Hears a scroll view scroll, and its content change size, for as long as the
/// watch is kept.
@MainActor
final class ScrollWatch: NSObject {
    private let onScroll: () -> Void
    private let onResize: () -> Void

    #if canImport(AppKit)
        init(
            _ scrollView: PlatformScrollView,
            onScroll: @escaping () -> Void,
            onResize: @escaping () -> Void
        ) {
            self.onScroll = onScroll
            self.onResize = onResize
            super.init()
            let clip = scrollView.contentView
            clip.postsBoundsChangedNotifications = true
            NotificationCenter.default.addObserver(
                self,
                selector: #selector(scrolled),
                name: NSView.boundsDidChangeNotification,
                object: clip
            )
            guard let content = scrollView.documentView else { return }
            content.postsFrameChangedNotifications = true
            NotificationCenter.default.addObserver(
                self,
                selector: #selector(resized),
                name: NSView.frameDidChangeNotification,
                object: content
            )
        }

        @objc
        private func scrolled() { onScroll() }

        @objc
        private func resized() { onResize() }
    #else
        private var observations: [NSKeyValueObservation] = []

        init(
            _ scrollView: PlatformScrollView,
            onScroll: @escaping () -> Void,
            onResize: @escaping () -> Void
        ) {
            self.onScroll = onScroll
            self.onResize = onResize
            super.init()
            observations = [
                scrollView.observe(\.contentOffset) { [weak self] _, _ in
                    MainActor.assumeIsolated { self?.onScroll() }
                },
                scrollView.observe(\.contentSize) { [weak self] _, _ in
                    MainActor.assumeIsolated { self?.onResize() }
                },
            ]
        }
    #endif
}
