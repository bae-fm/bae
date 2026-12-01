import XCTest

final class SearchTests: XCTestCase {
    private let library = LibraryFixture(albums: [
        .init(
            title: "Paper Lanterns",
            artists: ["The Cold Assassins"],
            tracks: ["First Light", "Lantern Song"]
        ),
        .init(
            title: "Low Tide Hours",
            artists: ["Mara Quill"],
            tracks: ["Harbor Lights", "Second Floor"]
        ),
    ])

    override func setUp() {
        continueAfterFailure = false
    }

    /// Open Search from the library screen's field and return the field
    /// that takes the text.
    @MainActor
    private func openSearch(_ app: XCUIApplication) -> XCUIElement {
        app.descendants(matching: .any)
            .containing("Search albums, tracks, composers, and works")
            .tap()
        let field = app.textFields["Search"]
        XCTAssertTrue(field.waitForExistence(timeout: 30))
        return field
    }

    @MainActor
    func testAnAlbumsTitleFindsItAndOpensItsPage() throws {
        let app = try launchApp(library: library)
        XCTAssertTrue(app.buttons["Low Tide Hours, Mara Quill"].waitForExistence(timeout: 30))
        openSearch(app).typeText("Paper Lant")
        XCTAssertTrue(app.staticTexts["Albums"].waitForExistence(timeout: 30))
        let result = app.buttons.starting(with: "Paper Lanterns")
        XCTAssertTrue(result.waitForExistence(timeout: 30))
        XCTAssertFalse(app.buttons["Low Tide Hours, Mara Quill"].exists)
        result.tap()
        XCTAssertTrue(app.buttons.containing("Lantern Song").waitForExistence(timeout: 30))
    }

    @MainActor
    func testTextThatMatchesNothingSaysSoAndCancelReturnsToTheGrid() throws {
        let app = try launchApp(library: library)
        let tile = app.buttons["Low Tide Hours, Mara Quill"]
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        openSearch(app).typeText("zzqx")
        XCTAssertTrue(app.staticTexts["No results for zzqx"].waitForExistence(timeout: 30))
        app.buttons["Cancel"].tap()
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        XCTAssertFalse(app.textFields["Search"].exists)
    }
}
