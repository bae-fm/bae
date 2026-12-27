import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The app tells a hosted test when it has settled after an interaction, and
/// the test reads what the interaction did only then.
final class SettledTests: HostedTestCase {
    @MainActor
    func testBeginningMenuTrackingWithoutAMenuFailsTheTest() async throws {
        try expectMissingMenu("NSMenuDidBeginTrackingNotification")
    }

    @MainActor
    func testEndingMenuTrackingWithoutAMenuFailsTheTest() async throws {
        try expectMissingMenu("NSMenuDidEndTrackingNotification")
    }

    @MainActor
    private func expectMissingMenu(_ notification: String) throws {
        let appKit = MacAppKit(foreground: try foregroundSession())
        XCTExpectFailure("AppKit menu tracking notifications must name a menu") {
            withExtendedLifetime(appKit) {
                NotificationCenter.default.post(name: Notification.Name(notification), object: nil)
            }
        }
    }

    /// The More menu opens, and once the app has settled its Settings
    /// row shows, and the app is still settled when the test reads it again.
    @MainActor
    func testTheMenuShowsItsRowsOnceTheAppHasSettled() async throws {
        let screen = try await HostedScreen.fakeLibrary(
            FakeLibrary(),
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        try await screen.untilSettled("the library to settle")
        try await screen.tap(.button("More"))
        try await screen.waitForMenuTracking()
        try await screen.untilSettled("the menu to settle")
        XCTAssertNotNil(screen.find(.button("Settings")), "The More menu should show Settings.")
        try await screen.untilSettled("the menu to stay settled")
        XCTAssertNotNil(
            screen.find(.button("Settings")),
            "The More menu should still show Settings."
        )
        try await screen.closeMenu()
    }
}
