import BaeKit

#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// A child panel that takes the keyboard when its presenter asks for it.
    class MacTransientPanel: NSPanel {
        private(set) var takesKeyboard = false

        override var canBecomeKey: Bool { takesKeyboard }

        func show(over parent: NSWindow, takesKeyboard: Bool) {
            self.takesKeyboard = takesKeyboard
            parent.addChildWindow(self, ordered: .above)
            if takesKeyboard {
                makeKeyAndOrderFront(nil)
            }
            else {
                orderFront(nil)
            }
        }
    }

    /// The panel's content, which tells the popover when its content has
    /// grown or shrunk so the panel follows.
    private final class MacPopoverHostingView: NSHostingView<AnyView> {
        var contentSizeChanged: (() -> Void)?
        private var sizeChanged = false

        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

        override func invalidateIntrinsicContentSize() {
            super.invalidateIntrinsicContentSize()
            // Resize the panel in the layout pass that handles the change.
            sizeChanged = true
            needsLayout = true
        }

        override func layout() {
            super.layout()
            guard sizeChanged else { return }
            sizeChanged = false
            contentSizeChanged?()
        }
    }

    /// An open bae popover: a clear borderless panel attached to the window
    /// it opened from, holding bae's face with its arrow at the anchor.
    ///
    /// It closes as a transient popover does: a click outside it, Escape, its
    /// window moving or closing, or the keyboard leaving it. A click on the
    /// anchor closes it and goes no further, so the anchor's own button
    /// toggles it.
    @MainActor
    final class MacPopoverSession {
        private let parent: NSWindow
        private let anchor: MacMenuAnchor
        private let edge: Edge
        private let model: MacPopoverModel
        private let panel: MacTransientPanel
        private let host: MacPopoverHostingView
        private var environment: HostedEnvironment
        private var eventMonitor: Any?
        private var observers: [NSObjectProtocol] = []
        private var isOpen = true
        private let onClose: @MainActor () -> Void

        /// Opens a popover on `edge` of `anchor`: below it for `.bottom`,
        /// above it for `.top`, and so on. `content` is the whole of what
        /// the popover shows. Its face and content draw in the anchor's
        /// environment.
        init(
            content: AnyView,
            environment: HostedEnvironment,
            over parent: NSWindow,
            anchor: MacMenuAnchor,
            edge: Edge,
            takesKeyboard: Bool,
            onClose: @escaping @MainActor () -> Void
        ) {
            self.parent = parent
            self.anchor = anchor
            self.edge = edge
            self.onClose = onClose
            self.environment = environment
            let model = MacPopoverModel(
                arrowSide: Self.arrowSide(facing: edge),
                content: content
            )
            self.model = model
            let keyboardFocus =
                environment.modals?.keyboardFocus ?? .interactive
            panel = MacTransientPanel(
                contentRect: .zero,
                styleMask: keyboardFocus.panelStyle,
                backing: .buffered,
                defer: false
            )
            host = MacPopoverHostingView(
                rootView: environment.install(
                    on: AnyView(MacPopoverFace(model: model))
                )
            )
            // The session sizes the panel to the hosted content. AppKit
            // needs its intrinsic-size invalidations, not min or max bounds.
            host.sizingOptions = [.intrinsicContentSize]
            panel.isReleasedWhenClosed = false
            panel.isOpaque = false
            panel.backgroundColor = .clear
            panel.hasShadow = false
            panel.animationBehavior = .none
            panel.appearance = parent.effectiveAppearance
            if keyboardFocus == .renderer {
                panel.hidesOnDeactivate = false
            }
            panel.contentView = host
            place()
            host.contentSizeChanged = { [weak self] in self?.place() }
            panel.show(
                over: parent,
                takesKeyboard: takesKeyboard && keyboardFocus == .interactive
            )
            listen()
        }

        /// The side of the popover its arrow is on, for the side of the
        /// anchor the popover sits on.
        private static func arrowSide(facing edge: Edge) -> Edge {
            switch edge {
            case .top: .bottom
            case .bottom: .top
            case .leading: .trailing
            case .trailing: .leading
            }
        }

        /// Updates the popover as the presenting view changes.
        func update(_ content: AnyView, environment: HostedEnvironment) {
            model.content = content
            if self.environment != environment {
                self.environment = environment
                host.rootView = environment.install(
                    on: AnyView(MacPopoverFace(model: model))
                )
            }
        }

        // MARK: Closing

        private func listen() {
            eventMonitor = NSEvent.addLocalMonitorForEvents(
                matching: [
                    .keyDown, .leftMouseDown, .rightMouseDown, .otherMouseDown,
                ]
            ) { [weak self] event in
                guard let self else { return event }
                nonisolated(unsafe) var result: NSEvent?
                nonisolated(unsafe) let incoming = event
                MainActor.assumeIsolated { result = self.handle(incoming) }
                return result
            }
            let center = NotificationCenter.default
            observers.append(
                center.addObserver(
                    forName: NSWindow.didResignKeyNotification,
                    object: panel,
                    queue: .main
                ) { [weak self] _ in
                    // The keyboard may be passing to a window the popover
                    // opened; look after it has settled.
                    DispatchQueue.main.async {
                        MainActor.assumeIsolated {
                            guard let self, self.panel.takesKeyboard,
                                !self.panel.isKeyWindow,
                                self.panel.attachedSheet == nil,
                                NSApp.keyWindow?.sheetParent !== self.panel
                            else { return }
                            self.close()
                        }
                    }
                }
            )
            for name in [
                NSWindow.didMoveNotification, NSWindow.didResizeNotification,
                NSWindow.willCloseNotification,
            ] {
                observers.append(
                    center.addObserver(
                        forName: name,
                        object: parent,
                        queue: .main
                    ) { [weak self] _ in
                        MainActor.assumeIsolated { self?.close() }
                    }
                )
            }
        }

        private func handle(_ event: NSEvent) -> NSEvent? {
            if event.type == .keyDown {
                guard panel.takesKeyboard, event.keyCode == 53,
                    panel.isKeyWindow
                else { return event }
                close()
                return nil
            }
            if event.window === panel { return event }
            let point = event.screenPoint
            if panel.frame
                .insetBy(
                    dx: MacPopoverMetrics.shadowRoom,
                    dy: MacPopoverMetrics.shadowRoom
                )
                .contains(point)
            {
                return event
            }
            let onAnchor = anchor.screenFrame?.contains(point) ?? false
            close()
            return onAnchor ? nil : event
        }

        func close() {
            guard isOpen else { return }
            isOpen = false
            if let eventMonitor { NSEvent.removeMonitor(eventMonitor) }
            eventMonitor = nil
            for observer in observers {
                NotificationCenter.default.removeObserver(observer)
            }
            observers = []
            let hadKey = panel.isKeyWindow
            parent.removeChildWindow(panel)
            panel.orderOut(nil)
            panel.contentView = nil
            if hadKey, parent.isVisible, NSApp.isActive {
                parent.makeKey()
            }
            onClose()
        }
    }

    extension MacPopoverSession {
        /// Sizes and places the panel from the content's size and the
        /// anchor's place.
        private func place() {
            guard isOpen, let anchorFrame = anchor.screenFrame else { return }
            let room = MacPopoverMetrics.shadowRoom
            let fitting = host.intrinsicContentSize
            let size = NSSize(
                width: fitting.width - 2 * room,
                height: fitting.height - 2 * room
            )
            guard size.width > 0, size.height > 0 else { return }
            let visible =
                (parent.screen ?? NSScreen.main)?.visibleFrame
                ?? NSRect(x: 0, y: 0, width: 4_000, height: 4_000)
            var side = edge
            var face = frame(size, side: side, anchor: anchorFrame)
            if side == .bottom, face.minY < visible.minY {
                side = .top
                face = frame(size, side: side, anchor: anchorFrame)
            }
            else if side == .top, face.maxY > visible.maxY {
                side = .bottom
                face = frame(size, side: side, anchor: anchorFrame)
            }
            face.origin.x = max(
                visible.minX + 8,
                min(face.minX, visible.maxX - size.width - 8)
            )
            face.origin.y = max(
                visible.minY + 8,
                min(face.minY, visible.maxY - size.height - 8)
            )
            model.arrowSide = Self.arrowSide(facing: side)
            model.arrowShift = arrowShift(face: face, anchor: anchorFrame)
            let target = face.insetBy(dx: -room, dy: -room)
            if panel.frame != target {
                panel.setFrame(target, display: true)
                host.frame = NSRect(origin: .zero, size: target.size)
            }
        }

        private func frame(_ size: NSSize, side: Edge, anchor: NSRect) -> NSRect
        {
            let gap = MacPopoverMetrics.gap
            switch side {
            case .bottom:
                return NSRect(
                    x: anchor.midX - size.width / 2,
                    y: anchor.minY - gap - size.height,
                    width: size.width,
                    height: size.height
                )
            case .top:
                return NSRect(
                    x: anchor.midX - size.width / 2,
                    y: anchor.maxY + gap,
                    width: size.width,
                    height: size.height
                )
            case .leading:
                return NSRect(
                    x: anchor.minX - gap - size.width,
                    y: anchor.midY - size.height / 2,
                    width: size.width,
                    height: size.height
                )
            case .trailing:
                return NSRect(
                    x: anchor.maxX + gap,
                    y: anchor.midY - size.height / 2,
                    width: size.width,
                    height: size.height
                )
            }
        }

        /// How far the arrow stands from the middle of its side to point at
        /// the anchor, kept off the corners.
        private func arrowShift(face: NSRect, anchor: NSRect) -> CGFloat {
            let margin =
                MacPopoverMetrics.cornerRadius + MacPopoverMetrics.arrowWidth
                / 2
                + 2
            switch model.arrowSide {
            case .top, .bottom:
                let limit = face.width / 2 - margin
                return min(max(anchor.midX - face.midX, -limit), limit)
            case .leading, .trailing:
                let limit = face.height / 2 - margin
                return min(max(face.midY - anchor.midY, -limit), limit)
            }
        }
    }
#endif
