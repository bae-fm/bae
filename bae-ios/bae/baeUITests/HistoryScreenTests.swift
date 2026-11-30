import XCTest

final class HistoryScreenTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testThePersonsMenuOpensAnEmptyHistory() throws {
        let app = try launchApp()
        let picture = app.buttons["Your menu"]
        XCTAssertTrue(picture.waitForExistence(timeout: 30))
        picture.tap()
        app.buttons["History"].tap()
        XCTAssertTrue(app.staticTexts["No plays yet"].waitForExistence(timeout: 30))

        let whose = app.buttons["Everyone"]
        XCTAssertTrue(whose.waitForExistence(timeout: 30))
        whose.tap()
        XCTAssertTrue(app.buttons["UI Test"].waitForExistence(timeout: 30))
        let everyone = app.buttons.matching(NSPredicate(format: "label == %@", "Everyone"))
        XCTAssertGreaterThanOrEqual(everyone.count, 2)
    }
}
