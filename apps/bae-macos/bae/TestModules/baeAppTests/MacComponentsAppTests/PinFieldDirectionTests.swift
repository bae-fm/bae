import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct PinFieldDirectionTests {
    /// A number reads from left to right in Arabic and Hebrew too, and the
    /// boxes as a group start at the right there, where the sheet's text does.
    @Test(
        "a PIN's first digit is in the leftmost box in a right-to-left layout"
    )
    func aPinReadsLeftToRightInARightToLeftLayout() async throws {
        let field = MacPinField(digits: 4, value: .constant("1234"))
            .environment(BugReports.recording())
        let size = NSSize(width: 300, height: 60)
        let rightToLeft = try await SnapshotTestSupport.picture(
            of: field.environment(\.layoutDirection, .rightToLeft),
            size: size
        )
        let leftToRightAtTheRight = try await SnapshotTestSupport.picture(
            of: field.fixedSize()
                .frame(maxWidth: .infinity, alignment: .trailing),
            size: size
        )
        #expect(rightToLeft == leftToRightAtTheRight)
    }
}
