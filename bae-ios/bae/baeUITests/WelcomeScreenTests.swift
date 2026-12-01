import XCTest

final class WelcomeScreenTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testANewIPhoneOffersScanCodeAndEnterCode() throws {
        let app = try launchAppWithNoLibrary()
        XCTAssertTrue(app.buttons["Scan code"].waitForExistence(timeout: 30))
        XCTAssertTrue(app.buttons["Enter code"].exists)
    }

    @MainActor
    func testContinueIsOffUntilTheCodeFieldHoldsText() throws {
        let app = try launchAppWithNoLibrary()
        let enterCode = app.buttons["Enter code"]
        XCTAssertTrue(enterCode.waitForExistence(timeout: 30))
        enterCode.tap()
        let continueButton = app.buttons["Continue"]
        XCTAssertTrue(continueButton.waitForExistence(timeout: 30))
        XCTAssertFalse(continueButton.isEnabled)
        app.typeText("ABCD")
        XCTAssertTrue(continueButton.isEnabled)
    }

    @MainActor
    func testScanCodeOpensTheScannerAndCancelReturns() throws {
        let app = try launchAppWithNoLibrary()
        let scanCode = app.buttons["Scan code"]
        XCTAssertTrue(scanCode.waitForExistence(timeout: 30))
        scanCode.tap()
        let instructions = app.staticTexts[
            "Scan a restore code shown in bae on one of your devices, or an invite."
        ]
        XCTAssertTrue(instructions.waitForExistence(timeout: 30))
        app.buttons["Cancel"].tap()
        XCTAssertTrue(scanCode.waitForExistence(timeout: 30))
        XCTAssertFalse(instructions.exists)
    }

    @MainActor
    func testACodeThatDoesNotReadSaysSoOnTheSheet() throws {
        let app = try launchAppWithNoLibrary()
        let enterCode = app.buttons["Enter code"]
        XCTAssertTrue(enterCode.waitForExistence(timeout: 30))
        enterCode.tap()
        let continueButton = app.buttons["Continue"]
        XCTAssertTrue(continueButton.waitForExistence(timeout: 30))
        app.typeText("not a code")
        continueButton.tap()
        XCTAssertTrue(
            app.staticTexts["Something went wrong with your settings."]
                .waitForExistence(timeout: 30)
        )
        XCTAssertTrue(continueButton.exists)
    }

    @MainActor
    func testRemovingTheOpenLibraryReturnsToANewIPhonesWelcome() throws {
        let app = try launchApp()
        app.buttons["More"].tap()
        app.buttons["Libraries"].tap()
        XCTAssertTrue(app.staticTexts["Libraries"].waitForExistence(timeout: 30))
        let rowMenu = app.buttons.starting(with: "Options for")
        XCTAssertTrue(rowMenu.waitForExistence(timeout: 30))
        rowMenu.tap()
        app.buttons["Remove…"].tap()
        let remove = app.buttons["Remove"]
        XCTAssertTrue(remove.waitForExistence(timeout: 60))
        remove.tap()
        XCTAssertTrue(app.buttons["Scan code"].waitForExistence(timeout: 60))
        XCTAssertTrue(app.buttons["Enter code"].exists)
    }
}
