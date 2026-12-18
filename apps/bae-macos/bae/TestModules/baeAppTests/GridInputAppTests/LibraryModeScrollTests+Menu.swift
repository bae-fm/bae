import AppKit
import BaeKit
import BaeKitViews
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension LibraryModeScrollTests {
    /// Chooses a view from the heading's menu. A first visit opens the
    /// specified list. A return to a warm view keeps its subscriptions.
    func show(
        _ mode: LibraryBrowserMode,
        in window: NSWindow,
        app: FakeApp,
        reading list: BridgeAlbumsList? = nil,
        counting budget: (baeWorkBudgets.Interaction, ViewWorkCounter)? = nil
    ) async throws {
        let store = app.service.mainAppMenuTarget.uiStore
        let menu = store.libraryBrowserMode.displayName
        let tree = try AccessibilityTree.read(
            of: window,
            subject: "the Library"
        )
        let opener = try #require(
            tree.nodes.first {
                $0.role == NSAccessibility.Role.popUpButton.rawValue
                    && $0.enabled
                    && [$0.title, $0.description, $0.titleElementWords]
                        .contains(menu)
            },
            "The Library heading has no menu named \(menu)."
        )
        let before = app.line.calls.all.count
        if let (interaction, counter) = budget {
            try await CountedInteraction.run(
                "\(interaction)",
                counter: counter,
                settle: {
                    try await Wait.untilSettled(window: window, fake: app.line)
                },
                body: {
                    try await choose(mode, using: opener, in: window, app: app)
                }
            )
            #expect(counter.layoutTurns > 0)
            let over = WorkBudgets.overBudget(interaction, counter: counter)
            #expect(
                over.isEmpty,
                "\(interaction): \(over.joined(separator: "\n"))"
            )
        }
        else {
            try await choose(mode, using: opener, in: window, app: app)
        }

        let calls = app.line.calls.all.dropFirst(before)
        let countReads = calls.filter { $0.name == "subscribeListCount" }
            .map(\.arguments)
        let rowReads = calls.filter { $0.name == "subscribeListView" }
            .map(\.arguments)
        if let list {
            #expect(countReads == ["\(list)"])
            #expect(rowReads.count == 1)
            #expect(rowReads.first?.hasPrefix("\(list), ") == true)
        }
        else {
            #expect(countReads.isEmpty)
            #expect(rowReads.isEmpty)
        }
    }

    private func choose(
        _ mode: LibraryBrowserMode,
        using opener: AccessibilityTree.Node,
        in window: NSWindow,
        app: FakeApp
    ) async throws {
        try HostedInput.click(opener, in: window)
        try await OpenMenu.choose(mode.displayName)
        try await Wait.untilSettled(window: window, fake: app.line) {
            app.service.mainAppMenuTarget.uiStore.libraryBrowserMode == mode
        }
    }

    func expectNotice(_ message: String, in window: NSWindow) throws {
        let tree = try AccessibilityTree.read(
            of: window,
            subject: "the Library"
        )
        #expect(tree.nodes.contains { $0.textWords == message })
    }
}
