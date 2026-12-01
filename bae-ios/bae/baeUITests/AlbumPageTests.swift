import XCTest

final class AlbumPageTests: XCTestCase {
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

    /// Open the album `title` by `artist` from the grid.
    @MainActor
    private func openAlbum(_ app: XCUIApplication, _ title: String, by artist: String) {
        let tile = app.buttons["\(title), \(artist)"]
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        tile.tap()
        XCTAssertTrue(app.buttons["Album options"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testMoreRatesTheAlbumAndTheHeaderShowsTheStars() throws {
        let app = try launchApp(library: library)
        openAlbum(app, "Low Tide Hours", by: "Mara Quill")
        app.buttons["Album options"].tap()
        for item in ["Shuffle", "Play next", "Add to queue", "Rate", "Delete album…"] {
            XCTAssertTrue(app.buttons[item].waitForExistence(timeout: 30), item)
        }
        app.buttons["Rate"].tap()
        // A menu row may read its VoiceOver label or its stars.
        let four = app.buttons
            .matching(
                NSPredicate(format: "label == %@ OR label == %@", "4 of 5 stars", "★★★★☆")
            )
            .firstMatch
        XCTAssertTrue(four.waitForExistence(timeout: 30))
        four.tap()
        XCTAssertTrue(app.images["4 of 5 stars"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testVoiceOverReadsTheBackButtonBeforeAlbumOptions() throws {
        let app = try launchApp(library: library)
        openAlbum(app, "Low Tide Hours", by: "Mara Quill")
        // The query lists the buttons in VoiceOver's reading order.
        let labels = app.buttons.allElementsBoundByIndex.map(\.label)
        let back = try XCTUnwrap(labels.firstIndex(of: "Albums"), "\(labels)")
        let options = try XCTUnwrap(labels.firstIndex(of: "Album options"), "\(labels)")
        XCTAssertLessThan(back, options, "\(labels)")
    }

    @MainActor
    func testDeleteAlbumAsksThenReturnsToTheGridWithoutIt() throws {
        let app = try launchApp(library: library)
        openAlbum(app, "Low Tide Hours", by: "Mara Quill")
        app.buttons["Album options"].tap()
        app.buttons["Delete album…"].tap()
        XCTAssertTrue(app.staticTexts["Delete this album?"].waitForExistence(timeout: 30))
        app.buttons["Delete"].tap()
        XCTAssertTrue(
            app.buttons["Paper Lanterns, The Cold Assassins"].waitForExistence(timeout: 30)
        )
        XCTAssertFalse(app.buttons["Low Tide Hours, Mara Quill"].exists)
    }

    @MainActor
    func testDetailsOpensAPageAndBackReturnsToTheTracks() throws {
        let app = try launchApp(library: library)
        openAlbum(app, "Low Tide Hours", by: "Mara Quill")
        app.buttons["Details"].tap()
        XCTAssertTrue(app.staticTexts["Release"].waitForExistence(timeout: 30))
        app.buttons["Back to Low Tide Hours"].tap()
        XCTAssertTrue(app.buttons["Details"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testATracksMenuOpensItsCreditsSheet() throws {
        let app = try launchApp(library: library)
        openAlbum(app, "Low Tide Hours", by: "Mara Quill")
        app.buttons["Options for Second Floor"].tap()
        app.buttons["Credits"].tap()
        XCTAssertTrue(app.staticTexts["Track 2"].waitForExistence(timeout: 30))
        app.buttons["Done"].tap()
        XCTAssertTrue(app.buttons["Details"].waitForExistence(timeout: 30))
    }
}
