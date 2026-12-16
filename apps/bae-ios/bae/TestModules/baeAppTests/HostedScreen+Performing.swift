import XCTest

@testable import baeAppTestSupport

extension HostedScreen {
    /// Counts the work of the views while `act` performs `interaction` and the
    /// app settles, then checks that `condition` holds, and returns each view that did
    /// more than its budget (`WorkBudgets`). The counts are read before the
    /// test reads the window's accessibility tree, whose reads make views of
    /// their own.
    func performing(
        _ interaction: Interaction,
        settling what: String,
        until condition: () -> Bool = { true },
        _ act: () async throws -> Void
    ) async throws -> [String] {
        try await counting(what) {
            try await act()
            try await untilSettled(what, condition)
            return WorkBudgets.overBudget(interaction, counter: work)
        }
    }
}
