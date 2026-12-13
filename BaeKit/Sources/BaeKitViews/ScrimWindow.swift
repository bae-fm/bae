import BaeKit
import SwiftUI

#if canImport(AppKit)
    import AppKit

    /// The corner radius of a Mac window, as the boards draw it.
    let windowRadius: CGFloat = 17

    /// A window over all of another window, title bar included, that dims it
    /// with `Theme.scrim` and takes every click aimed at it, for a
    /// presentation that is a window of its own and that macOS does not dim
    /// (`MacAlert`). It is a child of the window it covers and takes the frame
    /// of the window at the bottom of the sheets that one hangs from, so over
    /// a sheet it dims the sheet and the window under it alike. The window
    /// server passes clicks through the clear parts of a window, so the
    /// scrim's colour is what takes them.
    @MainActor
    public final class ScrimWindow: NSWindow {
        private weak var covered: NSWindow?
        /// The window whose frame the scrim takes, and the observers that
        /// follow it.
        private weak var framed: NSWindow?
        private var observers: [NSObjectProtocol] = []
        private var framedObservers: [NSObjectProtocol] = []

        override public var canBecomeKey: Bool { false }
        override public var canBecomeMain: Bool { false }

        public init(over parent: NSWindow) {
            covered = parent
            super
                .init(
                    contentRect: parent.sheetRoot.frame,
                    styleMask: [.borderless],
                    backing: .buffered,
                    defer: false
                )
            isReleasedWhenClosed = false
            isOpaque = false
            backgroundColor = .clear
            hasShadow = false
            animationBehavior = .none
            ignoresMouseEvents = false
            contentView = ScrimView()
            setAccessibilityElement(false)
            // A sheet can come up after the scrim over it does, and AppKit
            // moves it as it attaches it, so the scrim finds the window it
            // hangs from each time the sheet moves.
            observers = placeOnChange(of: parent) { [weak self] in
                self?.follow()
            }
        }

        private func follow() {
            guard let covered else { return }
            let root = covered.sheetRoot
            if root !== framed {
                framedObservers.forEach(
                    NotificationCenter.default.removeObserver
                )
                framed = root
                framedObservers =
                    root === covered
                    ? []
                    : placeOnChange(of: root) { [weak self] in self?.follow() }
            }
            setFrame(root.frame, display: false)
        }

        override public func sendEvent(_ event: NSEvent) {}

        /// Puts the scrim over its parent.
        public func show() {
            follow()
            covered?.addChildWindow(self, ordered: .above)
        }

        /// Takes the scrim off its parent.
        public func hide() {
            (observers + framedObservers)
                .forEach(NotificationCenter.default.removeObserver)
            observers = []
            framedObservers = []
            covered?.removeChildWindow(self)
            orderOut(nil)
        }
    }

    private final class ScrimView: NSView {
        override init(frame: NSRect) {
            super.init(frame: frame)
            wantsLayer = true
            layer?.cornerRadius = windowRadius
            layer?.cornerCurve = .continuous
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            fatalError()
        }

        override var wantsUpdateLayer: Bool { true }

        override func updateLayer() {
            effectiveAppearance.performAsCurrentDrawingAppearance {
                layer?.backgroundColor = NSColor(Theme.scrim).cgColor
            }
        }
    }
#endif
