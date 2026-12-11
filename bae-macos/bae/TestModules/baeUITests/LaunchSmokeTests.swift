import XCTest

@testable import ShotsHarness
@testable import baeTestLimits

/// The app as the OS starts and drives it: it launches, opens its library,
/// takes the OS's clicks and keys, and quits. Every other test of the app's
/// windows runs inside a started bae, where it sends events to its own window.
/// One launch serves all of it, and the quit ends it.
final class LaunchSmokeTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testLaunchesOpensItsLibraryTakesTheOSsInputAndQuits() throws {
        let app = try launchApp()
        let window = app.windows.firstMatch
        XCTAssertTrue(window.appears())
        // The empty library's own words.
        XCTAssertTrue(app.staticTexts["No albums"].appears())

        window.sectionTab("Import").click()
        XCTAssertTrue(
            app.staticTexts["Add a folder to import music from"].appears()
        )

        // The search field takes the focus from its key and the text typed.
        app.typeKey("/", modifierFlags: [])
        app.typeText("Album")
        let field = app.searchFields
            .matching(NSPredicate(format: "label == %@", "Search"))
            .firstMatch
        XCTAssertTrue(field.appears())
        XCTAssertEqual(field.value as? String, "Album")

        app.typeKey("q", modifierFlags: .command)
        XCTAssertTrue(app.wait(for: .notRunning, timeout: HangGuard.seconds))
    }
}
