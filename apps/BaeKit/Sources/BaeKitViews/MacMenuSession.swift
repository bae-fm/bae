import BaeKit
import BaeKitConcurrency

#if canImport(AppKit)
    import AppKit
    import OSLog
    import SwiftUI

    private let menuLog = Logger.bae("menu")

    /// A borderless panel. The root panel can take the keyboard when its
    /// parent does not have it.
    class MacMenuPanel: MacTransientPanel {
        /// An empty borderless panel that does not activate the app.
        convenience init() {
            self.init(
                contentRect: .zero,
                styleMask: [.borderless, .nonactivatingPanel],
                backing: .buffered,
                defer: false
            )
        }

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
            guard let press else { return false }
            MainActor.assumeIsolated { press() }
            return true
        }

        override func isAccessibilitySelected() -> Bool {
            let isHighlighted = isHighlighted
            return MainActor.assumeIsolated { isHighlighted?() ?? false }
        }
    }

    /// The panel's content: a menu to VoiceOver, its lines menu items and
    /// its notes static text.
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
        /// Whether the face keeps its right edge, not its left one, as its
        /// width changes: the edge beside what it opened from.
        let keepsRight: Bool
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
    public final class MacMenuSession {
        /// How the person reached a line: with the pointer, or with the keys
        /// or a screen reader. A submenu highlights its first line when it
        /// opens from the second.
        private enum Reach {
            case pointer
            case keys
        }

        private static var current: MacMenuSession?

        /// Whether a menu is open. An open menu takes each press outside its
        /// faces: the press closes the menu and goes no further, so a monitor
        /// of outside clicks that sees such a press first leaves it alone.
        public static var takesOutsidePresses: Bool { current != nil }

        private let parent: NSWindow
        /// The screen a menu goes on when its position is on none.
        private let fallbackScreen: NSScreen
        private let appearance: HostedAppearance
        private let layoutDirection: LayoutDirection
        /// Measures how long the pointer rests on a submenu's line.
        private let clock: DebounceClock
        /// Installs what the content takes from the view that opened the
        /// menu: its window's work counter (`HostedWork`).
        private let hosting: @MainActor (AnyView) -> AnyView
        /// Makes the panel of each level.
        private let newPanel: @MainActor () -> MacMenuPanel
        private let colorScheme: ColorScheme
        private let kind: MacMenuKind
        private var levels: [OpenLevel] = []
        private var eventMonitor: Any?
        private var observers: [NSObjectProtocol] = []
        private var typed = ""
        /// When the last of `typed` was pressed, as its key event says.
        private var typedAt: TimeInterval = 0
        /// The wait that opens the submenu of the line the pointer rests on.
        let hoverTask = CancellableTaskSlot()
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
            panel: @escaping @MainActor () -> MacMenuPanel = {
                MacMenuPanel()
            },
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
                panel: panel,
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
            panel: @escaping @MainActor () -> MacMenuPanel,
            kind: MacMenuKind,
            onClose: @escaping @MainActor () -> Void
        ) {
            self.parent = parent
            self.fallbackScreen = screen
            self.appearance = origin.appearance
            self.layoutDirection = origin.layoutDirection
            self.clock = origin.clock
            self.hosting = origin.hosting
            self.kind = kind
            self.newPanel = panel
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
                layoutDirection: layoutDirection,
                hover: { [weak self] row, inside in
                    self?.hovered(row, inside: inside, level: index)
                },
                pick: { [weak self] row in
                    self?.pick(row, level: index, by: .pointer)
                }
            )
            let host = MenuHostingView(rootView: hosting(AnyView(content)))
            // The content goes in its panel before it is measured, so that it
            // is measured where it draws.
            let panel = makePanel(around: host)
            let room = MacMenuMetrics.shadowRoom
            let size = NSSize(
                width: Self.faceWidth(of: host),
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

        /// A clear panel around `host`, in the parent's appearance.
        private func makePanel(around host: MenuHostingView) -> MacMenuPanel {
            let panel = newPanel()
            panel.isReleasedWhenClosed = false
            panel.isOpaque = false
            panel.backgroundColor = .clear
            panel.hasShadow = false
            panel.animationBehavior = .none
            panel.appearance = parent.effectiveAppearance
            panel.contentView = host
            return panel
        }

        /// How wide the face in `host` is for the lines it has.
        private static func faceWidth(of host: MenuHostingView) -> CGFloat {
            // A window is on whole points.
            host.fittingSize.width.rounded(.up)
                - 2 * MacMenuMetrics.shadowRoom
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
                visible: visible,
                layoutDirection: layoutDirection
            )
            var opensFromTrailing = false
            if case .underTrailing = placement { opensFromTrailing = true }
            return FacePlacement(
                face: face,
                tallest: tallest,
                visible: visible,
                keepsRight: (layoutDirection == .rightToLeft)
                    != opensFromTrailing
            )
        }

    }

    extension MacMenuSession {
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
                // A note is read as the text it is; a divider and a header
                // are not read.
                let title: String
                let role: NSAccessibility.Role
                if case .note(let words) = entry {
                    (title, role) = (words, .staticText)
                }
                else if let own = entry.title {
                    (title, role) = (own, .menuItem)
                }
                else {
                    continue
                }
                let element = MenuItemElement()
                element.setAccessibilityRole(role)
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
                if case .submenu(let submenu) = entry,
                    let accessory = submenu.accessory
                {
                    element.setAccessibilityValue(accessory.spokenText)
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
                // A note has nothing to press.
                if role == .menuItem {
                    element.press = { [weak self] in
                        self?.pick(index, level: level, by: .keys)
                    }
                }
                element.isHighlighted = { [weak model] in
                    model?.highlighted == index
                }
                elements.append(element)
            }
            return elements
        }

        /// Whether this menu is the one open.
        var isOpen: Bool { Self.current === self }

        /// Shows `entries` in place of the menu's own lines while it is
        /// open. An open submenu stays open while its line is among them,
        /// with that line's new entries, and each highlight stays on its
        /// line.
        func update(_ entries: [MacMenuEntry]) {
            guard isOpen, !levels.isEmpty else { return }
            // A submenu about to open is of a line the new entries may move.
            hoverTask.cancel()
            show(entries, level: 0)
        }

        /// Shows `entries` in the level at `index`, and in each submenu open
        /// under it the new entries of its line.
        private func show(_ entries: [MacMenuEntry], level index: Int) {
            let model = levels[index].model
            let openID =
                levels.count > index + 1
                ? model.entries[openSubmenuRows[index]].id : nil
            // Lines that arrive in place of the highlighted one, and offer no
            // choice yet, pass the highlight on to the first choice after them.
            if model.highlighted != nil,
                !entries.contains(where: \.isChoosable)
            {
                model.awaitsFirst = true
            }
            model.highlighted = model.highlighted.flatMap { row in
                let id = model.entries[row].id
                return entries.firstIndex { $0.id == id && $0.isChoosable }
            }
            model.take(entries)
            let awaitedFirst = model.awaitsFirst
            if awaitedFirst { highlight(model, first: true) }
            resize(level: index)
            if awaitedFirst { reveal(level: index) }
            guard let openID else { return }
            for (row, entry) in entries.enumerated() {
                if case .submenu(let submenu) = entry, submenu.id == openID {
                    openSubmenuRows[index] = row
                    show(submenu.content, level: index + 1)
                    return
                }
            }
            closeLevels(after: index)
        }

        /// Gives the level at `index` the size its lines need now. Its top
        /// and the edge beside what it opened from stay where they are,
        /// unless the face would leave the screen.
        private func resize(level index: Int) {
            let level = levels[index]
            let entries = level.model.entries
            let tallest = level.placement.tallest
            let height = MacMenuMetrics.faceHeight(
                of: entries,
                tallest: tallest
            )
            level.model.scrollingHeight = MacMenuMetrics.scrollingHeight(
                of: entries,
                tallest: tallest
            )
            level.model.scrollOffset = MacMenuMetrics.clampedScroll(
                level.model.scrollOffset,
                of: entries,
                faceHeight: height
            )
            level.host.layoutSubtreeIfNeeded()
            let width = Self.faceWidth(of: level.host)
            var face = level.placement.face
            if level.placement.keepsRight {
                face.origin.x += face.width - width
            }
            face.origin.y += face.height - height
            face.size = NSSize(width: width, height: height)
            face = Self.kept(face, on: level.placement.visible)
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
                    tallest: tallest,
                    visible: level.placement.visible,
                    keepsRight: level.placement.keepsRight
                )
            )
            levels[index] = resized
            refreshAccessibilityItems(resized, level: index)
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
                    let window = note.object as? NSWindow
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
            // A key ends the pointer's wait to open a submenu.
            hoverTask.cancel()
            // The arrow toward a submenu's side opens it, and the other one
            // closes it.
            let rightToLeft = layoutDirection == .rightToLeft
            let openKey: UInt16 = rightToLeft ? 123 : 124
            let closeKey: UInt16 = rightToLeft ? 124 : 123
            // A pause longer than a second ends the typed letters.
            if event.timestamp - typedAt > 1 { typed = "" }
            defer { reveal(level: levels.count - 1) }
            switch event.keyCode {
            case 126: move(model, by: -1)
            case 125: move(model, by: 1)
            case 36, 76: activate(model, level: levels.count - 1)
            case 49 where typed.isEmpty:
                activate(model, level: levels.count - 1)
            case 53: close(.escape)
            case openKey:
                if let row = model.highlighted {
                    if case .submenu = model.entries[row] {
                        openSubmenu(row, level: levels.count - 1, by: .keys)
                    }
                }
                else if levels.count > 1 {
                    highlight(model, first: true)
                }
            case closeKey:
                if levels.count > 1 { closeLevels(after: levels.count - 2) }
            case 115: highlight(model, first: true)
            case 119: highlight(model, first: false)
            default:
                if let characters = event.characters, !characters.isEmpty,
                    !event.modifierFlags.contains(.control)
                {
                    typedAt = event.timestamp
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
            model.awaitsFirst = first && indices.isEmpty
        }

        /// Picks the highlighted line, or highlights the first line of a
        /// submenu that has none, as one the pointer opened.
        private func activate(_ model: MacMenuLevel, level: Int) {
            if let row = model.highlighted {
                pick(row, level: level, by: .keys)
            }
            else if level > 0 {
                highlight(model, first: true)
            }
        }

        private func typeToSelect(_ characters: String, in model: MacMenuLevel)
        {
            typed += characters.lowercased()
            let match = model.entries.indices.first { index in
                model.entries[index].isChoosable
                    && (model.entries[index].title ?? "").lowercased()
                        .hasPrefix(typed)
            }
            if let match { model.highlighted = match }
        }

        // MARK: Picking and submenus

        private func pick(_ row: Int, level: Int, by reach: Reach) {
            guard level < levels.count else { return }
            switch levels[level].model.entries[row] {
            case .item(let item):
                guard !item.isDisabled else { return }
                close(.picked(item.title))
                item.action()
            case .submenu:
                openSubmenu(row, level: level, by: reach)
            case .divider, .header, .note:
                break
            }
        }

        /// The pointer came onto line `row` of level `level`, or left it.
        func hovered(_ row: Int, inside: Bool, level: Int) {
            guard level < levels.count else { return }
            let model = levels[level].model
            guard inside else {
                if model.highlighted == row, !isOpenSubmenu(row, of: level) {
                    model.highlighted = nil
                    hoverTask.cancel()
                }
                return
            }
            guard model.entries[row].isChoosable else { return }
            model.highlighted = row
            hoverTask.cancel()
            if case .submenu = model.entries[row] {
                if !isOpenSubmenu(row, of: level) {
                    hoverTask.replace { [weak self, clock] in
                        try? await clock.sleep(for: .milliseconds(180))
                        guard !Task.isCancelled else { return }
                        self?.openSubmenu(row, level: level, by: .pointer)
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

        private func openSubmenu(_ row: Int, level: Int, by reach: Reach) {
            guard level < levels.count,
                case .submenu(let submenu) = levels[level].model.entries[row]
            else { return }
            let entries = submenu.content
            closeLevels(after: level)
            let parentLevel = levels[level]
            let frames = MacMenuMetrics.frames(
                of: parentLevel.model.entries,
                width: parentLevel.placement.face.width
            )
            let rowFrame = frames[row]
            // The submenu's first line sits level with the row, its face
            // overlapping the parent's trailing edge by a few points.
            let parentFace = parentLevel.placement.face
            let top =
                parentFace.maxY
                - (rowFrame.minY - parentLevel.model.scrollOffset)
                + MacMenuMetrics.padding
            let edge =
                layoutDirection == .rightToLeft
                ? parentFace.minX + 4 : parentFace.maxX - 4
            let first = entries.firstIndex { $0.isChoosable }
            let next = makeLevel(
                entries,
                placement: .at(NSPoint(x: edge, y: top)),
                highlighted: reach == .keys ? first : nil
            )
            next.model.awaitsFirst = reach == .keys && first == nil
            // Open on the leading side when there is no room on the
            // trailing one.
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
            submenu.opened?()
        }

        private func flippedIfCrowded(
            _ level: OpenLevel,
            parentLevel: OpenLevel
        ) -> OpenLevel {
            let visible = level.placement.visible
            let crowdedFace = level.placement.face
            let parentFace = parentLevel.placement.face
            // Crowded: past the screen's trailing side, or moved back over
            // its parent to stay on the screen.
            let crowded: Bool
            let x: CGFloat
            if layoutDirection == .rightToLeft {
                crowded =
                    crowdedFace.minX < visible.minX + 4
                    || crowdedFace.maxX > parentFace.minX + 8
                x = parentFace.maxX - 4
            }
            else {
                crowded =
                    crowdedFace.maxX > visible.maxX - 4
                    || crowdedFace.minX < parentFace.maxX - 8
                x = parentFace.minX - crowdedFace.width + 4
            }
            guard crowded else { return level }
            let room = MacMenuMetrics.shadowRoom
            let face = NSRect(
                x: x,
                y: crowdedFace.minY,
                width: crowdedFace.width,
                height: crowdedFace.height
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
                    visible: level.placement.visible,
                    keepsRight: !level.placement.keepsRight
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

    extension NSEvent {
        /// Where the event happened on the screen: a click's point, which
        /// the pointer may have left by the time the app handles the click.
        @MainActor
        var screenPoint: NSPoint {
            window?.convertPoint(toScreen: locationInWindow) ?? locationInWindow
        }
    }
#endif
