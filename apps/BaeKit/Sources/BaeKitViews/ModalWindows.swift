import BaeKit
import BaeKitServices

#if canImport(AppKit)
    import AppKit
    import OSLog
    import SwiftUI

    private let logger = Logger.bae("ModalWindows")

    /// The tone, accent and light or dark scheme of the window a layer sits
    /// on. The panel is a separate window and inherits nothing from its
    /// parent, so the presenting view passes it the parent's look, and
    /// updates it when the parent's look changes.
    @MainActor
    @Observable
    final class PanelLook {
        var appearance: HostedAppearance
        var scheme: ColorScheme

        init(appearance: HostedAppearance, scheme: ColorScheme) {
            self.appearance = appearance
            self.scheme = scheme
        }
    }

    /// The corner radius of a Mac window, as the boards draw it.
    let windowRadius: CGFloat = 17

    /// Where a layer sits: over the whole window it is presented in, or over
    /// the frame of the view that presents it.
    @MainActor
    struct LayerPlacement {
        weak var view: NSView?
        let cover: MacLayer.Cover

        /// The radius of the shape the layer covers: the window's corners, or
        /// the sheet face's.
        var cornerRadius: CGFloat {
            switch cover {
            case .window: windowRadius
            case .presentingView: ThemeRadius.panel
            }
        }

        /// The screen frame the layer covers, when `parent` is the window
        /// it sits over; nil when the layer covers a view that is in no
        /// window, which no layer may outlive.
        func frame(over parent: NSWindow) -> NSRect? {
            switch cover {
            case .window:
                return parent.frame
            case .presentingView:
                guard let view, let window = view.window else { return nil }
                return window.convertToScreen(
                    view.convert(view.bounds, to: nil)
                )
            }
        }
    }

    /// What a layer's panel draws: the layer's content with the values that
    /// the window's host installs (`layerEnvironment`), in the look of the
    /// window the layer sits on. The presenting view updates both while the
    /// layer is up.
    @MainActor
    @Observable
    final class LayerModel {
        var content: () -> AnyView
        var environment: LayerEnvironment
        let look: PanelLook
        /// Whether the layer fades in and out.
        let fades: Bool
        /// Whether the layer is faded in; a layer that fades starts false. The
        /// panel's own layer shows it (`ModalWindows.fade`), so no view reads
        /// it.
        @ObservationIgnored
        var shown: Bool

        init(
            content: @escaping () -> AnyView,
            environment: LayerEnvironment,
            look: PanelLook,
            fades: Bool,
            shown: Bool
        ) {
            self.content = content
            self.environment = environment
            self.look = look
            self.fades = fades
            self.shown = shown
        }
    }

    private struct LayerRoot: View {
        @CountsBody(LayerRoot.self)
        private var countsBody

        let model: LayerModel
        let modals: ModalWindows

        var body: some View {
            model.environment.install(on: model.content())
                // A layer that this layer's content presents sits on the same
                // stack, and an alert it presents shows on this layer's panel.
                .modalWindows(modals)
                // A layer that this layer's content presents takes the same
                // values.
                .environment(\.layerEnvironment, model.environment)
                .hostedAppearance(model.look.appearance)
                .environment(\.colorScheme, model.look.scheme)
                .countsLayout(countsBody)
        }
    }

    /// A borderless clear panel over the view a layer covers. It can take the
    /// keyboard and stays up while bae is in the background. A click on it
    /// from another app activates bae, like a click on the window it covers.
    private final class LayerPanel: NSPanel {
        override var canBecomeKey: Bool { true }

        override func sendEvent(_ event: NSEvent) {
            switch event.type {
            case .leftMouseDown, .rightMouseDown, .otherMouseDown:
                if !NSApp.isActive {
                    NSApp.activate(ignoringOtherApps: true)
                }
            default:
                break
            }
            super.sendEvent(event)
        }
    }

    /// Gives the keyboard to `panel` when the parent becomes key.
    @MainActor
    private func reclaimKeyFromParent(
        parent: NSWindow,
        panel: NSPanel
    ) -> NSObjectProtocol {
        NotificationCenter.default.addObserver(
            forName: NSWindow.didBecomeKeyNotification,
            object: parent,
            queue: .main
        ) { [weak panel] _ in
            MainActor.assumeIsolated {
                if let panel, panel.isVisible { panel.makeKey() }
            }
        }
    }

    /// Runs `place` each time `window` moves or resizes. Returns the
    /// observers.
    func placeOnChange(
        of window: NSWindow,
        place: @escaping @MainActor () -> Void
    ) -> [NSObjectProtocol] {
        [NSWindow.didResizeNotification, NSWindow.didMoveNotification]
            .map {
                NotificationCenter.default.addObserver(
                    forName: $0,
                    object: window,
                    queue: .main
                ) { _ in MainActor.assumeIsolated { place() } }
            }
    }

    /// Shows the layers, bae's own modal presentations that draw as windows
    /// over a window. Each layer is a child panel of the window under it,
    /// which is the top layer over the presenting window, or the sheet
    /// attached to it. The top panel is the only modal element of the
    /// accessibility tree. A layer's panel covers the frame of the view
    /// that presents it, follows that frame, and draws the layer's whole
    /// content, scrim included.
    ///
    /// In interactive windows the top panel takes the keyboard and takes it
    /// back whenever its parent becomes key. Withdrawing a layer first
    /// withdraws each layer above it.
    /// It also names the window an alert shows on (`alertParent(over:)`).
    @MainActor
    public final class ModalWindows {
        public enum KeyboardFocus {
            /// The modal stack transfers focus when layers open and close.
            case interactive
            /// The screenshot renderer manages focus during a foreground turn.
            case renderer

            var panelStyle: NSWindow.StyleMask {
                self == .interactive
                    ? [.borderless, .nonactivatingPanel]
                    : [.borderless]
            }
        }

        /// Whether layers fade in and out. A host that captures a layer partway
        /// through turns this off.
        public let animates: Bool
        let keyboardFocus: KeyboardFocus
        /// Where the stack reports a presentation it cannot show.
        private let bugReporter: BugReports

        public init(
            animates: Bool = true,
            keyboardFocus: KeyboardFocus = .interactive,
            bugReporter: BugReports
        ) {
            self.animates = animates
            self.keyboardFocus = keyboardFocus
            self.bugReporter = bugReporter
        }

        private struct Shown {
            let id: UUID
            let panel: NSPanel
            let parent: NSWindow
            let observers: [NSObjectProtocol]
            /// What the panel draws.
            let model: LayerModel
            /// What the panel covers.
            let cover: MacLayer.Cover
        }

        private var shown: [Shown] = []

        /// Each alert that is up, by its replacement group, which the next
        /// alert of the group replaces on whichever window it shows, or by an
        /// id of its own.
        var alertsUp: [UUID: SystemAlert] = [:]

        /// How many calls of `change` are running, one inside another.
        private var changes = 0
        /// What shows again each alert that left a layer during the change
        /// under way.
        private var alertsToShow: [@MainActor () -> Void] = []

        /// The window a layer or alert raised now sits over: `window`, or
        /// when the view that raised it is in none yet the key or main one,
        /// under whatever sheets and layers are open on it.
        private func target(over window: NSWindow?) -> NSWindow? {
            var window =
                window ?? NSApp.keyWindow ?? NSApp.mainWindow
                ?? NSApp.orderedWindows.first { $0.isVisible }
            while let current = window {
                if let sheet = current.attachedSheet {
                    window = sheet
                }
                else if let above = shown.last(where: { $0.parent === current })
                {
                    window = above.panel
                }
                else {
                    break
                }
            }
            return window
        }

        /// Whether a layer or alert raised now over `window` has a window to
        /// sit on.
        func canPresent(over window: NSWindow?) -> Bool {
            target(over: window) != nil
        }

        /// The window an alert raised now from a view in `window` shows on as
        /// a sheet: the top sheet or layer's panel over it, never the window
        /// under a layer, where the layer would cover the alert.
        func alertParent(over window: NSWindow?) -> NSWindow? {
            guard let parent = target(over: window) else {
                reportBug(
                    operation: "show an alert",
                    detail: "there is no window to show it over"
                )
                return nil
            }
            return parent
        }

        /// Creates a clear panel that shows `host` and draws like `parent`.
        private func makePanel(
            showing host: NSView,
            over parent: NSWindow,
            frame: NSRect
        ) -> LayerPanel {
            let panel = LayerPanel(
                contentRect: frame,
                styleMask: keyboardFocus.panelStyle,
                backing: .buffered,
                defer: false
            )
            panel.hidesOnDeactivate = false
            panel.isReleasedWhenClosed = false
            panel.isOpaque = false
            panel.backgroundColor = .clear
            panel.hasShadow = false
            panel.animationBehavior = .none
            panel.appearance = parent.effectiveAppearance
            panel.contentView = host
            return panel
        }

        /// Shows a layer over `window`: a panel over the frame `placement`
        /// names, drawing `model`.
        func presentLayer(
            id: UUID,
            over window: NSWindow?,
            placement: LayerPlacement,
            model: LayerModel
        ) {
            change {
                replaceLayer(
                    id: id,
                    over: window,
                    placement: placement,
                    model: model
                )
            }
        }

        /// Takes down the layer `id` when it is up, and shows it over
        /// `window`.
        private func replaceLayer(
            id: UUID,
            over window: NSWindow?,
            placement: LayerPlacement,
            model: LayerModel
        ) {
            withdraw(id: id)
            guard let parent = target(over: window) else {
                reportBug(
                    operation: "show a layer",
                    detail: "there is no window to show it over"
                )
                return
            }
            guard let frame = placement.frame(over: parent) else {
                reportViewInNoWindow(operation: "show a layer")
                return
            }
            let host = NSHostingView(
                rootView: LayerRoot(model: model, modals: self)
            )
            host.sizingOptions = []
            let panel = makePanel(showing: host, over: parent, frame: frame)
            panel.clip(to: placement.cornerRadius)

            let place: @MainActor () -> Void = {
                [weak self, weak panel, weak parent] in
                guard let self, let panel, let parent else { return }
                guard let frame = placement.frame(over: parent) else {
                    reportViewInNoWindow(operation: "move a layer")
                    withdraw(id: id)
                    return
                }
                panel.setFrame(frame, display: true)
            }
            var observers =
                placeOnChange(of: parent, place: place)
                + [dropWhenClosed(parent: parent, id: id)]
                + [dropWhenSheetEnds(parent: parent, id: id)]
            if keyboardFocus == .interactive {
                observers.append(
                    reclaimKeyFromParent(parent: parent, panel: panel)
                )
            }
            shown.append(
                Shown(
                    id: id,
                    panel: panel,
                    parent: parent,
                    observers: observers,
                    model: model,
                    cover: placement.cover
                )
            )
            // A layer that fades in starts clear.
            host.wantsLayer = true
            Self.setOpacity(model.shown ? 1 : 0, of: host)
            parent.addChildWindow(panel, ordered: .above)
            markTopModal()
            place()
            switch keyboardFocus {
            case .interactive: panel.makeKeyAndOrderFront(nil)
            case .renderer: panel.orderFront(nil)
            }
            if !model.shown {
                model.shown = true
                Self.fade(host, to: 1)
            }
        }

        private static let fadeKey = "fade"

        /// Sets `view`'s own layer to `opacity`, with no animation.
        private static func setOpacity(_ opacity: Float, of view: NSView) {
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            view.layer?.opacity = opacity
            CATransaction.commit()
        }

        /// Fades `view`'s layer from what it shows now to `opacity` in 0.2 s,
        /// which the render server plays, so the app lays out nothing for
        /// each frame, and then runs `completion`.
        private static func fade(
            _ view: NSView?,
            to opacity: Float,
            completion: (@MainActor () -> Void)? = nil
        ) {
            guard let layer = view?.layer else {
                completion?()
                return
            }
            let from = layer.presentation()?.opacity ?? layer.opacity
            commitCountedTransaction {
                let fade = CABasicAnimation(keyPath: "opacity")
                fade.fromValue = from
                fade.toValue = opacity
                fade.duration = 0.2
                fade.timingFunction = CAMediaTimingFunction(
                    name: .easeInEaseOut
                )
                layer.opacity = opacity
                layer.add(fade, forKey: fadeKey)
            } completion: {
                completion?()
            }
        }

        /// Makes the top layer's panel the one modal element of the
        /// accessibility tree: a panel under it is not modal, since a second
        /// modal element hides the one under it from assistive clients.
        private func markTopModal() {
            for (index, entry) in shown.enumerated() {
                let isTop = index == shown.count - 1
                entry.panel.setAccessibilityModal(isTop)
                entry.panel.contentView?.setAccessibilityModal(isTop)
            }
        }

        /// Whether the layer `id` is showing.
        func isShowing(id: UUID) -> Bool {
            shown.contains { $0.id == id }
        }
    }

    // MARK: - Changes to the stack

    extension ModalWindows {
        /// Runs `body`, which takes layers down, shows layers or both. An
        /// alert that leaves a layer it takes down shows again once the
        /// outermost change has run, so it goes over the layers that the
        /// change showed.
        func change<Result>(_ body: () -> Result) -> Result {
            changes += 1
            defer {
                changes -= 1
                if changes == 0 {
                    let due = alertsToShow
                    alertsToShow = []
                    for showAgain in due { showAgain() }
                }
            }
            return body()
        }

        /// Withdraws the layer `id` after the layers above it. In an
        /// interactive stack, `returningKey` allows the next window to take
        /// the keyboard. `closing` is the window whose closing takes the
        /// layer with it, when one does. Returns whether a withdrawn panel had
        /// the keyboard.
        @discardableResult
        func withdraw(
            id: UUID,
            returningKey: Bool = true,
            closing: NSWindow? = nil
        ) -> Bool {
            change {
                takeDown(
                    id: id,
                    returningKey: returningKey,
                    closing: closing
                )
            }
        }

        private func takeDown(
            id: UUID,
            returningKey: Bool,
            closing: NSWindow?
        ) -> Bool {
            guard let index = shown.firstIndex(where: { $0.id == id }) else {
                return false
            }
            var hadKey = false
            let panel = shown[index].panel
            for above in shown.reversed() where above.parent === panel {
                if withdraw(
                    id: above.id,
                    returningKey: returningKey,
                    closing: closing
                ) {
                    hadKey = true
                }
            }
            guard let index = shown.firstIndex(where: { $0.id == id }) else {
                return hadKey
            }
            let entry = shown.remove(at: index)
            entry.observers.forEach(NotificationCenter.default.removeObserver)
            endSheets(on: entry.panel, closing: closing)
            hadKey = hadKey || entry.panel.isKeyWindow
            if entry.model.fades, animates, entry.model.shown {
                // Fade out, then take the panel away: it takes no click or key
                // meanwhile.
                entry.panel.ignoresMouseEvents = true
                let parent = entry.parent
                Self.fade(panel.contentView, to: 0) {
                    parent.removeChildWindow(panel)
                    panel.orderOut(nil)
                    panel.contentView = nil
                }
            }
            else {
                entry.parent.removeChildWindow(entry.panel)
                entry.panel.orderOut(nil)
                // Let go of the face, whose closures hold what presented it.
                entry.panel.contentView = nil
            }
            markTopModal()
            // The keyboard goes back to the window the layer was over.
            if keyboardFocus == .interactive, returningKey, hadKey,
                entry.parent.isVisible
            {
                entry.parent.makeKey()
                return true
            }
            return hadKey
        }

        /// Ends the sheets on `panel`, the panel of a layer that the stack is
        /// taking down, the topmost first, since a sheet can have a sheet of
        /// its own. Each sheet and alert goes with the panel, but an alert
        /// that states a failure shows again, unless the window under the
        /// layer is `closing` too.
        private func endSheets(on panel: NSPanel, closing: NSWindow?) {
            while var sheet = panel.attachedSheet {
                while let above = sheet.attachedSheet { sheet = above }
                if let showAgain = alert(upAs: sheet)?
                    .leaveLayer(closing: closing)
                {
                    alertsToShow.append(showAgain)
                }
                else {
                    sheet.sheetParent?.endSheet(sheet, returnCode: .abort)
                    sheet.orderOut(nil)
                }
            }
        }

        /// The alert that is up as the sheet `window`, when one is.
        func alert(upAs window: NSWindow) -> SystemAlert? {
            alertsUp.values.first { $0.isUp(as: window) }
        }
    }

    extension NSWindow {
        /// The window at the bottom of the sheets this window hangs from:
        /// this window when it hangs from none.
        public var sheetRoot: NSWindow {
            var window = self
            while let parent = window.sheetParent { window = parent }
            return window
        }
    }

    // MARK: - What changes while a layer is up

    extension ModalWindows {
        /// Puts the layer `id` over what it covers now, in the light or dark
        /// appearance its parent has now, after either changed.
        func refreshLayer(id: UUID, placement: LayerPlacement) {
            guard let layer = shown.first(where: { $0.id == id }) else {
                reportBug(
                    operation: "refresh a layer",
                    detail: AppBug(
                        "the layer is not showing",
                        localDetail: "the layer \(id)"
                    )
                )
                return
            }
            guard let frame = placement.frame(over: layer.parent) else {
                reportViewInNoWindow(operation: "refresh a layer")
                withdraw(id: id)
                return
            }
            layer.panel.appearance = layer.parent.effectiveAppearance
            layer.panel.setFrame(frame, display: true)
        }

        private func reportViewInNoWindow(operation: StaticString) {
            reportBug(
                operation: operation,
                detail: "the view it covers is in no window"
            )
        }

        private func reportBug(operation: StaticString, detail: AppBug) {
            logger.reportBug(
                operation: operation,
                detail: detail,
                to: bugReporter
            )
        }
    }

    // MARK: - When a layer's parent goes

    extension ModalWindows {
        /// Withdraws the layer `id` when its parent window closes, since a
        /// closed window gives the keyboard to nothing and a layer over it
        /// would stay in the stack for good.
        private func dropWhenClosed(
            parent: NSWindow,
            id: UUID
        ) -> NSObjectProtocol {
            NotificationCenter.default.addObserver(
                forName: NSWindow.willCloseNotification,
                object: parent,
                queue: .main
            ) { [weak self, weak parent] _ in
                MainActor.assumeIsolated {
                    _ = self?
                        .withdraw(
                            id: id,
                            returningKey: false,
                            closing: parent
                        )
                }
            }
        }

        /// Withdraws the layer `id` when `parent` is a sheet and the window
        /// it hangs from ends it. SwiftUI takes a sheet it dismisses off the
        /// screen without closing it, so a layer over the sheet would stay in
        /// the stack for good. A sheet that leaves the screen while it stays
        /// attached, as when the person minimizes its window, keeps its
        /// layers.
        private func dropWhenSheetEnds(
            parent: NSWindow,
            id: UUID
        ) -> NSObjectProtocol {
            SheetEnd(of: parent) { [weak self] in
                _ = self?.withdraw(id: id, returningKey: false)
            }
        }
    }

    /// Calls `ended` when the window a sheet hangs from ends the sheet. The
    /// watch starts at once for an attached sheet, one that a minimized window
    /// or a hidden app keeps off the screen included. A view can present a
    /// layer over its sheet's window before AppKit attaches the sheet, so for
    /// a window not attached yet the watch starts when AppKit shows it
    /// attached; a window that never hangs from another never calls it.
    @MainActor
    final class SheetEnd: NSObject {
        private let ended: @MainActor () -> Void
        private var shown: NSKeyValueObservation?
        nonisolated(unsafe) private var end: NSObjectProtocol?

        init(of sheet: NSWindow, ended: @escaping @MainActor () -> Void) {
            self.ended = ended
            super.init()
            shown = sheet.observe(\.isVisible, options: [.initial, .new]) {
                [weak self] sheet, change in
                guard change.newValue == true else { return }
                MainActor.assumeIsolated { self?.watch(sheet) }
            }
            if sheet.sheetParent != nil { watch(sheet) }
        }

        deinit {
            if let end { NotificationCenter.default.removeObserver(end) }
        }

        /// Starts watching for the end of `sheet`, once it hangs from a
        /// window.
        private func watch(_ sheet: NSWindow) {
            guard end == nil else { return }
            guard let hungFrom = sheet.sheetParent else {
                // A window that is no sheet, such as the main window, hangs
                // from none; a sheet hangs from its window once AppKit shows
                // it.
                if sheet.isSheet {
                    logger.debug(
                        "Sheet window \(sheet.windowNumber) shows hung from no window; no end to watch"
                    )
                }
                return
            }
            end = NotificationCenter.default.addObserver(
                forName: NSWindow.didEndSheetNotification,
                object: hungFrom,
                queue: .main
            ) { [weak self, weak sheet, weak hungFrom] _ in
                MainActor.assumeIsolated {
                    // The window posts this for each sheet it ends, so the
                    // watch goes on while its own sheet still hangs from the
                    // window.
                    if let sheet, let hungFrom, hungFrom.sheets.contains(sheet)
                    {
                        return
                    }
                    // The sheet no longer hangs here, so what the window
                    // ends from now on is another sheet.
                    self?.stopWatching()
                    self?.ended()
                }
            }
        }

        private func stopWatching() {
            if let end { NotificationCenter.default.removeObserver(end) }
            end = nil
        }
    }

    // MARK: - What the stack shows

    extension ModalWindows {
        /// The panels showing now, the last over the others.
        public var panels: [NSPanel] { shown.map(\.panel) }

        /// What the layer whose panel is `panel` covers: the whole window, or
        /// only the frame of the view that presents it, as the lightbox over
        /// the gallery of the Change cover sheet does.
        public func cover(ofLayer panel: NSPanel) -> MacLayer.Cover {
            guard let entry = shown.first(where: { $0.panel === panel }) else {
                preconditionFailure("The panel is no layer this stack shows")
            }
            return entry.cover
        }

        /// The window under the sheets and layers that `window` is part of:
        /// `window` itself when it is neither.
        func root(of window: NSWindow) -> NSWindow {
            var window = window.sheetRoot
            while let layer = shown.first(where: { $0.panel === window }) {
                window = layer.parent.sheetRoot
            }
            return window
        }

        /// The window each of the panels showing now sits over.
        public func parent(of panel: NSPanel) -> NSWindow? {
            shown.first { $0.panel === panel }?.parent
        }
    }

    extension NSPanel {
        /// Clips the panel at its frame view to corners of `radius`: the
        /// content, and the dimming AppKit adds to the frame view when a sheet
        /// hangs from the panel, which would otherwise cover the square past
        /// the corners of the window under it.
        fileprivate func clip(to radius: CGFloat) {
            guard let frameView = contentView?.superview else {
                preconditionFailure(
                    "A panel shows its content in no frame view"
                )
            }
            frameView.wantsLayer = true
            frameView.layer?.cornerRadius = radius
            frameView.layer?.cornerCurve = .continuous
            frameView.layer?.masksToBounds = true
        }
    }
#endif
