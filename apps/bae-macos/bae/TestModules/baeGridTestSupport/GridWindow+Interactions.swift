import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What a test of the grid's window reads of the library beside what the
/// harness offers (`HarnessWindow`).
extension GridWindow {
    /// Chooses the line titled `line` of the menu a right click on the card
    /// titled `title` opens.
    func chooseFromCardMenu(_ line: String, of title: String) throws {
        let card = try #require(
            recording.card(title),
            "\(title) is not drawn in view"
        )
        try HostedInput.chooseFromContextMenu(
            line,
            at: NSPoint(
                x: card.frame.midX,
                y: window.frame.height - card.frame.midY
            ),
            in: window
        )
    }

    /// The page of the person or work named `name` shows in place of the grid,
    /// with Back.
    func expectPage(of name: String) throws {
        #expect(try lists(name))
        #expect(
            buttonNames().contains { $0.hasPrefix("Back to") },
            "the window has no Back: \(buttonNames())"
        )
    }

    /// The titles of the headings and cards the grid's last pass draws.
    func headingSlots() -> [String] {
        (recording.passes().last?.slots.keys)
            .map { keys in keys.filter { $0.hasPrefix("heading") }.sorted() }
            ?? []
    }

    /// Turns on *Group by artist*, as the setup of an interaction with the
    /// grouped grid, and returns once the headings stand.
    func groupByArtist() async throws {
        try press("Group by artist", as: .checkBox)
        try await settled("the grid to group by artist") {
            !headingSlots().isEmpty
        }
    }
}

extension GridWindow {
    /// Performs `interaction` with `perform` and fails when a view type did
    /// more work than its budget.
    func checkBudget(
        _ interaction: baeWorkBudgets.Interaction,
        perform: () async throws -> Void
    ) async throws {
        let over = try await overBudget(interaction, performing: perform)
        #expect(
            over.isEmpty,
            "\(interaction):\n\(over.joined(separator: "\n"))"
        )
    }

    /// Performs `interaction` with `perform`, and, when `answer` is given,
    /// waits for the fake core to receive `expected` before it runs `answer`.
    /// Fails when a view type did more work than its budget until the last
    /// answer, or when the core received `expected`'s call other than once
    /// with `expected`'s arguments.
    func checkInteraction(
        _ interaction: baeWorkBudgets.Interaction,
        on line: OwedAnswers,
        call expected: RecordedCall,
        answer: (() async throws -> Void)? = nil,
        perform: () async throws -> Void
    ) async throws {
        let mark = line.calls.all.count
        try await checkBudget(interaction) {
            try await perform()
            if let answer {
                try await settled("core to receive \(expected)") {
                    line.calls.all.dropFirst(mark).contains(expected)
                }
                try await answer()
            }
        }
        let observed = line.calls.all.dropFirst(mark)
            .filter { $0.name == expected.name }
        #expect(observed == [expected])
    }
}
