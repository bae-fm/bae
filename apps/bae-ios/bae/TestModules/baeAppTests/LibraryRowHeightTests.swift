import BaeKit
import BaeKitServices
import SwiftUI
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// A list keeps the place of a row with art that it has not read, which is as
/// tall as the row, so that nothing below it moves when the row arrives.
final class LibraryRowHeightTests: HostedTestCase {
    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithOneLine() {
        assertUnreadRowIsAsTall(subtitle: nil, at: .large)
    }

    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithOneLineAtAnAccessibilityTextSize() throws {
        try skipWhereNoTextScales()

        assertUnreadRowIsAsTall(subtitle: nil, at: .accessibility5)
    }

    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithTwoLines() {
        assertUnreadRowIsAsTall(subtitle: "Detail", at: .large)
    }

    @MainActor
    func testAnUnreadRowIsAsTallAsARowWithTwoLinesAtAnAccessibilityTextSize() throws {
        try skipWhereNoTextScales()

        assertUnreadRowIsAsTall(subtitle: "Detail", at: .accessibility5)
    }

    @MainActor
    private func assertUnreadRowIsAsTall(
        subtitle: String?,
        at size: DynamicTypeSize,
        line: UInt = #line
    ) {
        let row = IosLibraryRow(
            title: "Name",
            subtitle: subtitle,
            art: .picture(nil),
            action: {}
        )
        XCTAssertEqual(
            height(of: IosLibraryRowPlaceholder(), at: size),
            height(of: row, at: size),
            accuracy: 0.5,
            line: line
        )
    }

    /// How tall `view` is in a list 390 points wide at the text size `size`.
    @MainActor
    private func height(of view: some View, at size: DynamicTypeSize) -> CGFloat {
        UIHostingController(
            rootView:
                view
                .dynamicTypeSize(size)
                .environment(ImageStore())
        )
        .sizeThatFits(in: CGSize(width: 390, height: 1000))
        .height
    }
}
