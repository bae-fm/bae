import AppKit
import BaeKitViews
import SwiftUI

/// Dismisses the search dropdown on any interaction outside it, without
/// swallowing that interaction. A local event monitor watches mouse-downs and
/// scrolls in the hosting window: events inside the card or the search field
/// pass untouched; events outside trigger the dismiss callback and are still
/// returned to AppKit, so the click also lands on whatever was clicked. A
/// press beside an open menu only closes that menu.
///
/// Mount it as a background of the card: the view fills the card, so an event
/// inside the view's bounds is inside the card, at the card's size as it is
/// when the event comes.
struct SearchDismissMonitor: NSViewRepresentable {
    /// Gives the search field's region in the view's top-left space, outside
    /// its bounds, as it is when an event comes.
    let searchField: () -> TrailingRegion
    /// An outside click: the dropdown closes and the field gives up focus.
    let onClickAway: () -> Void
    /// An outside scroll: the dropdown closes; the field keeps focus.
    let onScrollAway: () -> Void

    func makeNSView(context: Context) -> MonitorView {
        MonitorView(
            dismissal: self,
            layoutDirection: context.environment.layoutDirection
        )
    }

    func updateNSView(_ view: MonitorView, context: Context) {
        view.dismissal = self
        view.layoutDirection = context.environment.layoutDirection
    }

    final class MonitorView: NSView {
        /// What gives the field's region and what an outside event calls, as
        /// the view's latest update gave them.
        var dismissal: SearchDismissMonitor
        /// The direction the field's region is placed in.
        var layoutDirection: LayoutDirection
        private var monitor: Any?

        init(
            dismissal: SearchDismissMonitor,
            layoutDirection: LayoutDirection
        ) {
            self.dismissal = dismissal
            self.layoutDirection = layoutDirection
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            fatalError("init(coder:) is not supported")
        }

        // Top-left origin, matching the SwiftUI space the field's region is
        // measured in.
        override var isFlipped: Bool { true }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if window == nil {
                removeMonitor()
            }
            else if monitor == nil {
                monitor = NSEvent.addLocalMonitorForEvents(
                    matching: [
                        .leftMouseDown, .rightMouseDown, .otherMouseDown,
                        .scrollWheel,
                    ]
                ) { [weak self] event in
                    self?.handle(event) ?? event
                }
            }
        }

        isolated deinit {
            removeMonitor()
        }

        private func removeMonitor() {
            if let monitor {
                NSEvent.removeMonitor(monitor)
                self.monitor = nil
            }
        }

        private func handle(_ event: NSEvent) -> NSEvent {
            guard let window, event.window === window else {
                return event
            }
            let point = convert(event.locationInWindow, from: nil)
            if bounds.contains(point)
                || dismissal.searchField()
                    .rect(
                        inWidth: bounds.width,
                        direction: layoutDirection
                    )
                    .contains(point)
            {
                return event
            }
            if event.type == .scrollWheel {
                dismissal.onScrollAway()
            }
            else if !MacMenuSession.takesOutsidePresses {
                dismissal.onClickAway()
            }
            return event
        }
    }
}
