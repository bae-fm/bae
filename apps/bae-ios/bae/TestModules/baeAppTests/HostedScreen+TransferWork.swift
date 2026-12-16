import XCTest

@testable import baeAppTestSupport

extension HostedScreen {
    /// Counts one input through the app's settled state before reading its accessibility tree.
    func checkWork(
        _ interaction: Interaction,
        file: StaticString = #filePath,
        line: UInt = #line,
        input: () async throws -> Void
    ) async throws {
        let over = try await counting(String(describing: interaction)) {
            try await input()
            try await untilSettled(String(describing: interaction))
            return WorkBudgets.overBudget(interaction, counter: work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"), file: file, line: line)
    }
}
