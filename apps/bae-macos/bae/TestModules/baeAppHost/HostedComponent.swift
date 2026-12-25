import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A component hosted in a window of its own over a fake core, with the count
/// of its views' work.
@MainActor
struct HostedComponent {
    let window: NSWindow
    /// The view that hosts the component.
    let host: NSView
    let answers: OwedAnswers
    private let viewWork: ViewWorkCounter

    /// Hosts `view` in a window of `size`, with a stack for its alerts, which
    /// show with no animation, and runs `body` once the screen has settled.
    static func hosting(
        _ view: some View,
        size: NSSize,
        answers: OwedAnswers = OwedAnswers(),
        _ body: (HostedComponent) async throws -> Void
    ) async throws {
        defer { answers.close() }
        let viewWork = ViewWorkCounter()
        let bugReports = BugReports.recording()
        try await SnapshotTestSupport.withHostedWindow(
            view
                .layerEnvironment {
                    $0.environment(\.viewWorkCounter, viewWork)
                        .environment(bugReports)
                }
                .modalWindows(
                    ModalWindows(animates: false, bugReporter: bugReports)
                ),
            size: size,
            fake: answers
        ) { window, host in
            try await body(
                HostedComponent(
                    window: window,
                    host: host,
                    answers: answers,
                    viewWork: viewWork
                )
            )
        }
    }

    /// Hands on the fake's answers until the screen settles, then checks
    /// `condition`, which `what` names.
    func settle(
        _ what: String = "the screen to settle",
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        try await Wait.untilSettled(
            what,
            window: window,
            fake: answers,
            condition
        )
    }

    /// How many instances of the views of type `view` ran their body in the
    /// last interaction.
    func bodiesRun(of view: String) -> Int {
        viewWork.work(of: view)?.instances ?? 0
    }

    /// Performs `interaction` with `input`, waits until the screen has
    /// settled, and checks that the views stayed within their work budgets
    /// and that core took exactly `expected` calls.
    func interact(
        _ interaction: baeWorkBudgets.Interaction,
        calls expected: [RecordedCall] = [],
        _ input: () async throws -> Void
    ) async throws {
        let taken = try await counted(interaction, input)
        #expect(taken == expected)
    }

    /// As `interact(_:calls:_:)`, for calls whose arguments come from the
    /// window's layout, such as a picture's size: core took exactly the calls
    /// named `callNames`.
    func interact(
        _ interaction: baeWorkBudgets.Interaction,
        callNames: [String],
        _ input: () async throws -> Void
    ) async throws {
        let taken = try await counted(interaction, input)
        #expect(taken.map(\.name) == callNames)
    }

    /// Performs `interaction` with `input`, checks the views' work budgets,
    /// and returns the calls core took.
    private func counted(
        _ interaction: baeWorkBudgets.Interaction,
        _ input: () async throws -> Void
    ) async throws -> [RecordedCall] {
        try await settle()
        let before = answers.calls.all.count
        try await CountedInteraction.run(
            "\(interaction)",
            counter: viewWork,
            settle: { try await settle() },
            body: {
                try await input()
                try await settle()
            }
        )
        WorkBudgets.expectWithin(interaction, counter: viewWork)
        return Array(answers.calls.all.dropFirst(before))
    }

    /// The elements of the window's tree, which lists those of a sheet on it.
    func elements() throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.read(
            of: window,
            subject: "the hosted component"
        )
        .nodes
    }

    /// The words of the window's texts, with the no-break spaces that keep a
    /// line's last words together read as plain ones.
    func words() throws -> [String] {
        try elements().compactMap(\.textWords)
            .map { $0.replacingOccurrences(of: "\u{00a0}", with: " ") }
    }

    /// The one element named `name`, or saying it.
    func element(_ name: String) throws -> AccessibilityTree.Node {
        let all = try elements()
        let found = all.filter {
            $0.names.contains(name) || $0.textWords == name
        }
        try #require(
            found.count == 1,
            "\(found.count) elements are named \(name): \(all.map { "\($0.role) \($0.names) \($0.valueWords ?? "")" })"
        )
        return found[0]
    }

    /// The first text field named `name`.
    func textField(_ name: String) throws -> AccessibilityTree.Node {
        try #require(
            try elements()
                .first {
                    $0.role == NSAccessibility.Role.textField.rawValue
                        && $0.names.contains(name)
                },
            "no text field is named \(name)"
        )
    }

    /// Clicks the text field named `name` and waits until a field takes the
    /// keys.
    func focusTextField(_ name: String) async throws {
        try HostedInput.click(try textField(name), in: window)
        try await settle("the \(name) field to take the keys") {
            window.firstResponder is NSTextView
        }
    }

    /// Clicks the middle of the element named `name`, which is in `sheet`
    /// when one is given.
    func click(_ name: String, in sheet: NSWindow? = nil) throws {
        try HostedInput.click(try element(name), in: sheet ?? window)
    }
}
