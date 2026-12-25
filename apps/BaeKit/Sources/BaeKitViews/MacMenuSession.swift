import BaeKit
import BaeKitConcurrency

#if canImport(AppKit)
    import AppKit
    import OSLog
    import SwiftUI

    private let menuLog = Logger.bae("menu")

    /// Where a menu opens.
    enum MacMenuPlacement {
        /// Under the anchor, its left edges together.
        case below(anchor: NSRect)
        /// Under the anchor, its right edges together, as a field opens the
        /// menu of the pop-up at its end.
        case underTrailing(anchor: NSRect)
        /// Over the anchor as a pop-up opens: the line `chosen` on the
        /// anchor's line, the words of its lines over the anchor's value.
        case over(anchor: NSRect, chosen: Int?)
        /// Its top left corner at a point, as a context menu opens.
        case at(NSPoint)

        /// The anchor a menu opens under, which it flips above when the
        /// screen has no room below.
        var anchorBelow: NSRect? {
            switch self {
            case .below(let rect), .underTrailing(let rect): rect
            case .over, .at: nil
            }
        }

        /// The point whose display the menu opens on: the anchor's centre,
        /// or the point itself.
        var displayPoint: NSPoint {
            switch self {
            case .below(let rect), .underTrailing(let rect), .over(let rect, _):
                NSPoint(x: rect.midX, y: rect.midY)
            case .at(let point): point
            }
        }

        /// The index of the frame that shows the point the menu opens from,
        /// whatever display the pointer is on.
        func displayIndex(in frames: [NSRect]) -> Int? {
            frames.firstIndex { $0.contains(displayPoint) }
        }
    }

    /// What a menu takes from where it opens: the tone and accent it draws
    /// in, and what the view that opens it installs on its content
    /// (`HostedWork`). Code that draws with AppKit opens a menu from no
    /// SwiftUI view, and its menus install nothing.
    struct MacMenuOrigin {
        let appearance: HostedAppearance
        let hosting: @MainActor (AnyView) -> AnyView

        init(
            appearance: HostedAppearance,
            hosting: @escaping @MainActor (AnyView) -> AnyView
        ) {
            self.appearance = appearance
            self.hosting = hosting
        }
    }

    /// A borderless panel. The root panel can take the keyboard when its
    /// parent does not have it.
    private final class MacMenuPanel: MacTransientPanel {
        /// The panel keeps the frame the menu gave it. Its clear room for
        /// the shadow makes a tall menu's panel taller than the screen's
        /// visible frame, and AppKit would move the face with it.
        override func constrainFrameRect(
            _ frameRect: NSRect,
            to screen: NSScreen?
        ) -> NSRect {
            frameRect
        }
    }

    /// A menu line as VoiceOver reads it.
    private final class MenuItemElement: NSAccessibilityElement {
        nonisolated(unsafe) var press: (@MainActor () -> Void)?
        nonisolated(unsafe) var isHighlighted: (@MainActor () -> Bool)?

        override func accessibilityPerformPress() -> Bool {
            let press = press
            MainActor.assumeIsolated { press?() }
            return true
        }

        override func isAccessibilitySelected() -> Bool {
            let isHighlighted = isHighlighted
            return MainActor.assumeIsolated { isHighlighted?() ?? false }
        }
    }

    /// The panel's content: a menu to VoiceOver, its lines menu items.
    private final class MenuHostingView: NSHostingView<AnyView> {
        var items: [MenuItemElement] = []

        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

        override func isAccessibilityElement() -> Bool { true }

        override func accessibilityRole() -> NSAccessibility.Role? { .menu }

        override func accessibilityChildren() -> [Any]? { items }

        /// The line under a screen point, so a line is what an assistive
        /// technology or a UI test finds there and reaches. Without it the
        /// point answers with the menu, and a UI test calls the line it can
        /// see not hittable.
        override func accessibilityHitTest(_ point: NSPoint) -> Any? {
            items.first { $0.accessibilityFrame().contains(point) }
                ?? super.accessibilityHitTest(point)
        }
    }

    /// Where `position` put a face: its frame, the tallest face its screen
    /// allows and the screen's visible frame.
    private struct FacePlacement {
        let face: NSRect
        let tallest: CGFloat
        let visible: NSRect
    }

    /// One open menu or submenu.
    private struct OpenLevel {
        let model: MacMenuLevel
        let panel: MacMenuPanel
        let host: MenuHostingView
        /// Where the face is, in screen coordinates.
        let placement: FacePlacement
    }

    /// An open bae menu: its panels, the events it listens to while it is
    /// open, and what closes it. One is open at a time.
    ///
    /// The panel is a clear borderless window attached to the window it
    /// opened from, holding bae's face. Keys are read from the event stream
    /// and not from the views' focus, so the arrows, Return, Escape and
    /// typed letters work the moment it opens. A click outside the menu
    /// closes it and goes no further, as NSMenu does; so does bae stopping
    /// being the active app, or a window other than the menu's own taking
    /// the keyboard. A window of its own that resigns the keyboard and takes
    /// it back leaves it open, since the event stream still brings it the
    /// keys.
    @MainActor
    final class MacMenuSession {
        private static var current: MacMenuSession?

        private let parent: NSWindow
        /// The screen a menu goes on when its position is on none.
        private let fallbackScreen: NSScreen
        private let appearance: HostedAppearance
        /// Installs what the content takes from the view that opened the
        /// menu: its window's work counter (`HostedWork`).
        private let hosting: @MainActor (AnyView) -> AnyView
        private let colorScheme: ColorScheme
        private let kind: MacMenuKind
        private var levels: [OpenLevel] = []
        private var eventMonitor: Any?
        private var observers: [NSObjectProtocol] = []
        private var typed = ""
        private var typedAt = Date.distantPast
        private let hoverTask = CancellableTaskSlot()
        /// For each open submenu, the line of its parent that opened it.
        private var openSubmenuRows: [Int] = []
        private let onClose: @MainActor () -> Void

        /// Opens `entries` over `parent`, closing any menu that was open.
        @discardableResult
        static func present(
            _ entries: [MacMenuEntry],
            over parent: NSWindow,
            placement: MacMenuPlacement,
            origin: MacMenuOrigin,
            kind: MacMenuKind,
            onClose: @escaping @MainActor () -> Void = {}
        ) -> MacMenuSession? {
            current?.close(.replaced)
            guard !entries.isEmpty else { return nil }
            // With no screen to draw on, as while displays reconnect, no
            // menu opens.
            guard let screen = parent.screen ?? NSScreen.main else {
                menuLog
                    .warning(
                        "no menu opens over the window \"\(parent.title)\": it and the app have no screen"
                    )
                return nil
            }
            let session = MacMenuSession(
                parent: parent,
                screen: screen,
                origin: origin,
                kind: kind,
                onClose: onClose
            )
            current = session
            session.open(entries, placement: placement)
            return session
        }

        private init(
            parent: NSWindow,
            screen: NSScreen,
            origin: MacMenuOrigin,
            kind: MacMenuKind,
            onClose: @escaping @MainActor () -> Void
        ) {
            self.parent = parent
            self.fallbackScreen = screen
            self.appearance = origin.appearance
            self.hosting = origin.hosting
            self.kind = kind
            self.onClose = onClose
            let match = parent.effectiveAppearance.bestMatch(
                from: [.aqua, .darkAqua]
            )
            self.colorScheme = match == .darkAqua ? .dark : .light
        }

        // MARK: Opening

        private func open(
            _ entries: [MacMenuEntry],
            placement: MacMenuPlacement
        ) {
            var chosen: Int?
            if case .over(_, let line) = placement { chosen = line }
            let level = makeLevel(
                entries,
                placement: placement,
                highlighted: chosen
            )
            levels = [level]
            // The event monitor can read keys while the parent stays key.
            // Taking key status from it would make its views lay out again.
            // A menu opened over an inactive window takes the keyboard itself.
            let takesKeyboard = !parent.isKeyWindow
            menuLog.debug(
                "opened a menu of \(entries.count) lines over window "
                    + "\(parent.windowNumber), its face at \(level.placement.face); "
                    + (takesKeyboard
                        ? "the menu reads its keys, since \(KeyHolder.now)"
                        : "its window reads its keys")
            )
            if chosen != nil { reveal(level: 0) }
            level.panel.show(over: parent, takesKeyboard: takesKeyboard)
            listen()
            // Assistive technologies and UI tests wait for this to know a
            // menu opened, as they do for an NSMenu.
            if let content = level.panel.contentView {
                NSAccessibility.post(
                    element: content,
                    notification: .init(rawValue: "AXMenuOpened")
                )
            }
        }

        /// A panel for `entries`, laid out at its size with the line
        /// `highlighted` lit, so that its face lays out once as it opens.
        private func makeLevel(
            _ entries: [MacMenuEntry],
            placement: MacMenuPlacement,
            highlighted: Int?
        ) -> OpenLevel {
            let model = MacMenuLevel(entries: entries, highlighted: highlighted)
            let index = levels.count
            let content = MacMenuPanelContent(
                level: model,
                kind: kind,
                appearance: appearance,
                colorScheme: colorScheme,
                hover: { [weak self] row, inside in
                    self?.hovered(row, inside: inside, level: index)
                },
                pick: { [weak self] row in
                    self?.pick(row, level: index)
                }
            )
            let host = MenuHostingView(rootView: hosting(AnyView(content)))
            // The content goes in its panel before it is measured, so that it
            // is measured where it draws.
            let panel = MacMenuPanel(
                contentRect: .zero,
                styleMask: [.borderless, .nonactivatingPanel],
                backing: .buffered,
                defer: false
            )
            panel.isReleasedWhenClosed = false
            panel.isOpaque = false
            panel.backgroundColor = .clear
            panel.hasShadow = false
            panel.animationBehavior = .none
            panel.appearance = parent.effectiveAppearance
            panel.contentView = host
            let room = MacMenuMetrics.shadowRoom
            let fitting = host.fittingSize
            // A window is on whole points.
            let size = NSSize(
                width: fitting.width.rounded(.up) - 2 * room,
                height: MacMenuMetrics.faceHeight(of: entries)
            )
            let placed = position(
                size,
                placement: placement,
                entries: entries
            )
            let face = placed.face
            model.scrollingHeight = MacMenuMetrics.scrollingHeight(
                of: entries,
                tallest: placed.tallest
            )
            panel.setFrame(face.insetBy(dx: -room, dy: -room), display: false)
            host.frame = NSRect(origin: .zero, size: panel.frame.size)
            // The content lays out at the panel's size now, as the menu
            // opens, and not on the next turn when the panel first draws.
            host.layoutSubtreeIfNeeded()
            host.items = accessibilityItems(
                entries,
                size: face.size,
                level: index,
                host: host,
                model: model
            )
            return OpenLevel(
                model: model,
                panel: panel,
                host: host,
                placement: placed
            )
        }

        /// The face's frame in screen coordinates, kept on the screen, with
        /// the tallest face the screen allows. A face taller than the
        /// screen's visible frame is cut to fit it, and scrolls its lines.
        private func position(
            _ fullSize: NSSize,
            placement: MacMenuPlacement,
            entries: [MacMenuEntry]
        ) -> FacePlacement {
            let screens = NSScreen.screens
            let screen =
                placement.displayIndex(in: screens.map(\.frame))
                .map {
                    screens[$0]
                } ?? parent.screen ?? fallbackScreen
            let visible = screen.visibleFrame
            let (face, tallest) = Self.face(
                fullSize,
                placement: placement,
                entries: entries,
                visible: visible
            )
            return FacePlacement(face: face, tallest: tallest, visible: visible)
        }

        private func accessibilityItems(
            _ entries: [MacMenuEntry],
            size: NSSize,
            level: Int,
            host: NSView,
            model: MacMenuLevel
        ) -> [MenuItemElement] {
            let room = MacMenuMetrics.shadowRoom
            let frames = MacMenuMetrics.frames(of: entries, width: size.width)
            var elements: [MenuItemElement] = []
            for (index, entry) in entries.enumerated() {
                guard let title = entry.title else { continue }
                let element = MenuItemElement()
                element.setAccessibilityRole(.menuItem)
                element.setAccessibilityLabel(title)
                element.setAccessibilityParent(host)
                if case .item(let item) = entry {
                    element.setAccessibilityEnabled(!item.isDisabled)
                    if item.isChecked { element.setAccessibilityValue(1) }
                    // The value says whether the line is checked, so the
                    // line under the title is the help.
                    if case .text(let words) = item.detail {
                        element.setAccessibilityHelp(words)
                    }
                }
                let frame = frames[index]
                // AppKit reads an element's frame in its parent's space with
                // y going up, though the hosting view is flipped: measured
                // from the top, each line would sit where the menu draws
                // another line, and a click on it would pick that one.
                element.setAccessibilityFrameInParentSpace(
                    NSRect(
                        x: room + frame.minX,
                        y: room + size.height
                            - (frame.maxY - model.scrollOffset),
                        width: frame.width,
                        height: frame.height
                    )
                )
                element.press = { [weak self] in
                    self?.pick(index, level: level)
                }
                element.isHighlighted = { [weak model] in
                    model?.highlighted == index
                }
                elements.append(element)
            }
            return elements
        }
    }

    extension MacMenuSession {
        /// The face's frame on a display with `visible` as its visible
        /// frame, its corner on whole points, with the tallest face that
        /// display allows.
        static func face(
            _ fullSize: NSSize,
            placement: MacMenuPlacement,
            entries: [MacMenuEntry],
            visible: NSRect
        ) -> (face: NSRect, tallest: CGFloat) {
            func originFor(height: CGFloat) -> NSPoint {
                switch placement {
                case .below(let rect):
                    return NSPoint(x: rect.minX, y: rect.minY - 2 - height)
                case .underTrailing(let rect):
                    return NSPoint(
                        x: rect.maxX - fullSize.width,
                        y: rect.minY - ThemeSpace.inline - height
                    )
                case .over(let rect, let chosen):
                    let frames = MacMenuMetrics.frames(
                        of: entries,
                        width: fullSize.width
                    )
                    let down = chosen.map { frames[$0].midY } ?? 0
                    return NSPoint(
                        x: rect.minX - MacMenuMetrics.wordsInset,
                        y: rect.midY + down - height
                    )
                case .at(let point):
                    return NSPoint(x: point.x, y: point.y - height)
                }
            }
            var size = fullSize
            let tallest = MacMenuMetrics.tallestFace(onScreenOf: visible.height)
            size.height = MacMenuMetrics.faceHeight(
                of: entries,
                tallest: tallest
            )
            var origin = originFor(height: size.height)
            // Flip above the anchor, or up from the point, when there is no
            // room below.
            if origin.y < visible.minY, let rect = placement.anchorBelow {
                let above = rect.maxY + 2
                if above + size.height <= visible.maxY { origin.y = above }
            }
            else if origin.y < visible.minY, case .at(let point) = placement {
                origin.y = point.y
            }
            let margin = MacMenuMetrics.screenMargin
            origin.x = min(origin.x, visible.maxX - size.width - margin)
            origin.x = max(origin.x, visible.minX + margin)
            origin.y = min(origin.y, visible.maxY - size.height - margin)
            origin.y = max(origin.y, visible.minY + margin)
            // AppKit puts a window on whole points and widens it to cover a
            // half point, which would make the panel wider than its face.
            origin.x = origin.x.rounded()
            origin.y = origin.y.rounded()
            return (NSRect(origin: origin, size: size), tallest)
        }

        /// Whether this menu is the one open.
        var isOpen: Bool { Self.current === self }

        /// Shows `entries` in place of the menu's own lines while it is
        /// open, the highlight where it was; the menu's top stays put and
        /// its height follows.
        func update(_ entries: [MacMenuEntry]) {
            guard isOpen, let level = levels.first else { return }
            closeLevels(after: 0)
            level.model.entries = entries
            if level.model.highlighted.map({ $0 >= entries.count }) ?? false {
                level.model.highlighted = nil
            }
            let height = MacMenuMetrics.faceHeight(
                of: entries,
                tallest: level.placement.tallest
            )
            level.model.scrollingHeight = MacMenuMetrics.scrollingHeight(
                of: entries,
                tallest: level.placement.tallest
            )
            level.model.scrollOffset = MacMenuMetrics.clampedScroll(
                level.model.scrollOffset,
                of: entries,
                faceHeight: height
            )
            var face = level.placement.face
            face.origin.y += face.height - height
            face.size.height = height
            let room = MacMenuMetrics.shadowRoom
            level.panel.setFrame(
                face.insetBy(dx: -room, dy: -room),
                display: true
            )
            level.host.frame = NSRect(
                origin: .zero,
                size: level.panel.frame.size
            )
            let resized = OpenLevel(
                model: level.model,
                panel: level.panel,
                host: level.host,
                placement: FacePlacement(
                    face: face,
                    tallest: level.placement.tallest,
                    visible: level.placement.visible
                )
            )
            levels[0] = resized
            refreshAccessibilityItems(resized, level: 0)
        }

        // MARK: Listening

        private func listen() {
            eventMonitor = NSEvent.addLocalMonitorForEvents(
                matching: [
                    .keyDown, .leftMouseDown, .rightMouseDown, .otherMouseDown,
                    .scrollWheel,
                ]
            ) { [weak self] event in
                guard let self else { return event }
                nonisolated(unsafe) var result: NSEvent?
                nonisolated(unsafe) let incoming = event
                MainActor.assumeIsolated { result = self.handle(incoming) }
                return result
            }
            observers.append(
                NotificationCenter.default.addObserver(
                    forName: NSApplication.didResignActiveNotification,
                    object: NSApp,
                    queue: .main
                ) { [weak self] _ in
                    MainActor.assumeIsolated {
                        self?.close(.appResignedActive(KeyHolder.now))
                    }
                }
            )
            observers.append(
                NotificationCenter.default.addObserver(
                    forName: NSWindow.didBecomeKeyNotification,
                    object: nil,
                    queue: .main
                ) { [weak self] note in
                    nonisolated(unsafe) let window = note.object as? NSWindow
                    MainActor.assumeIsolated {
                        guard let self, let window, !self.isOwn(window) else {
                            return
                        }
                        self.close(
                            .anotherWindowBecameKey(
                                "\(type(of: window)) \(window.windowNumber)"
                            )
                        )
                    }
                }
            )
            close(
                on: NSWindow.willMiniaturizeNotification,
                of: parent,
                .parentMiniaturizing
            )
            close(on: NSWindow.didMoveNotification, of: parent, .parentMoved)
            close(
                on: NSWindow.didResizeNotification,
                of: parent,
                .parentResized
            )
            close(
                on: NSWindow.willCloseNotification,
                of: parent,
                .parentClosing
            )
        }

        /// Whether `window` is the menu's parent or one of its panels.
        private func isOwn(_ window: NSWindow) -> Bool {
            window === parent || levels.contains { $0.panel === window }
        }

        /// Closes the menu once `window` posts `name`, for the reason
        /// `closing` gives when the notification arrives.
        private func close(
            on name: NSNotification.Name,
            of window: NSWindow,
            _ closing: @autoclosure @escaping @MainActor () -> Closing
        ) {
            observers.append(
                NotificationCenter.default.addObserver(
                    forName: name,
                    object: window,
                    queue: .main
                ) { [weak self] _ in
                    MainActor.assumeIsolated { self?.close(closing()) }
                }
            )
        }

        private func handle(_ event: NSEvent) -> NSEvent? {
            if event.type == .keyDown {
                if event.modifierFlags.contains(.command) { return event }
                key(event)
                return nil
            }
            if event.type == .scrollWheel {
                return scroll(event) ? nil : event
            }
            // A click anywhere outside the menus' faces closes it, and goes
            // no further.
            let screenPoint = event.screenPoint
            if levels.contains(where: {
                $0.placement.face.contains(screenPoint)
            }) {
                return event
            }
            close(.clickOutside(screenPoint))
            return nil
        }

        // MARK: Keys

        private func key(_ event: NSEvent) {
            guard let level = levels.last else { return }
            let model = level.model
            defer { reveal(level: levels.count - 1) }
            switch event.keyCode {
            case 126: move(model, by: -1)
            case 125: move(model, by: 1)
            case 36, 76: activate(model, level: levels.count - 1)
            case 49 where typed.isEmpty:
                activate(model, level: levels.count - 1)
            case 53: close(.escape)
            case 124:
                if let row = model.highlighted,
                    case .submenu = model.entries[row]
                {
                    openSubmenu(row, level: levels.count - 1)
                }
            case 123:
                if levels.count > 1 { closeLevels(after: levels.count - 2) }
            case 115: highlight(model, first: true)
            case 119: highlight(model, first: false)
            default:
                if let characters = event.characters, !characters.isEmpty,
                    !event.modifierFlags.contains(.control)
                {
                    typeToSelect(characters, in: model)
                }
            }
        }

        /// Scrolls level `index` so its highlighted line shows, and moves the
        /// lines' accessibility frames with it.
        private func reveal(level index: Int) {
            guard levels.indices.contains(index) else { return }
            let level = levels[index]
            let model = level.model
            if let row = model.highlighted, model.scrollingHeight != nil {
                model.scrollOffset = MacMenuMetrics.scroll(
                    toShow: row,
                    of: model.entries,
                    faceHeight: level.placement.face.height,
                    from: model.scrollOffset
                )
            }
            refreshAccessibilityItems(level, level: index)
        }

        /// Gives VoiceOver the lines of `level`, the one at `index` in
        /// `levels`, where the face draws them.
        private func refreshAccessibilityItems(
            _ level: OpenLevel,
            level index: Int
        ) {
            level.host.items = accessibilityItems(
                level.model.entries,
                size: level.placement.face.size,
                level: index,
                host: level.host,
                model: level.model
            )
        }

        /// Scrolls the face under the pointer by a wheel or trackpad event;
        /// false when the pointer is on no scrolling face.
        private func scroll(_ event: NSEvent) -> Bool {
            let point = NSEvent.mouseLocation
            guard
                let index = levels.lastIndex(where: {
                    $0.placement.face.contains(point)
                }
                ),
                levels[index].model.scrollingHeight != nil
            else { return false }
            let level = levels[index]
            // Scrolling content down is a positive delta; a wheel's notches
            // count lines.
            let delta =
                event.hasPreciseScrollingDeltas
                ? event.scrollingDeltaY
                : event.scrollingDeltaY * MacMenuMetrics.itemHeight
            level.model.scrollOffset = MacMenuMetrics.clampedScroll(
                level.model.scrollOffset - delta,
                of: level.model.entries,
                faceHeight: level.placement.face.height
            )
            refreshAccessibilityItems(level, level: index)
            return true
        }

        private func move(_ model: MacMenuLevel, by step: Int) {
            let count = model.entries.count
            var index = model.highlighted ?? (step > 0 ? -1 : count)
            for _ in 0..<count {
                index = (index + step + count) % count
                if model.entries[index].isChoosable {
                    model.highlighted = index
                    return
                }
            }
        }

        private func highlight(_ model: MacMenuLevel, first: Bool) {
            let indices = model.entries.indices.filter {
                model.entries[$0].isChoosable
            }
            model.highlighted = first ? indices.first : indices.last
        }

        private func activate(_ model: MacMenuLevel, level: Int) {
            guard let row = model.highlighted else { return }
            pick(row, level: level)
        }

        private func typeToSelect(_ characters: String, in model: MacMenuLevel)
        {
            if Date().timeIntervalSince(typedAt) > 1 { typed = "" }
            typedAt = Date()
            typed += characters.lowercased()
            let match = model.entries.indices.first { index in
                model.entries[index].isChoosable
                    && (model.entries[index].title ?? "").lowercased()
                        .hasPrefix(typed)
            }
            if let match { model.highlighted = match }
        }

        // MARK: Picking and submenus

        private func pick(_ row: Int, level: Int) {
            guard level < levels.count else { return }
            switch levels[level].model.entries[row] {
            case .item(let item):
                guard !item.isDisabled else { return }
                close(.picked(item.title))
                item.action()
            case .submenu:
                openSubmenu(row, level: level)
            case .divider, .header, .note:
                break
            }
        }

        private func hovered(_ row: Int, inside: Bool, level: Int) {
            guard level < levels.count else { return }
            let model = levels[level].model
            guard inside else {
                if model.highlighted == row, !isOpenSubmenu(row, of: level) {
                    model.highlighted = nil
                }
                return
            }
            guard model.entries[row].isChoosable else { return }
            model.highlighted = row
            hoverTask.cancel()
            if case .submenu = model.entries[row] {
                if !isOpenSubmenu(row, of: level) {
                    hoverTask.replace { [weak self] in
                        try? await Task.sleep(for: .milliseconds(180))
                        guard !Task.isCancelled else { return }
                        self?.openSubmenu(row, level: level)
                    }
                }
            }
            else {
                closeLevels(after: level)
            }
        }

        private func isOpenSubmenu(_ row: Int, of level: Int) -> Bool {
            levels.count > level + 1 && openSubmenuRows[level] == row
        }

        private func openSubmenu(_ row: Int, level: Int) {
            guard level < levels.count,
                case .submenu(_, let entries, _) = levels[level].model
                    .entries[row]
            else { return }
            closeLevels(after: level)
            let parentLevel = levels[level]
            let frames = MacMenuMetrics.frames(
                of: parentLevel.model.entries,
                width: parentLevel.placement.face.width
            )
            let rowFrame = frames[row]
            // The submenu's first line sits level with the row, its face
            // overlapping the parent's edge by a few points.
            let top =
                parentLevel.placement.face.maxY
                - (rowFrame.minY - parentLevel.model.scrollOffset)
                + MacMenuMetrics.padding
            let anchor = NSRect(
                x: parentLevel.placement.face.maxX - 4,
                y: top - MacMenuMetrics.itemHeight,
                width: 0,
                height: MacMenuMetrics.itemHeight
            )
            let next = makeLevel(
                entries,
                placement: .at(NSPoint(x: anchor.minX, y: top)),
                highlighted: entries.firstIndex { $0.isChoosable }
            )
            // Open to the left when there is no room on the right.
            let placed = flippedIfCrowded(next, parentLevel: parentLevel)
            levels.append(placed)
            openSubmenuRows.append(row)
            if openSubmenuRows.count > levels.count - 1 {
                openSubmenuRows = Array(
                    openSubmenuRows.suffix(levels.count - 1)
                )
            }
            reveal(level: levels.count - 1)
            placed.panel.show(over: parent, takesKeyboard: false)
        }

        private func flippedIfCrowded(
            _ level: OpenLevel,
            parentLevel: OpenLevel
        ) -> OpenLevel {
            let visible = level.placement.visible
            guard
                level.placement.face.maxX > visible.maxX - 4
                    || level.placement.face.minX < parentLevel.placement.face
                        .maxX - 8
            else { return level }
            let room = MacMenuMetrics.shadowRoom
            let face = NSRect(
                x: parentLevel.placement.face.minX - level.placement.face.width
                    + 4,
                y: level.placement.face.minY,
                width: level.placement.face.width,
                height: level.placement.face.height
            )
            level.panel.setFrame(
                face.insetBy(dx: -room, dy: -room),
                display: true
            )
            return OpenLevel(
                model: level.model,
                panel: level.panel,
                host: level.host,
                placement: FacePlacement(
                    face: face,
                    tallest: level.placement.tallest,
                    visible: level.placement.visible
                )
            )
        }

        private func closeLevels(after index: Int) {
            hoverTask.cancel()
            while levels.count > index + 1 {
                let level = levels.removeLast()
                dismiss(level)
            }
            openSubmenuRows = Array(openSubmenuRows.prefix(index))
        }

        private func dismiss(_ level: OpenLevel) {
            parent.removeChildWindow(level.panel)
            level.panel.orderOut(nil)
            level.panel.contentView = nil
        }

        // MARK: Closing

        func close(_ closing: Closing) {
            guard Self.current === self else { return }
            Self.current = nil
            menuLog.debug("closed the menu: \(closing)")
            hoverTask.cancel()
            if let eventMonitor { NSEvent.removeMonitor(eventMonitor) }
            eventMonitor = nil
            for observer in observers {
                NotificationCenter.default.removeObserver(observer)
            }
            observers = []
            let hadKey = levels.first?.panel.isKeyWindow == true
            if let content = levels.first?.panel.contentView {
                NSAccessibility.post(
                    element: content,
                    notification: .init(rawValue: "AXMenuClosed")
                )
            }
            for level in levels.reversed() { dismiss(level) }
            levels = []
            if hadKey, parent.isVisible, NSApp.isActive {
                parent.makeKey()
            }
            onClose()
        }
    }

    extension MacMenuSession {
        /// Why a menu closed, which the menu's log line names.
        enum Closing: CustomStringConvertible {
            /// The person picked one of its lines.
            case picked(String)
            case escape
            /// A click outside its faces, at a point on the screen.
            case clickOutside(NSPoint)
            /// Another menu opened in its place.
            case replaced
            /// bae stopped being the active app, with what held the keys
            /// then.
            case appResignedActive(KeyHolder)
            /// A window other than the menu's parent and panels became key,
            /// named by its type and number.
            case anotherWindowBecameKey(String)
            case parentMiniaturizing
            case parentMoved
            case parentResized
            case parentClosing
            /// The code that opened it closed it.
            case byOpener

            var description: String {
                switch self {
                case .picked(let title): "the line \(title) was picked"
                case .escape: "Escape was pressed"
                case .clickOutside(let point):
                    "a click at \(point.x), \(point.y) landed outside it"
                case .replaced: "another menu opened"
                case .appResignedActive(let holder):
                    "bae stopped being active; \(holder)"
                case .anotherWindowBecameKey(let window):
                    "the window \(window) became key"
                case .parentMiniaturizing: "its window minimized"
                case .parentMoved: "its window moved"
                case .parentResized: "its window resized"
                case .parentClosing: "its window closed"
                case .byOpener: "the code that opened it closed it"
                }
            }
        }

        /// Whether bae was active, and which of its windows was key, as a
        /// menu's open and close logs read them.
        struct KeyHolder: CustomStringConvertible {
            let appIsActive: Bool
            let keyWindow: String?

            /// What holds the keys now.
            @MainActor
            static var now: KeyHolder {
                KeyHolder(
                    appIsActive: NSApp.isActive,
                    keyWindow: NSApp.keyWindow.map {
                        "\(type(of: $0)) \($0.windowNumber)"
                    }
                )
            }

            var description: String {
                "bae was \(appIsActive ? "active" : "inactive"), and its key window was \(keyWindow ?? "none")"
            }
        }
    }

    extension NSEvent {
        /// Where the event happened on the screen: a click's point, which
        /// the pointer may have left by the time the app handles the click.
        var screenPoint: NSPoint {
            window?.convertPoint(toScreen: locationInWindow) ?? locationInWindow
        }
    }
#endif
