import XCTest

@testable import baeAppTestSupport

/// The welcome's code sheet and scanner, shown over the iPhone's library,
/// which the welcome lists: Add library opens Scan code and Enter code.
final class WelcomeScreenTests: XCTestCase {
    /// Opens Enter code from Add library.
    @MainActor
    private func openEnterCode() async throws -> HostedScreen {
        let screen = try await HostedScreen.welcome(for: self)
        try await screen.tap(.button("Add library"))
        try await screen.settledTap(.button("Enter code"))
        return screen
    }

    @MainActor
    func testContinueIsOffUntilTheCodeFieldHoldsText() async throws {
        let screen = try await openEnterCode()
        let continueShown = try XCTUnwrap(screen.find(.button("Continue")))
        XCTAssertFalse(continueShown.isEnabled)
        try await screen.type("ABCD")
        try await screen.wait(for: "Continue to turn on") {
            screen.find(.button("Continue"))?.isEnabled == true
        }
    }

    @MainActor
    func testScanCodeOpensTheScannerAndCancelReturns() async throws {
        let screen = try await HostedScreen.welcome(for: self)
        try await screen.tap(.button("Add library"))
        try await screen.settledTap(.button("Scan code"))
        let instructions = HostedQuery.text(
            "Scan a restore code shown in bae on one of your devices, or an invite."
        )
        XCTAssertNotNil(screen.find(instructions))
        try await screen.settledTap(.button("Cancel"))
        XCTAssertNotNil(screen.find(.button("Add library")))
        XCTAssertNil(screen.find(instructions))
    }

    @MainActor
    func testACodeThatDoesNotReadSaysSoOnTheSheet() async throws {
        let screen = try await openEnterCode()
        _ = try await screen.element(.button("Continue"))
        try await screen.type("not a code")
        try await screen.tap(.button("Continue"))
        _ = try await screen.element(.text("Something went wrong with your settings."))
        XCTAssertNotNil(screen.find(.button("Continue")))
    }
}
