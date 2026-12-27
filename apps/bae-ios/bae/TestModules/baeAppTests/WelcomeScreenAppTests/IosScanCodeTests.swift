import IosComponents
import SwiftUI
import XCTest

@testable import baeAppTestSupport

final class IosScanCodeTests: HostedTestCase {
    /// Where no QR code can hold what a sheet would show, it says so in the
    /// code's place.
    @MainActor
    func testACodeTooLongToDrawSaysSoAndStillOffersCopyCode() async throws {
        let screen = try await HostedScreen.viewOnFakeHost(
            IosScanCode(
                Text(verbatim: "Scan or enter the code on the new device."),
                // Longer than the largest QR code holds.
                qr: String(repeating: "a", count: 4_000),
                code: "PAIR-1234"
            ),
            for: self
        )
        _ = try await screen.element(
            .text(
                "bae could not draw the QR code. You can still copy the code."
            )
        )
        XCTAssertNil(screen.find(.image("QR code")))
        _ = try await screen.element(.button("Copy code"))
    }
}
