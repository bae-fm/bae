import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppHost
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
            .flatMap(words)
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
}

extension CGRect {
    /// The point in the middle of the rectangle.
    var center: CGPoint { CGPoint(x: midX, y: midY) }
}
