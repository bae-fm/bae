import AppKit
import Testing

@testable import bae

/// The import list in the running app opens on the candidates the run's
/// library names, each in the state it gives it, and Found's filter counts
/// them by those states and narrows the list to each entry's.
@MainActor
@Suite("The import list's Found filter")
struct ImportListFilterTests {
    /// One of Found's filter entries, with the stored states its rows are in.
    /// Lookup Error, Error and Import Error wait on the person as Needs You
    /// does, so its entry holds all four.
    struct Entry: CustomTestStringConvertible, Sendable {
        let title: String
        let shown: Set<ImportFixture.State>

        var testDescription: String { title }

        init(_ name: String, _ shown: Set<ImportFixture.State>) {
            title = "\(name) (\(ImportFixture.count(in: shown)))"
            self.shown = shown
        }

        static let all = [
            Entry(
                "Needs you",
                [.needsYou, .lookupError, .error, .importError]
            ),
            Entry("Identified", [.identified]),
            Entry("Unmatched", [.unmatched]),
            Entry("Not looked up", [.notLookedUp]),
            Entry("All", Set(ImportFixture.State.allCases)),
        ]
    }

    @Test("The filter's entries count the rows of each state")
    func entriesCountTheRowsOfEachState() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            try await run.showImport()
            let lines = try await run.filterMenuLines(
                containing: Entry.all.map(\.title) + ["In progress (0)"]
            )
            // An entry holding no row cannot be chosen.
            let inProgress = try #require(
                lines.first { $0.accessibilityLabel() == "In progress (0)" }
            )
            #expect(!inProgress.isAccessibilityEnabled())
            try run.key(.escape)
        }
    }

    @Test("An entry narrows the list to its states", arguments: Entry.all)
    func entryNarrowsTheListToItsStates(entry: Entry) async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            try await run.showImport()
            // The list's order puts the highest folder numbers first.
            let originalOrder = try await run.chooseSortOrder(
                "Folder name (Z–A)"
            )
            let lines = try await run.filterMenuLines(containing: [entry.title])
            let line = try #require(
                lines.first { $0.accessibilityLabel() == entry.title }
            )
            try #require(line.accessibilityPerformPress())
            try await run.assertListsExactly(entry.shown, after: entry.title)
            // The library keeps the list's view: it is put back.
            let all = try await run.filterMenuLines(containing: [
                "All (\(ImportFixture.total))"
            ])
            try #require(
                all.first {
                    $0.accessibilityLabel() == "All (\(ImportFixture.total))"
                }?
                .accessibilityPerformPress()
            )
            _ = try await run.chooseSortOrder(originalOrder)
        }
    }
}

extension GridWindow {
    /// The list shows folders of the states in `shown` only, and begins with
    /// the highest-numbered folders of those states, which the list's order
    /// puts first. It draws only the rows on screen.
    func assertListsExactly(
        _ shown: Set<ImportFixture.State>,
        after entry: String
    ) async throws {
        let expected = (0..<ImportFixture.total).reversed()
            .filter { shown.contains(ImportFixture.state(at: $0)) }
            .map { String(format: "Release %03d", $0) }
        func mismatches() throws -> [String] {
            let listed = Set(
                try texts().map(\.text)
                    .filter { ImportFixture.state(ofFolder: $0) != nil }
            )
            let others = listed.subtracting(expected).sorted()
            let missing = expected.prefix(3).filter { !listed.contains($0) }
            return (others.isEmpty ? [] : ["\(entry) lists \(others)"])
                + (missing.isEmpty ? [] : ["\(entry) leaves out \(missing)"])
        }
        try await idleUntil(
            "the list to narrow: \(String(describing: try? mismatches()))"
        ) {
            try mismatches().isEmpty
        }
    }

    /// Chooses the sort order titled `title` from the list's menu, and returns
    /// the title of the order it replaced.
    func chooseSortOrder(_ title: String) async throws -> String {
        let orders = [
            "Newest first", "Oldest first", "Folder name (A–Z)",
            "Folder name (Z–A)",
        ]
        let lines = try await filterMenuLines(containing: orders)
        let checked = try #require(
            lines.first {
                orders.contains($0.accessibilityLabel() ?? "")
                    && ($0.accessibilityValue() as? Int) == 1
            }
        )
        let line = try #require(
            lines.first { $0.accessibilityLabel() == title }
        )
        try #require(line.accessibilityPerformPress())
        return try #require(checked.accessibilityLabel())
    }

    /// Opens the list's menu, named by what it holds, and returns its lines
    /// once each of `titles` is among them.
    func filterMenuLines(containing titles: [String]) async throws
        -> [NSAccessibilityElement]
    {
        // A menu opened before closes with Escape, as the person's key does.
        try await idleUntil("the menu opened before to close") {
            openMenuLines().isEmpty
        }
        let content = try #require(window.contentView)
        let trigger = try #require(
            SnapshotTestSupport.descendants(of: content)
                .first {
                    $0.accessibilityRole() == .menuButton
                        && $0.accessibilityLabel()
                            == "Sorting, filtering and watched folders"
                },
            "the window has no list menu"
        )
        try HostedInput.click(
            at: NSPoint(x: trigger.bounds.midX, y: trigger.bounds.midY),
            in: trigger
        )
        try await idleUntil(
            "the list's menu to show \(titles); the menu open lists \(openMenuLines().compactMap { $0.accessibilityLabel() }); the menu's button is \(trigger.accessibilityFrame()), enabled \(trigger.isAccessibilityEnabled()); the window is key \(window.isKeyWindow); the windows are \(NSApp.windows.map { "\($0.className) visible \($0.isVisible)" })"
        ) {
            let shown = Set(
                openMenuLines().compactMap { $0.accessibilityLabel() }
            )
            return titles.allSatisfy(shown.contains)
        }
        return openMenuLines()
    }

    /// The lines of the bae menu open now; none when no menu is open.
    private func openMenuLines() -> [NSAccessibilityElement] {
        for window in NSApp.windows where window.isVisible {
            guard let content = window.contentView,
                content.accessibilityRole() == .menu
            else { continue }
            let children = content.accessibilityChildren() as? [Any] ?? []
            return children.compactMap { $0 as? NSAccessibilityElement }
        }
        return []
    }
}
