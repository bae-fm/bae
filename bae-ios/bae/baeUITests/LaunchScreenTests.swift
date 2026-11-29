import XCTest

/// The app launched on an iPhone with no library shows the launch screen of
/// a launch that brought up its host: the wordmark and how many libraries
/// are on this device.
final class LaunchScreenTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testALaunchShowsTheLibrariesOnThisDevice() {
        let app = XCUIApplication()
        // A fresh temporary bae directory, which holds no library.
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        app.launch()
        XCTAssertTrue(app.staticTexts["bae"].waitForExistence(timeout: 30))
        XCTAssertTrue(
            app.staticTexts["0 libraries on this device."].waitForExistence(timeout: 30)
        )
    }
}
