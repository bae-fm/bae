import XCTest

/// The launches the app's hosted tests (baeAppTests) cannot reach, since
/// they run inside a bae already started on a library: the first launch on
/// a new iPhone, a launch into a library, and the removal of the open library,
/// which ends that library for the rest of the run.
final class LaunchTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testANewIPhoneOffersScanCodeAndEnterCode() throws {
        let app = try launchAppWithNoLibrary()
        XCTAssertTrue(app.buttons["Scan code"].appears(timeout: 30))
        XCTAssertTrue(app.buttons["Enter code"].exists)
    }

    @MainActor
    func testAnEmptyLibrarySaysItHasNoAlbums() throws {
        let app = try launchApp()
        XCTAssertTrue(app.staticTexts["No albums yet"].appears(timeout: 30))
    }

    @MainActor
    func testRemovingTheOpenLibraryReturnsToANewIPhonesWelcome() throws {
        let app = try launchApp()
        app.buttons["More"].tap()
        app.buttons["Libraries"].tap()
        XCTAssertTrue(app.staticTexts["Libraries"].appears(timeout: 30))
        let rowMenu = app.buttons.starting(with: "Options for")
        XCTAssertTrue(rowMenu.appears(timeout: 30))
        rowMenu.tap()
        app.buttons["Remove…"].tap()
        let remove = app.buttons["Remove"]
        XCTAssertTrue(remove.appears(timeout: 60))
        remove.tap()
        XCTAssertTrue(app.buttons["Scan code"].appears(timeout: 60))
        XCTAssertTrue(app.buttons["Enter code"].exists)
    }
}
