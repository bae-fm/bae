import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The open album's page in the grid: what a test reads there and sends to
/// it.
extension GridWindow {
    /// Opens the page of the album titled `title` as a person does: scrolls
    /// the grid to its card and clicks it.
    func openPage(of title: String) async throws {
        // From the top of the grid, where an earlier opening may have left it
        // further down than the card.
        var steps = 0
        while let pass = recording.passes().last, pass.offset > 0, steps < 40 {
            try await scroll(by: -min(pass.offset, 300).rounded(.up))
            steps += 1
        }
        while recording.card(title) == nil, steps < 80 {
            try await scroll(by: 150)
            steps += 1
        }
        // The person's click lands in the window they work in, in the active
        // app, both drawn as such: the views that show whether the app is
        // active draw again when it becomes so.
        try await focus()
        try await settled("the app to be active") { NSApp.isActive }
        _ = try await click(card: title, then: .open)
        try await showPageTop()
    }

    /// Scrolls the grid until the open page's head is at the top of what the
    /// grid shows, where the person sees it whole.
    private func showPageTop() async throws {
        let visible = try #require(recording.passes().last?.visible)
        let above = try pageFrame().minY - visible.minY
        if above > 20 { try await scroll(by: (above - 10).rounded(.down)) }
    }

    /// The frame of the open album's page, in points from the window's top
    /// left.
    func pageFrame() throws -> CGRect {
        try #require(
            recording.passes().last?.detail,
            "no album's page is open"
        )
    }

    /// The elements the open page lists, in the accessibility tree's order.
    func pageNodes() throws -> [AccessibilityTree.Node] {
        let page = try pageFrame()
        return try AccessibilityTree.read(of: window, subject: "the window")
            .nodes.filter { page.contains(frame(of: $0).center) }
    }

    /// The control named `name` on the open page: the first enabled element
    /// of that name that is no text, a button or a menu button.
    func pageControl(_ name: String) throws -> AccessibilityTree.Node {
        let nodes = try pageNodes()
        let found = nodes.first {
            $0.enabled && $0.textWords == nil && names($0).contains(name)
        }
        let listed = nodes.flatMap(names)
        return try #require(
            found,
            "the page lists no enabled control named \(name): \(listed)"
        )
    }

    /// The words the open page shows: its texts and the names of its
    /// elements.
    func pageWords() throws -> [String] {
        try pageNodes()
            .flatMap { node in
                names(node) + [node.textWords].compactMap { $0 }
            }
    }

    /// Where the open page's text reading `words` stands, scrolling the grid
    /// until the whole of it is in view.
    func pageText(_ words: String) async throws -> CGRect {
        func found() throws -> CGRect? {
            let page = try pageFrame()
            return try texts()
                .first { $0.text == words && page.contains($0.frame.center) }?
                .frame
        }
        for _ in 0..<20 {
            let listed = try found()
            let shown = try pageWords()
            let text = try #require(
                listed,
                "the page shows no text \(words): \(shown)"
            )
            let visible = try #require(recording.passes().last?.visible)
            if visible.contains(text) { return text }
            try await scroll(by: text.midY > visible.midY ? 150 : -150)
        }
        Issue.record("the text \(words) did not scroll into view")
        return try #require(try found())
    }

    /// Clicks a link's element where its words begin: the element is as wide
    /// as the room its words stand in.
    func clickWords(of node: AccessibilityTree.Node) throws {
        let box = frame(of: node)
        try click(at: CGPoint(x: box.minX + 8, y: box.midY))
    }

    /// A double click at `point`, in points from the window's top left,
    /// which the application takes from its queue as `queuedClick` does.
    func doubleClick(at point: CGPoint) throws {
        for count in 1...2 {
            try take(.leftMouseDown, at: point, count: count)
            try take(.leftMouseUp, at: point, count: count)
        }
    }

    /// A right click at `point`, in points from the window's top left.
    func rightClick(at point: CGPoint) throws {
        try take(.rightMouseDown, at: point)
        try take(.rightMouseUp, at: point)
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

    private func inWindow(_ point: CGPoint) -> NSPoint {
        NSPoint(x: point.x, y: window.frame.height - point.y)
    }

    private func take(
        _ type: NSEvent.EventType,
        at point: CGPoint,
        modifiers: NSEvent.ModifierFlags = [],
        count: Int = 1
    ) throws {
        try autoreleasepool {
            let event = try #require(
                NSEvent.mouseEvent(
                    with: type,
                    location: inWindow(point),
                    modifierFlags: modifiers,
                    timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: window.windowNumber,
                    context: nil,
                    eventNumber: 0,
                    clickCount: count,
                    pressure: 1
                )
            )
            NSApp.postEvent(event, atStart: true)
            let taken = try #require(
                NSApp.nextEvent(
                    matching: NSEvent.EventTypeMask(type: type),
                    until: nil,
                    inMode: .default,
                    dequeue: true
                )
            )
            NSApp.sendEvent(taken)
        }
    }

    /// Chooses the line titled `title` of the menu open now, or of its open
    /// submenu, once the menu lists it.
    func chooseInMenu(_ title: String) async throws {
        try await settled(
            "a menu to list \(title); it lists \(OpenMenu.titles())"
        ) {
            OpenMenu.line(title) != nil
        }
        let line = try #require(OpenMenu.line(title))
        #expect(line.accessibilityPerformPress())
    }

    /// Performs `interaction` with `perform`, waits until the app has
    /// settled, and returns each view type that did more work than its
    /// budget from the start to then (`WorkBudgets.overBudget`). Reading the
    /// accessibility tree starts SwiftUI transactions of its own, so what the
    /// test reads after this counts for no view.
    func overBudget(
        _ interaction: Interaction,
        performing perform: () async throws -> Void
    ) async throws -> [String] {
        // The tree's reads before the interaction turned accessibility on in
        // SwiftUI's environment, which gives the window new parts: the window
        // lays them out before the count starts.
        window.layoutIfNeeded()
        try await settled()
        let counter = recorder.viewWork
        try await CountedInteraction.run(
            "\(interaction)",
            counter: counter,
            core: try await GridHost.service()
        ) {
            try await perform()
            try await settled()
        }
        return WorkBudgets.overBudget(interaction, counter: counter)
    }
}

extension CGRect {
    /// The point in the middle of the rectangle.
    var center: CGPoint { CGPoint(x: midX, y: midY) }
}
