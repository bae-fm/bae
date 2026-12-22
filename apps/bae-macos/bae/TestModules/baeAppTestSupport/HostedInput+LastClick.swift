import AppKit

@testable import ShotsHarness
@testable import baeTestSupport

extension HostedInput {
    /// Where the harness last clicked or pressed in a window, and what the
    /// window did at once: what a failure says when the click's work never
    /// came.
    struct LastClick {
        let point: NSPoint
        /// The types of the views under `point`, the one the click reached
        /// first.
        let views: [String]
        /// What the window had to lay out, animate or hand off once it had
        /// handled the click; nil when the click left it no work.
        let work: String?
        let appWasActive: Bool
        let windowWasKey: Bool
        private weak var window: NSWindow?

        @MainActor
        init(at point: NSPoint, in window: NSWindow, views: [String]) {
            self.point = point
            self.views = views
            self.window = window
            work = Settled.windowWork(window)
            appWasActive = NSApp.isActive
            windowWasKey = window.isKeyWindow
        }

        /// The click, and the elements the window's accessibility tree lists
        /// under its point now.
        @MainActor
        var report: String {
            let hit =
                views.isEmpty ? "no view" : views.joined(separator: " in ")
            return
                "the last click, at \(point), hit \(hit) and left the window \(work ?? "no work") (app active \(appWasActive), window key \(windowWasKey)); under it now: \(elements)"
        }

        @MainActor
        private var elements: String {
            guard let window else { return "the window is gone" }
            do {
                let root = window.sheetRoot
                let onRoot = root.convertPoint(
                    fromScreen: window.convertPoint(toScreen: point)
                )
                let place = CGPoint(
                    x: onRoot.x,
                    y: root.frame.height - onRoot.y
                )
                let under = try AccessibilityTree.layerNodes(in: window)
                    .filter {
                        CGRect(
                            x: $0.x,
                            y: $0.y,
                            width: $0.width,
                            height: $0.height
                        )
                        .contains(place)
                    }
                    .map {
                        "\($0.role) \($0.controlName ?? $0.textWords ?? "with no name")\($0.enabled ? "" : ", disabled")"
                    }
                return under.isEmpty
                    ? "no element" : under.joined(separator: "; ")
            }
            catch { return "the tree could not be read: \(error)" }
        }
    }

    /// The views under `point`, in the window's coordinates, from the one a
    /// click there hits up to the window's own.
    static func views(under point: NSPoint, in window: NSWindow) -> [NSView] {
        window.contentView?.superview?.hitTest(point).map(views(from:)) ?? []
    }

    /// `view` and the views that contain it, up to the window's own.
    static func views(from view: NSView) -> [NSView] {
        Array(sequence(first: view, next: \.superview))
    }
}
