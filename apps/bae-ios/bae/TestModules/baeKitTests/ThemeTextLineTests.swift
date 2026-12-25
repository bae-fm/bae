import BaeKit
import SwiftUI
import XCTest

/// The boards give each line of a role its line height, so words are a whole
/// number of line heights tall, with nothing added by the pixel rounding of
/// the font's own line.
final class ThemeTextLineTests: XCTestCase {
    @MainActor
    func testOneLineIsExactlyTheRolesLineHeight() {
        XCTAssertEqual(height(of: "Ag"), ThemeText.body.iOSLine, accuracy: 0.01)
    }

    @MainActor
    func testFourLinesAreExactlyFourLineHeights() {
        XCTAssertEqual(height(of: "Ag\nAg\nAg\nAg"), 4 * ThemeText.body.iOSLine, accuracy: 0.01)
    }

    @MainActor
    func testFourLinesAreFourLineHeightsAtAnAccessibilityTextSize() {
        XCTAssertEqual(
            height(of: "Ag\nAg\nAg\nAg", at: .accessibility1),
            4 * ThemeText.body.uiLineHeight(at: .accessibility1),
            accuracy: 0.5
        )
    }

    /// How tall `words` are in the body role at the text size `size`.
    @MainActor
    private func height(of words: String, at size: DynamicTypeSize = .large) -> CGFloat {
        let host = UIHostingController(
            rootView: Text(verbatim: words)
                .themeText(.body)
                .dynamicTypeSize(size)
        )
        return host.sizeThatFits(in: CGSize(width: 300, height: 1000)).height
    }
}
