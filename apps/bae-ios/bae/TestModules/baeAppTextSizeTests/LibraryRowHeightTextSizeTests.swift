import XCTest

@testable import baeAppTestSupport

/// At an accessibility text size too, a list keeps the place of a row with art
/// that it has not read as tall as the row.
final class LibraryRowHeightTextSizeTests: HostedTestCase {
    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithOneLineAtAnAccessibilityTextSize() {
        assertUnreadRowIsAsTall(subtitle: nil, at: .accessibility5)
    }

    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithTwoLinesAtAnAccessibilityTextSize() {
        assertUnreadRowIsAsTall(subtitle: "Detail", at: .accessibility5)
    }
}
