import XCTest

@testable import baeAppTestSupport

extension HostedTestCase {
    /// Runs `change` and checks that the row of `name` stands where it stood.
    @MainActor
    func assertStays(
        _ name: String,
        on screen: HostedScreen,
        _ change: () throws -> Void,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await screen.untilSettled("the list to scroll")
        let before = try await screen.element(.any(containing: name)).frame
        try change()
        try await screen.untilSettled("the list to take the new rows")
        let after = try XCTUnwrap(
            screen.find(.any(containing: name)),
            "\(name) left the screen",
            file: file,
            line: line
        )
        .frame
        XCTAssertEqual(after.minY, before.minY, accuracy: 0.5, file: file, line: line)
    }
}
