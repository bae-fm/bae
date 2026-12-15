import XCTest

@testable import baeAppTestSupport

/// The app tells a hosted test when it has settled after an interaction, and
/// the test reads what the interaction did only then.
final class SettledTests: XCTestCase {
    @MainActor
    func testBeginningMenuTrackingWithoutAMenuFailsTheTest() async {
        expectMissingMenu("NSMenuDidBeginTrackingNotification")
    }

    @MainActor
    func testEndingMenuTrackingWithoutAMenuFailsTheTest() async {
        expectMissingMenu("NSMenuDidEndTrackingNotification")
    }

    @MainActor
    private func expectMissingMenu(_ notification: String) {
        let appKit = MacAppKit()
        XCTExpectFailure("AppKit menu tracking notifications must name a menu") {
            withExtendedLifetime(appKit) {
                NotificationCenter.default.post(name: Notification.Name(notification), object: nil)
            }
        }
    }

    /// The person's menu opens, and once the app has settled its Playlists
    /// row shows, and the app is still settled when the test reads it again.
    @MainActor
    func testTheMenuShowsItsRowsOnceTheAppHasSettled() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.untilSettled("the library to settle")
        try await screen.tap(.button("Your menu"))
        try await screen.untilSettled("the menu to show Playlists") {
            screen.find(.button("Playlists")) != nil
        }
        XCTAssertNotNil(screen.find(.button("Playlists")))
        try await screen.untilSettled("the menu to stay settled")
        try await screen.closeMenu()
    }
}
