import XCTest

@testable import baeAppTestSupport

/// A list keeps the place of a row with art that it has not read, which is as
/// tall as the row, so that nothing below it moves when the row arrives.
final class LibraryRowHeightTests: HostedTestCase {
    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithOneLine() {
        assertUnreadRowIsAsTall(subtitle: nil, at: .large)
    }

    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithTwoLines() {
        assertUnreadRowIsAsTall(subtitle: "Detail", at: .large)
    }
}
