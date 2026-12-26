import AppKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The accessibility roles of the controls the tests press and of the texts
/// they read.
enum WindowControlRole: String {
    case button = "AXButton"
    case popUpButton = "AXPopUpButton"
    case checkBox = "AXCheckBox"
    case tab = "AXRadioButton"
    case textField = "AXTextField"
    case link = "AXLink"
    case slider = "AXSlider"
    case staticText = "AXStaticText"
}

/// An element of the window as the app's own process lists it.
struct ProcessElement {
    let object: NSObject
    let names: [String]

    /// The element's value, when it is words, as a text's is.
    @MainActor
    var value: String? {
        guard object.responds(to: NSSelectorFromString("accessibilityValue"))
        else { return nil }
        return object.value(forKey: "accessibilityValue") as? String
    }

    /// Whether the element is turned on now.
    @MainActor
    var enabled: Bool {
        guard
            object.responds(to: NSSelectorFromString("isAccessibilityEnabled"))
        else { return true }
        return object.value(forKey: "isAccessibilityEnabled") as? Bool != false
    }
}

struct WindowControlMissing: Error, CustomStringConvertible {
    let name: String
    let role: WindowControlRole
    let named: [String]

    var description: String {
        "the window lists no enabled \(role) named \(name); elements of that name: \(named)"
    }
}

extension HarnessWindow {
    typealias Role = WindowControlRole

    // MARK: Pointer

    /// A click at `point`, in points from the window's top left, with
    /// `modifiers` held. A point on an AppKit control runs the control's own
    /// tracking, which an event sent to the window does not
    /// (`HostedInput.track`).
    func click(
        at point: CGPoint,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        let inWindow = inWindow(point)
        if let control = view(under: inWindow, as: NSControl.self) {
            try HostedInput.track(control, at: inWindow)
            return
        }
        try HostedInput.click(at: inWindow, in: window, modifiers: modifiers)
    }

    /// The nearest view of `type` at or above the one a click at `location`,
    /// in the window's coordinates, would hit.
    func view<Match: NSView>(under location: NSPoint, as type: Match.Type)
        -> Match?
    {
        HostedInput.views(under: location, in: window).lazy
            .compactMap { $0 as? Match }.first
    }

    /// Clicks the middle of the control of `role` that the accessibility tree
    /// names `name`: the first, in the tree's order, when several are.
    func press(_ name: String, as role: Role = .button) throws {
        try click(centerOf: control(name, as: role))
    }

    /// The control of `role` that the accessibility tree names `name`: the
    /// first, in the tree's order, when several are. The lookup runs the
    /// app's pending SwiftUI updates.
    func control(_ name: String, as role: Role = .button) throws
        -> AccessibilityTree.Node
    {
        if let node = try enabledControl(
            of: role,
            in: window,
            subject: subject,
            named: { $0 == name }
        ) {
            return node
        }
        let tree = try AccessibilityTree.read(
            of: window,
            subject: subject
        )
        let named = tree.nodes.filter { names($0).contains(name) }
            .map {
                "\($0.role) at \($0.frame)"
            }
        throw WindowControlMissing(name: name, role: role, named: named)
    }

    /// The first enabled control of `role` in `window`'s accessibility tree,
    /// in the tree's order, for which `matches` holds of one of its names. The
    /// lookup reads the position of that control alone, so no other element
    /// that refuses its position fails it.
    func enabledControl(
        of role: Role,
        in window: NSWindow,
        subject: String,
        named matches: (String) -> Bool
    ) throws -> AccessibilityTree.Node? {
        try AccessibilityTree.control(
            of: window,
            role: role.rawValue,
            subject: subject,
            named: matches
        )
    }

    /// The first enabled control of `role` among `nodes`, for which `matches`
    /// holds of one of its names.
    func enabledControl(
        of role: Role,
        among nodes: [AccessibilityTree.Node],
        named matches: (String) -> Bool
    ) -> AccessibilityTree.Node? {
        nodes.first {
            $0.role == role.rawValue && $0.enabled
                && names($0).contains(where: matches)
        }
    }

