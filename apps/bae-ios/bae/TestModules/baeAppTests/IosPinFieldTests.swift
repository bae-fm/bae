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

    /// A number reads from left to right in Arabic and Hebrew too, and the
    /// boxes as a group start at the right there, where the sheet's text does.
    @MainActor
    func testAPinReadsLeftToRightInARightToLeftLayout() async throws {
        let rightToLeft = try await picture(
            of: ShownPin().environment(\.layoutDirection, .rightToLeft)
        )
        let leftToRightAtTheRight = try await picture(
            of: ShownPin().fixedSize().frame(maxWidth: .infinity, alignment: .trailing)
        )
        XCTAssertEqual(rightToLeft, leftToRightAtTheRight)
    }

    /// What the window draws once `view` has settled in it.
    @MainActor
    private func picture(of view: some View) async throws -> Data {
        let screen = try await HostedScreen.viewOnFakeHost(view, for: self)
        try await screen.untilSettled("the PIN field to draw")
        let window = screen.window
        return UIGraphicsImageRenderer(bounds: window.bounds)
            .pngData { _ in
                window.drawHierarchy(in: window.bounds, afterScreenUpdates: true)
            }
    }
}

/// A PIN field with every digit typed and no focus, so no caret blinks in its
/// picture.
private struct ShownPin: View {
    @FocusState
    private var focused: Bool

    var body: some View {
        IosPinField(code: .constant("1234"), digits: 4, label: Text("PIN"), focus: $focused)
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
