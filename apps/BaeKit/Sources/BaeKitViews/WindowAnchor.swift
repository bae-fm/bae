#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// Where a view is: the window it is in and its place on the screen.
    @MainActor
    public final class WindowAnchor {
        /// The views that record this anchor. SwiftUI can make a second one
        /// and then discard the first, so more than one can be alive, in any
        /// order.
        private let views = NSHashTable<NSView>.weakObjects()
        /// What to do once the view is in a window, for a caller that asks
        /// before there is one.
        var arrived: (@MainActor () -> Void)?

        public init() {}

        /// The anchor's view that is in a window, nil while none is.
        var view: NSView? { views.allObjects.first { $0.window != nil } }

        fileprivate func record(_ view: NSView) { views.add(view) }

        public var window: NSWindow? { view?.window }

        /// The view's frame in screen coordinates.
        var screenFrame: NSRect? {
            guard let view, let window = view.window else { return nil }
            return window.convertToScreen(view.convert(view.bounds, to: nil))
        }
    }

    /// The anchor's own view, which draws nothing and takes no clicks.
    class WindowAnchorNSView: NSView {
        weak var anchor: WindowAnchor?

        override func hitTest(_ point: NSPoint) -> NSView? { nil }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            guard window != nil, let arrived = anchor?.arrived else { return }
            anchor?.arrived = nil
            arrived()
        }
    }

    /// An empty view that records in `anchor` where it is.
    struct WindowAnchorView: NSViewRepresentable {
        let anchor: WindowAnchor
        func makeNSView(context: Context) -> NSView {
            let view = WindowAnchorNSView()
            view.anchor = anchor
            anchor.record(view)
            return view
        }

        func updateNSView(_ view: NSView, context: Context) {
            anchor.record(view)
        }
    }

    extension View {
        /// Records in `anchor` where this view is.
        public func anchoring(_ anchor: WindowAnchor) -> some View {
            background(WindowAnchorView(anchor: anchor))
        }
    }
#endif
