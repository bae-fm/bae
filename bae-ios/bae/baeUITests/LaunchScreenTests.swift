import XCTest

/// The app as it ships, launched with nothing added, shows the launch screen
/// of a launch that brought up its host: the wordmark and how many libraries
/// are on this device.
final class LaunchScreenTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testALaunchShowsTheLibrariesOnThisDevice() {
        let app = XCUIApplication()
        app.launch()
        XCTAssertTrue(app.staticTexts["bae"].waitForExistence(timeout: 30))
        // The simulator's container can keep libraries from an earlier run.
        let count = app.staticTexts
            .matching(
                NSPredicate(format: "label MATCHES %@", "[0-9]+ libraries on this device\\.")
            )
            .firstMatch
        XCTAssertTrue(count.waitForExistence(timeout: 30))
    }
}
