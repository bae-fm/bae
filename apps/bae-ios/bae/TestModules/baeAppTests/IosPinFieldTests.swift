import IosComponents
import SwiftUI
import XCTest

@testable import baeAppTestSupport

final class IosPinFieldTests: HostedTestCase {
    @MainActor
    func testThePinFieldShowsOnlyAsciiDigits() async throws {
        let screen = try await HostedScreen.viewOnFakeHost(PinEntry(), for: self)
        let pin = HostedQuery.field("PIN")
        let before = try await screen.settledBodies(of: "IosPinField")
        try await screen.type("０٤82", into: pin)
        let after = try await screen.settledBodies(of: "IosPinField")
        XCTAssertEqual(screen.find(pin)?.value, "82")
        XCTAssertLessThanOrEqual(after - before, 2)
    }
}

private struct PinEntry: View {
    @State
    private var code = ""
    @FocusState
    private var focused: Bool

    var body: some View {
        IosPinField(code: $code, digits: 4, label: Text("PIN"), focus: $focused)
            .onAppear { focused = true }
    }
}
