import AppKit
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What a test reads of its window in the running app, and the keys and menu
/// commands it sends: the words the accessibility tree lists, the main menu's
/// items as the app's menu validation enables them, and key events sent to
/// the application as the person's keys are.
extension GridWindow {
    // MARK: Waiting

    /// Returns once the app has settled after the test's last interaction
    /// and `condition` holds (`Wait.untilSettled`). Throws `Wait.Unsettled`
    /// naming `what` after `seconds`.
    func settled(
        _ what: @autoclosure () -> String = "the app to settle",
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        if let fake {
            try await Wait.untilSettled(
                what(),
                window: window,
                fake: fake.line,
                before: ContinuousClock.now.advanced(by: .seconds(seconds)),
                file: file,
                line: line,
                condition
            )
            return
        }
        try await Wait.untilSettled(
            what(),
            window: window,
            core: AppHost.delegate.appService,
            within: seconds,
            file: file,
            line: line,
            condition
        )
    }

    /// Starts `counter`'s count, runs `body`, which performs the interaction
    /// and waits for the app to settle, and returns what it returns, over the
    /// window's own library (`CountedInteraction.run`).
    func counting<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        try await CountedInteraction.run(
            interaction,
            counter: counter,
            body
        )
    }

    /// Makes the window, or `sheet` while one is attached to it, the
    /// application's key window, which the main menu's commands and typed keys
    /// reach.
    func focus(_ sheet: NSWindow? = nil) async throws {
        let window = sheet ?? self.window
        try await ForegroundTest.activate()
        if window.isKeyWindow { return }
        window.makeKeyAndOrderFront(nil)
        do {
            try await Wait.until(
                notices: [
                    Wait.Notice(NSWindow.didBecomeKeyNotification, of: window)
                ],
                by: ContinuousClock.now.advanced(by: .seconds(5))
            ) {
                window.isKeyWindow
            }
        }
        catch is Wait.TimedOut {
            let key =
                NSApp.keyWindow.map {
                    "\($0.className) \($0.windowNumber) \($0.identifier?.rawValue ?? "")"
                } ?? "no key window"
            let state = [
                "app active \(NSApp.isActive)",
                "window visible \(window.isVisible)",
                "window can become key \(window.canBecomeKey)",
                "test window \(window.windowNumber)",
                "key window \(key)",
            ]
            .joined(separator: ", ")
            throw Wait.Unsettled(
                what: "the test window to become key",
                busy: state
            )
        }
    }

    // MARK: Words on screen

    /// Every static text in the window's accessibility tree with its words
    /// and frame, in points from the window's top left.
    func texts() throws -> [(text: String, frame: CGRect)] {
        try AccessibilityTree.read(of: window, subject: "the window").nodes
            .compactMap { node in
                node.textWords.map { ($0, frame(of: node)) }
            }
    }

    /// The element's frame, in points from the window's top left.
    func frame(of node: AccessibilityTree.Node) -> CGRect {
        CGRect(x: node.x, y: node.y, width: node.width, height: node.height)
    }

    /// Whether a static text reads `words` anywhere in the window.
    func lists(_ words: String) throws -> Bool {
        try texts().contains { $0.text == words }
    }

    /// Whether a static text reading `words` is drawn wholly inside the grid's
    /// visible area in the last pass.
    func gridShows(_ words: String) throws -> Bool {
        guard let visible = recording.passes().last?.visible else {
            return false
        }
        return try texts()
            .contains {
                $0.text == words && visible.contains($0.frame)
            }
    }

    /// The tree's elements of `role`, with the names they go by.
    func elements(of role: Role) throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.read(of: window, subject: "the window").nodes
            .filter { $0.role == role.rawValue }
    }

    /// The names of the window's buttons, for a failure to say what it lists.
    func buttonNames() -> [String] {
        ((try? elements(of: .button)) ?? []).flatMap(names)
    }

    /// Whether `node` is the row titled `title`: a button named by its title,
    /// alone or before what its subtitle says.
    func isRow(_ node: AccessibilityTree.Node, titled title: String) -> Bool {
        names(node)
            .contains { $0 == title || $0.hasPrefix("\(title),") }
    }

    func names(_ node: AccessibilityTree.Node) -> [String] {
        node.names
    }

    /// The names of an element and the words it displays.
    func words(_ node: AccessibilityTree.Node) -> [String] {
        names(node) + [node.textWords].compactMap { $0 }
    }

    /// The element of `role` named `name`, when the window lists one.
    func element(named name: String, as role: Role) throws
        -> AccessibilityTree.Node?
    {
        try elements(of: role).first { $0.names.contains(name) }
    }

    /// The element of `role` whose name begins with `prefix`, when the window
    /// lists one: a search result's name is its title, then what its subtitle
    /// says.
    func element(startingWith prefix: String, as role: Role) throws
        -> AccessibilityTree.Node?
    {
        try elements(of: role)
            .first { node in node.names.contains { $0.hasPrefix(prefix) } }
    }

    // MARK: Keys

    /// A press of `key` with `modifiers` held, sent to the application as the
    /// person's key is: it reaches the main menu's key equivalents and then
    /// the key window's first responder.
    func key(_ key: HostedInput.Key, modifiers: NSEvent.ModifierFlags = [])
        throws
    {
        try autoreleasepool {
            NSApp.sendEvent(try keyEvent(key, modifiers: modifiers))
        }
    }

    /// The event of a press of `key`. A command key is made as the keyboard
    /// makes it, from a Quartz event, which carries the key's code for the
    /// main menu to tell Command-1 from Command-Shift-1 by.
    func keyEvent(
        _ key: HostedInput.Key,
        modifiers: NSEvent.ModifierFlags = []
    ) throws -> NSEvent {
        if modifiers.contains(.command) {
            let quartz = try #require(
                CGEvent(
                    keyboardEventSource: nil,
                    virtualKey: CGKeyCode(key.code),
                    keyDown: true
                )
            )
            quartz.flags = CGEventFlags(rawValue: UInt64(modifiers.rawValue))
            return try #require(NSEvent(cgEvent: quartz))
        }
        return try characterEvent(
            key.characters,
            keyCode: key.code,
            modifiers: modifiers
        )
    }

    /// The text typed one key at a time.
    func type(_ text: String) throws {
        for character in text {
            try autoreleasepool {
                NSApp.sendEvent(try characterEvent(String(character)))
            }
        }
    }

    private func characterEvent(
        _ characters: String,
        keyCode: UInt16 = 0,
        modifiers: NSEvent.ModifierFlags = []
    )
        throws -> NSEvent
    {
        try #require(
            NSEvent.keyEvent(
                with: .keyDown,
                location: .zero,
                modifierFlags: modifiers,
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber,
                context: nil,
                characters: characters,
                charactersIgnoringModifiers: characters,
                isARepeat: false,
                keyCode: keyCode
            )
        )
    }

    // MARK: Main menu

    /// The submenu of the main menu's item titled `title`.
    func menu(_ title: String) throws -> NSMenu {
        try #require(
            NSApp.mainMenu?.items.first { $0.title == title }?.submenu,
            "the main menu has no \(title) menu"
        )
    }

    /// Whether each of `titles` is enabled in the menu `name`, as the app's
    /// menu validation answers for the key window's responder chain.
    func enabled(_ titles: [String], in name: String) throws -> [String: Bool] {
        let menu = try menu(name)
        menu.update()
        var states: [String: Bool] = [:]
        for title in titles {
            let item = try #require(
                menu.item(withTitle: title),
                "the \(name) menu has no \(title) item"
            )
            states[title] = item.isEnabled
        }
        return states
    }

    /// Chooses the item `title` of the menu `name`, as a click on it does.
    func choose(_ title: String, in name: String) throws {
        let menu = try menu(name)
        menu.update()
        let index = menu.indexOfItem(withTitle: title)
        try #require(index >= 0, "the \(name) menu has no \(title) item")
        try #require(
            menu.items[index].isEnabled,
            "\(title) is not enabled in the \(name) menu"
        )
        menu.performActionForItem(at: index)
    }
}

extension GridWindow {
    /// Shows the Import section by pressing its tab, and waits until the
    /// app has settled with it shown.
    func showImport() async throws {
        try press("Import", as: .tab)
        try await settled("the Import section to show") {
            target.uiStore.activeSection == .importing
        }
    }
}
