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

    /// How tall `words` are in the body role at the default text size.
    @MainActor
    private func height(of words: String) -> CGFloat {
        let host = UIHostingController(
            rootView: Text(verbatim: words)
                .themeText(.body)
                .dynamicTypeSize(.large)
        )
        return host.sizeThatFits(in: CGSize(width: 300, height: 1000)).height
    }
}
