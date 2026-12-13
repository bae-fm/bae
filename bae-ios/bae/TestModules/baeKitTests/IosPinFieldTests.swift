import SwiftUI
import XCTest

@testable import IosComponents

final class IosPinFieldTests: XCTestCase {
    @MainActor
    func testThePinFieldKeepsOnlyAsciiDigits() {
        var code = ""
        let field = IosPinField(
            code: Binding(get: { code }, set: { code = $0 }),
            digits: 4,
            label: Text("PIN")
        )

        field.digitsOnly.wrappedValue = "０٤82"

        XCTAssertEqual(code, "82")
    }
}
