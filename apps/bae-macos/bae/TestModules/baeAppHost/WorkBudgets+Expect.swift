import Testing

@testable import BaeKitViews
@testable import baeWorkBudgets

extension WorkBudgets {
    /// Fails the test, naming `interaction`, when a view type did more work on
    /// `counter` than the interaction's budget allows.
    @MainActor
    static func expectWithin(
        _ interaction: baeWorkBudgets.Interaction,
        counter: ViewWorkCounter,
        sourceLocation: SourceLocation = #_sourceLocation
    ) {
        let over = overBudget(interaction, counter: counter)
        #expect(
            over.isEmpty,
            "\(interaction): \(over.joined(separator: "\n"))",
            sourceLocation: sourceLocation
        )
    }
}
