import AppKit
import BaeKit
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("SettingsWindowButtonsPlacer")

extension View {
    /// Moves the window's close, minimise and zoom buttons to where the boards
    /// draw them: inset from the sidebar panel's top left corner, in the room
    /// the sidebar leaves at its top. The window's title bar is transparent,
    /// which puts the buttons where a title bar's buttons sit, tight against
    /// the window's corner and over the panel's edge.
    ///
    /// Where macOS puts the buttons at the window's right, they are inset from
    /// its top right corner. The sidebar is at the start of bae's language:
    /// where that is the other side from the buttons', they are over the
    /// pane's top corner.
    func settingsWindowButtonsInSidebar() -> some View {
        background(SettingsWindowButtonsPlacer())
    }
}

/// An empty view that moves the buttons of the window it is in.
private struct SettingsWindowButtonsPlacer: NSViewRepresentable {
    @Environment(BugReports.self)
    private var bugReports
    @Environment(UiStore.self)
    private var uiStore

    func makeNSView(context _: Context) -> PlacerView {
        PlacerView(onFailure: reportFailure)
    }

    func updateNSView(_ view: PlacerView, context _: Context) {
        view.onFailure = reportFailure
    }

    private func reportFailure(_ detail: AppBug) {
        let error = logger.reportBug(
            operation: "Place Settings window buttons",
            detail: detail,
            to: bugReports
        )
        // The view can move during a SwiftUI update.
        DispatchQueue.main.async { uiStore.showError(error, in: .settings) }
    }

    final class PlacerView: NSView {
        /// How far the first button's top edge, and its edge at the buttons'
        /// side, sit from the window's: the sidebar's 8 pt margin and the
        /// boards' 12 pt inset from the panel's corner.
        private static let inset = CGPoint(x: 20, y: 20)

        private var updates: NSObjectProtocol?
        private var reportedMissing = false
        var onFailure: @MainActor (AppBug) -> Void

        init(onFailure: @escaping @MainActor (AppBug) -> Void) {
            self.onFailure = onFailure
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { nil }

        private static func name(of kind: NSWindow.ButtonType) -> String {
            switch kind {
            case .closeButton: "close"
            case .miniaturizeButton: "minimise"
            case .zoomButton: "zoom"
            default: "button \(kind.rawValue)"
            }
        }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if let updates {
                NotificationCenter.default.removeObserver(updates)
                self.updates = nil
            }
            reportedMissing = false
            guard let window else { return }
            place(in: window)
            // The window lays its title bar out again when it resizes, becomes
            // key or leaves full screen, and puts the buttons back; after each
            // of those the window posts an update, and this view moves the
            // buttons again.
            updates = NotificationCenter.default.addObserver(
                forName: NSWindow.didUpdateNotification,
                object: window,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self, let window = self.window else { return }
                    self.place(in: window)
                }
            }
        }

        /// Moves all three buttons by what moves the first to `inset`, so the
        /// space the system leaves between them stays. When the buttons are
        /// already there, the function does not move them.
        private func place(in window: NSWindow) {
            let kinds: [NSWindow.ButtonType] = [
                .closeButton, .miniaturizeButton, .zoomButton,
            ]
            let found = kinds.map { ($0, window.standardWindowButton($0)) }
            let buttons = found.compactMap(\.1)
            guard buttons.count == kinds.count, let first = buttons.first,
                let bar = first.superview,
                buttons.dropFirst().allSatisfy({ $0.superview === bar })
            else {
                // Window updates can repeat a broken configuration.
                if !reportedMissing {
                    reportedMissing = true
                    let missing = found.filter { $0.1 == nil }
                        .map { Self.name(of: $0.0) }
                    let detail: AppBug =
                        missing.isEmpty
                        ? "AppKit provided no shared view for the window buttons."
                        : AppBug(
                            "AppKit omitted a Settings window button.",
                            localDetail: "missing "
                                + missing.joined(separator: ", ")
                        )
                    onFailure(detail)
                }
                return
            }
            let frame = first.convert(first.bounds, to: nil)
            let moveRight =
                window.windowTitlebarLayoutDirection == .rightToLeft
                ? window.frame.width - Self.inset.x - frame.maxX
                : Self.inset.x - frame.minX
            let moveUp = (window.frame.height - Self.inset.y) - frame.maxY
            guard abs(moveRight) >= 0.5 || abs(moveUp) >= 0.5 else { return }
            let sign: CGFloat = bar.isFlipped ? -1 : 1
            for button in buttons {
                button.setFrameOrigin(
                    NSPoint(
                        x: button.frame.origin.x + moveRight,
                        y: button.frame.origin.y + moveUp * sign
                    )
                )
            }
        }
    }
}
