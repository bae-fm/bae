import BaeKit
import BaeKitServices
import SwiftUI
import XCTest

@testable import IosComponents

extension HostedTestCase {
    /// Expects a row's placeholder, which a list shows until it reads the row,
    /// as tall as the row with `subtitle` at the text size `size`.
    @MainActor
    func assertUnreadRowIsAsTall(
        subtitle: String?,
        at size: DynamicTypeSize,
        file: StaticString = #filePath,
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
            file: file,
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
