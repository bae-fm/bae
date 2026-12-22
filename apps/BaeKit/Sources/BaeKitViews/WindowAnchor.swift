#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// Where a view is: the window it is in and its place on the screen.
    @MainActor
    public final class WindowAnchor {
        weak var view: NSView?
        /// What to do once the view is in a window, for a caller that asks
        /// before there is one.
        var arrived: (@MainActor () -> Void)?

        public init() {}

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

    /// The anchor view of a menu control, the one thing in the AppKit tree
    /// that marks where the control is.
    final class MacMenuAnchorNSView: WindowAnchorNSView {}

    /// An empty view that records in `anchor` where it is.
    struct WindowAnchorView: NSViewRepresentable {
        let anchor: WindowAnchor
        /// Whether a menu opens from the view.
        var opensMenu = false

        func makeNSView(context: Context) -> NSView {
            let view =
                opensMenu ? MacMenuAnchorNSView() : WindowAnchorNSView()
            view.anchor = anchor
            anchor.view = view
            return view
        }

        func updateNSView(_ view: NSView, context: Context) {
            anchor.view = view
        }
    }

    extension View {
        /// Records in `anchor` where this view is.
        public func anchoring(_ anchor: WindowAnchor) -> some View {
            background(WindowAnchorView(anchor: anchor))
        }
    }
#endif