    /// The first enabled element among `nodes`, or among the window's when
    /// the test gives none, that is no text and one of whose names is `name`:
    /// a button, a menu button or a link.
    func enabledElement(
        named name: String,
        among nodes: [AccessibilityTree.Node]? = nil
    ) throws -> AccessibilityTree.Node {
        let nodes = try nodes ?? self.nodes()
        let found = nodes.first {
            $0.enabled && $0.textWords == nil && names($0).contains(name)
        }
        return try #require(
            found,
            "\(subject) lists no enabled element named \(name): \(nodes.flatMap(names))"
        )
    }

    /// Clicks the middle of `node`.
    func click(centerOf node: AccessibilityTree.Node) throws {
        let middle = frame(of: node)
        try click(at: CGPoint(x: middle.midX, y: middle.midY))
    }

    /// Clicks a link's element where its words begin: the element is as wide
    /// as the room its words stand in.
    func clickWords(of node: AccessibilityTree.Node) throws {
        let box = frame(of: node)
        try click(at: CGPoint(x: box.minX + 8, y: box.midY))
    }

    /// The middle of the control of `role` named `name`, in points from the
    /// window's top left.
    func middle(of name: String, as role: Role = .button) throws -> CGPoint {
        let box = frame(of: try control(name, as: role))
        return CGPoint(x: box.midX, y: box.midY)
    }

    /// Clicks at `point`, which opens one of bae's menus, and presses the
    /// menu's line titled `line`, in a key focus scope: the menu takes the
    /// Mac's key focus for its life. A case whose choice opens a sheet, or
    /// that counts the choice, runs it in a scope of its own around both.
    func choose(_ line: String, fromMenuAt point: CGPoint) async throws {
        try await withKeyFocus {
            try click(at: point)
            try await OpenMenu.choose(line)
        }
    }

    /// Presses the enabled control of `role` for which `matches` holds of
    /// its label or title through the accessibility API, in the app's own
    /// process, as an assistive client does: SwiftUI's native buttons take no
    /// synthetic click.
    func pressElement(
        of role: Role = .button,
        named matches: @escaping (String) -> Bool
    ) throws {
        let elements = processElements(of: role)
        let element = try #require(
            elements.first { $0.enabled && $0.names.contains(where: matches) },
            "the window lists no enabled \(role) of that name: \(elements.flatMap(\.names))"
        )
        // The element answers whether it pressed; the screen shows the rest.
        _ = element.object.perform(
            NSSelectorFromString("accessibilityPerformPress")
        )
    }

    /// Presses the Back of the Library's heading.
    func pressBack() throws {
        try pressElement { $0.hasPrefix("Back") }
    }

    /// The window's elements of `role` as the app's own process lists them:
    /// those the accessibility API lists, and those of a view that has faded
    /// out, such as a detail that is closing, which the API leaves out.
    func processElements(of role: Role) -> [ProcessElement] {
        window.contentView.map { processElements(of: role, under: $0) } ?? []
    }

    /// The elements of `role` that `view` and the views under it give, as the
    /// app's own process lists them. The walk asks no other view of the window.
    func processElements(of role: Role, under view: NSView)
        -> [ProcessElement]
    {
        func walk(_ element: Any) -> [ProcessElement] {
            guard let element = element as? NSObject else { return [] }
            func read(_ key: String) -> Any? {
                element.responds(to: NSSelectorFromString(key))
                    ? element.value(forKey: key) : nil
            }
            let own =
                read("accessibilityRole") as? String == role.rawValue
                ? [
                    ProcessElement(
                        object: element,
                        names: ["accessibilityLabel", "accessibilityTitle"]
                            .compactMap { read($0) as? String }
                    )
                ] : []
            let children = read("accessibilityChildren") as? [Any] ?? []
            return own + children.flatMap(walk)
        }
        return walk(view)
    }

    /// A double click at `point`, in points from the window's top left,
    /// which the application takes from its queue as `queuedClick` does.
    func doubleClick(at point: CGPoint) throws {
        for count in 1...2 {
            try take(.leftMouseDown, at: point, count: count)
            try take(.leftMouseUp, at: point, count: count)
        }
    }

    /// A drag from `start` to `end`, in points from the window's top left:
    /// a press, a move to the point halfway, a move to `end` and a release,
    /// sent to the window with nothing between them.
    func drag(from start: CGPoint, to end: CGPoint) throws {
        try dragAndHold(from: start, to: end)
        try release(at: end)
    }

    /// The press and the two moves of `drag(from:to:)`, which leave the
    /// button down.
    func dragAndHold(from start: CGPoint, to end: CGPoint) throws {
        let middle = CGPoint(
            x: (start.x + end.x) / 2,
            y: (start.y + end.y) / 2
        )
        for (type, point) in [
            (NSEvent.EventType.leftMouseDown, start),
            (.leftMouseDragged, middle),
            (.leftMouseDragged, end),
        ] {
            try HostedInput.sendPointer(type, at: inWindow(point), in: window)
        }
    }

    /// The release that ends a `dragAndHold` at `point`.
    func release(at point: CGPoint) throws {
        try HostedInput.sendPointer(
            .leftMouseUp,
            at: inWindow(point),
            in: window
        )
    }

    /// A right click at `point`, in points from the window's top left.
    func rightClick(at point: CGPoint) throws {
        try take(.rightMouseDown, at: point)
        try take(.rightMouseUp, at: point)
    }

    /// A right click at the middle of row `row` of `table`.
    func rightClick(row: Int, in table: NSTableView) throws {
        let bounds = table.rect(ofRow: row)
        let point = table.convert(
            NSPoint(x: bounds.midX, y: bounds.midY),
            to: nil
        )
        try rightClick(at: fromTopLeft(point))
    }

    /// A right click at the middle of the heading of the column of `table`
    /// at `column`.
    func rightClick(headingOf column: Int, in table: NSTableView) throws {
        let header = try #require(table.headerView)
        try rightClick(
            at: fromTopLeft(
                HostedInput.middle(ofHeading: column, in: header)
            )
        )
    }

    /// A click at `point` with `modifiers` held, which the application takes
    /// from its queue as it takes the person's, so that the click is the
    /// app's current event while the views handle it.
    func queuedClick(at point: CGPoint, modifiers: NSEvent.ModifierFlags)
        throws
    {
        try take(.leftMouseDown, at: point, modifiers: modifiers)
        try take(.leftMouseUp, at: point, modifiers: modifiers)
    }

    /// `point` of the window's coordinates, in points from its top left.
    /// The flip between the two is its own inverse.
    func fromTopLeft(_ point: NSPoint) -> CGPoint {
        inWindow(point)
    }

    func inWindow(_ point: CGPoint) -> NSPoint {
        NSPoint(x: point.x, y: window.frame.height - point.y)
    }

    /// One mouse event at `point`, which the application takes from its
    /// queue as it takes the person's, so that local event monitors see it. A
    /// test that lets the app answer a press before the release takes the two
    /// apart.
    func take(
        _ type: NSEvent.EventType,
        at point: CGPoint,
        modifiers: NSEvent.ModifierFlags = [],
        count: Int = 1
    ) throws {
        try autoreleasepool {
            try HostedInput.sendThroughQueue(
                try HostedInput.mouseEvent(
                    type,
                    at: inWindow(point),
                    in: window,
                    count: count,
                    modifiers: modifiers
                )
            )
        }
    }

    /// A click on `button` of a sheet over the window, which the application
    /// takes from its queue as `queuedClick(at:modifiers:)` does, so that
    /// local event monitors see it. The release waits in the queue for the
    /// tracking that the press starts.
    func queuedClick(_ button: NSButton) throws {
        let panel = try #require(button.window)
        let location = button.convert(
            NSPoint(x: button.bounds.midX, y: button.bounds.midY),
            to: nil
        )
        try autoreleasepool {
            for type in [NSEvent.EventType.leftMouseUp, .leftMouseDown] {
                NSApp.postEvent(
                    try HostedInput.mouseEvent(type, at: location, in: panel),
                    atStart: true
                )
            }
            NSApp.sendEvent(try HostedInput.queued(.leftMouseDown))
        }
    }

    /// Chooses the line titled `title` of the menu open now, or of its open
    /// submenu, once the menu lists it.
    func chooseInMenu(_ title: String) async throws {
        try await settled(
            "a menu to list \(title); it lists \(OpenMenu.titles()). \(OpenMenu.logEnd())"
        ) {
            OpenMenu.line(title) != nil
        }
        let line = try #require(OpenMenu.line(title))
        #expect(line.accessibilityPerformPress())
    }

    // MARK: Focus

    /// Fails the case unless one of the app's windows is key: `step` reaches
    /// the key window's responder chain, and a window of the app becomes key
    /// only in a key focus scope (`withKeyFocus`), or as one of the app's
    /// menus or layers opens in it.
    private func requireKeyFocus(_ step: String) throws {
        try #require(
            NSApp.keyWindow != nil,
            "\(step) reaches the app's key window, and the app has none: the case runs the step in a key focus scope (withKeyFocus)"
        )
    }

    // MARK: Words on screen

    /// The window's elements, in the accessibility tree's order.
    func nodes() throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.read(of: window, subject: subject).nodes
    }

    /// The one editable text field of the window, its toolbar's included.
    func editableTextField() throws -> NSTextField {
        let frame = try #require(window.contentView?.superview)
        return try #require(
            SnapshotTestSupport.descendants(of: frame)
                .compactMap { $0 as? NSTextField }
                .first { $0.isEditable },
            "\(subject) has no editable text field"
        )
    }

    /// The words the window shows: its texts and the names of its elements.
    func windowWords() throws -> [String] {
        try nodes().flatMap(words)
    }

    /// Every static text in the window's accessibility tree with its words
    /// and frame, in points from the window's top left.
    func texts() throws -> [(text: String, frame: CGRect)] {
        try AccessibilityTree.read(of: window, subject: "the window").nodes
            .compactMap { node in
                node.textWords.map { ($0, frame(of: node)) }
            }
    }

    /// The frame of the static text that reads `words`, in points from the
    /// window's top left.
    func textFrame(_ words: String) throws -> CGRect {
        let shown = try texts()
        return try #require(
            shown.first { $0.text == words }?.frame,
            "\(subject) shows no text \(words): \(shown.map(\.text))"
        )
    }

    /// The element's frame, in points from the window's top left.
    func frame(of node: AccessibilityTree.Node) -> CGRect {
        node.frame
    }

    /// Whether a static text reads `words` anywhere in the window.
    func lists(_ words: String) throws -> Bool {
        try texts().contains { $0.text == words }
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

    /// What the window's accessibility tree lists, for a failure to say what
    /// the screen showed, or why the tree could not be read.
    func shownWords() -> String {
        do {
            return try AccessibilityTree.layerNodes(in: window)
                .map { "\($0.role): \(words($0))" }
                .joined(separator: "\n")
        }
        catch {
            return "the window's tree could not be read: \(error)"
        }
    }

    // MARK: Keys

    /// Whether the window's keys go to a text field's editor.
    var isEditingText: Bool {
        (window.firstResponder as? NSTextView)?.isFieldEditor == true
    }

    /// A press of `key` with `modifiers` held, sent to the application as the
    /// person's key is: it reaches the main menu's key equivalents and then
    /// the key window's first responder.
    func key(_ key: HostedInput.Key, modifiers: NSEvent.ModifierFlags = [])
        throws
    {
        try requireKeyFocus("a press of \(key)")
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
        try requireKeyFocus("typing \(text)")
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
        try MenuLookup.mainMenu(title)
    }

    /// Whether each of `titles` is enabled in the menu `name`, as the app's
    /// menu validation answers for the key window's responder chain.
    func enabled(_ titles: [String], in name: String) throws -> [String: Bool] {
        var states: [String: Bool] = [:]
        for title in titles {
            states[title] = try validated(title, in: name).isEnabled
        }
        return states
    }

    /// Whether the item `title` of the menu `name` shows a checkmark, as
    /// the app's menu validation answers.
    func marked(_ title: String, in name: String) throws -> Bool {
        try validated(title, in: name).state == .on
    }

    /// The item `title` of the menu `name`, once the app's menu validation
    /// has answered for the key window's responder chain.
    private func validated(_ title: String, in name: String) throws
        -> NSMenuItem
    {
        try requireKeyFocus("the \(name) menu's validation")
        return try MenuLookup.validated(title, inMainMenu: name)
    }

    /// Chooses the item `title` of the menu `name`, or of that menu's
    /// submenu `submenu`, as a click on it does.
    func choose(_ title: String, in name: String, submenu: String? = nil)
        throws
    {
        try requireKeyFocus("the \(name) menu's \(title)")
        try MenuLookup.choose(title, inMainMenu: name, submenu: submenu)
    }

    // MARK: Work

    /// Performs `interaction` with `input`, and checks that the views stayed
    /// within their work budgets, that the fake core took exactly `expected`
    /// calls, each from a counted command (`UnansweredCommand`), and what
    /// `check` reads of the screen. The wait that ends the interaction waits
    /// for a call on its way to the fake only while a command counts it.
    func interact(
        _ interaction: baeWorkBudgets.Interaction,
        calls expected: [RecordedCall] = [],
        _ input: () async throws -> Void,
        check: () throws -> Void
    ) async throws {
        // Reading a control’s accessibility frame can schedule work of its
        // own. Finish the setup before measuring the person’s input.
        try await settled()
        let before = app.line.calls.all.count
        let uncountedBefore = app.line.uncountedCalls.all.count
        HostedInput.forgetLastClick()
        try await CountedInteraction.run(
            "\(interaction)",
            counter: viewWork,
            settle: { try await self.settled("the app active") },
            body: {
                try await input()
                try await settled()
            }
        )
        WorkBudgets.expectWithin(interaction, counter: viewWork)
        #expect(
            Array(app.line.calls.all.dropFirst(before)) == expected,
            "\(HostedInput.lastClick?.report ?? "the harness recorded no click or press in a window")"
        )
        #expect(
            app.line.uncountedCalls.all.dropFirst(uncountedBefore)
                .filter(expected.contains) == [],
            "no counted command made these calls"
        )
        try check()
    }

    /// `interact`, with the answer to `call` held while `whileHeld` checks
    /// what the screen shows during the call.
    func interactHolding(
        _ interaction: baeWorkBudgets.Interaction,
        call: RecordedCall,
        then following: [RecordedCall] = [],
        input: () throws -> Void,
        whileHeld: () throws -> Void = {},
        check: () throws -> Void
    ) async throws {
        let line = app.line
        let before = line.calls.all.count
        line.hold(call: call.name)
        defer { line.handOnHeld(call: call.name) }
        try await interact(interaction, calls: [call] + following) {
            try input()
            try await Wait.untilSettled(
                "the \(call.name) call to reach core",
                window: window,
                fake: line
            ) { line.calls.all.dropFirst(before).contains(call) }
            try whileHeld()
            try #require(line.handOnHeld(call: call.name))
        } check: {
            try check()
        }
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
            settle: { try await self.settled("the app active") },
            body: body
        )
    }

    /// Performs `interaction` with `perform`, waits until the app has
    /// settled, and returns each view type over its budget, counted from the
    /// input to then. The wait reads `shows`, which must hold, after the
    /// count, so `shows` may read the accessibility tree. `panel` is the
    /// question that another window shows, such as the main window beside
    /// Settings.
    func overBudget(
        _ interaction: baeWorkBudgets.Interaction,
        settling what: String,
        focusing panel: NSWindow? = nil,
        until shows: @MainActor () throws -> Bool,
        _ perform: @MainActor () async throws -> Void
    ) async throws -> [String] {
        // During the case's turn, the person's input lands in the window they
        // work in, in the active app, both drawn as such. While a question
        // shows, that window is its sheet. Outside a turn the app stays
        // inactive for the whole count.
        if KeyFocusCheck.turnHeld {
            try await focus(panel ?? questionPanel)
            try await settled("the app to be active") { NSApp.isActive }
        }
        else {
            try await settled()
        }
        return try await overBudgetOfWhatWaits(
            interaction,
            settling: what,
            until: shows,
            perform
        )
    }

    /// `overBudget` of what `perform` does and of the answers the fake core
    /// owes, which `overBudget` hands on before its count starts.
    func overBudgetOfWhatWaits(
        _ interaction: baeWorkBudgets.Interaction,
        settling what: String,
        until shows: @MainActor () throws -> Bool,
        _ perform: @MainActor () async throws -> Void
    ) async throws -> [String] {
        let counter = viewWork
        try await counting("\(interaction)", counter: counter) {
            try await perform()
            try await settled(what)
        }
        let over = WorkBudgets.overBudget(interaction, counter: counter)
        try await settled(what, shows)
        return over
    }

    /// Performs `interaction` with `perform`, waits until the app has
    /// settled, and returns each view type that did more work than its
    /// budget from the start to then (`WorkBudgets.overBudget`). Reading the
    /// accessibility tree starts SwiftUI transactions of its own, so what the
    /// test reads after this counts for no view.
    func overBudget(
        _ interaction: baeWorkBudgets.Interaction,
        performing perform: () async throws -> Void
    ) async throws -> [String] {
        // The tree's reads before the interaction turned accessibility on in
        // SwiftUI's environment, which gives the window new parts: the window
        // lays them out before the count starts.
        window.layoutIfNeeded()
        try await settled()
        let counter = viewWork
        try await counting("\(interaction)", counter: counter) {
            try await perform()
            try await settled()
        }
        return WorkBudgets.overBudget(interaction, counter: counter)
    }

    // MARK: Questions

    /// The window of the alert that asks a question on this window, while
    /// one shows: the window's attached sheet, or the sheet attached to that
    /// sheet when a sheet asks the question, as the album page's Storage
    /// sheet does. The person's input lands in this innermost sheet.
    var questionPanel: NSWindow? {
        var panel = window.attachedSheet
        while let inner = panel?.attachedSheet { panel = inner }
        return panel
    }

    /// The enabled button titled `name` of the question `panel` shows. The
    /// button comes from the alert's views: the accessibility tree lists no
    /// window for a sheet.
    func button(_ name: String, of panel: NSWindow) throws -> NSButton {
        try panel.button(titled: name)
    }
}

extension NSWindow {
    /// The enabled AppKit button of the window that says `name`, as an alert's
    /// or a panel's does.
    func button(titled name: String) throws -> NSButton {
        let content = try #require(contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSButton }
                .first { $0.isEnabled && $0.title == name },
            "the window has no \(name) button"
        )
    }
}

extension CGRect {
    /// The point in the middle of the rectangle.
    var center: CGPoint { CGPoint(x: midX, y: midY) }
}
