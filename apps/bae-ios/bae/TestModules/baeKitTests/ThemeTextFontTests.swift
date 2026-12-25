import BaeKit
import SwiftUI
import UIKit
import XCTest

/// A role has one font at a text size, which SwiftUI text and UIKit labels
/// both draw.
final class ThemeTextFontTests: XCTestCase {
    @MainActor
    func testUIKitDrawsARoleAsWideAsSwiftUIAtTheLargestTextSize() {
        let word = "Downloading"
        let host = UIHostingController(
            rootView: Text(verbatim: word)
                .themeText(.detail)
                .dynamicTypeSize(.accessibility5)
        )
        let swiftUI = host.sizeThatFits(in: CGSize(width: 1000, height: 1000)).width
        let font = ThemeText.detail.uiFont(at: .accessibility5)

        XCTAssertEqual(
            (word as NSString).size(withAttributes: [.font: font]).width,
            swiftUI,
            accuracy: 1
        )
    }
}
