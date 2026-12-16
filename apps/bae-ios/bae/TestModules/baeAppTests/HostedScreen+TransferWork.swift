import XCTest

@testable import baeAppTestSupport

extension HostedScreen {
    /// Counts one input through the app's settled state before reading its accessibility tree.
    func checkWork(
        _ interaction: Interaction,
        setupIsSettled: Bool = false,
        file: StaticString = #filePath,
        line: UInt = #line,
        input: () async throws -> Void
    ) async throws {
        let over = try await counting(
            String(describing: interaction),
            setupIsSettled: setupIsSettled
        ) {
            try await input()
            try await untilSettled(String(describing: interaction))
            return WorkBudgets.overBudget(interaction, counter: work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"), file: file, line: line)
    }

    func checkWork(
        _ interaction: Interaction,
        activating query: HostedQuery,
        setupIsSettled: Bool = false,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        let target = try await element(query, file: file, line: line)
        try await checkWork(interaction, setupIsSettled: setupIsSettled, file: file, line: line) {
            try await activate(target)
        }
    }
}
