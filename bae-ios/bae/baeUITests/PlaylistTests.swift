import XCTest

final class PlaylistTests: XCTestCase {
    private let library = LibraryFixture(albums: [
        .init(
            title: "Low Tide Hours",
            artists: ["Mara Quill"],
            tracks: ["Harbor Lights", "Second Floor"]
        )
    ])

    override func setUp() {
        continueAfterFailure = false
    }

    /// Open Playlists from the person's menu.
    @MainActor
    private func openPlaylists(_ app: XCUIApplication) {
        let picture = app.buttons["UI Test"]
        XCTAssertTrue(picture.waitForExistence(timeout: 30))
        picture.tap()
        app.buttons["Playlists"].tap()
    }

    /// Make the playlist `name` from Playlists and return once its page
    /// shows.
    @MainActor
    private func newPlaylist(_ app: XCUIApplication, named name: String) {
        let create = app.buttons["New playlist"]
        XCTAssertTrue(create.waitForExistence(timeout: 30))
        create.tap()
        let done = app.buttons["Done"]
        XCTAssertTrue(done.waitForExistence(timeout: 30))
        XCTAssertFalse(done.isEnabled)
        let field = app.textFields["Name"]
        field.tap()
        field.typeText(name)
        XCTAssertTrue(done.isEnabled)
        done.tap()
        XCTAssertTrue(app.buttons["Playlist options"].waitForExistence(timeout: 30))
        XCTAssertTrue(app.staticTexts[name].waitForExistence(timeout: 30))
    }

    /// Add the album page's track at `index` to the playlist `name` through
    /// the track's More, and return once the sheet has closed.
    @MainActor
    private func addTrack(_ app: XCUIApplication, at index: Int, to name: String) {
        let more = app.buttons
            .matching(NSPredicate(format: "label == %@", "Track options"))
            .element(boundBy: index)
        XCTAssertTrue(more.waitForExistence(timeout: 30))
        more.tap()
        app.buttons["Add to playlist…"].tap()
        let target = app.buttons.starting(with: name)
        XCTAssertTrue(target.waitForExistence(timeout: 30))
        target.tap()
        let closed = expectation(
            for: NSPredicate(format: "exists == false"),
            evaluatedWith: app.staticTexts["Add to playlist"]
        )
        wait(for: [closed], timeout: 30)
    }

    /// The playlist `name`'s page, opened from the library through the
    /// person's menu.
    @MainActor
    private func openPlaylist(_ app: XCUIApplication, named name: String) {
        app.buttons["Albums"].tap()
        openPlaylists(app)
        let row = app.buttons.starting(with: name)
        XCTAssertTrue(row.waitForExistence(timeout: 30))
        row.tap()
        XCTAssertTrue(app.buttons["Playlist options"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testNewPlaylistOpensItsPageAndATrackGoesIntoIt() throws {
        let app = try launchApp(library: library)
        openPlaylists(app)
        XCTAssertTrue(app.staticTexts["No playlists yet"].waitForExistence(timeout: 30))
        newPlaylist(app, named: "Night Drive")

        app.buttons["Playlists"].tap()
        app.buttons["Albums"].tap()
        app.buttons["Low Tide Hours, Mara Quill"].tap()
        addTrack(app, at: 0, to: "Night Drive")
        openPlaylist(app, named: "Night Drive")
        XCTAssertTrue(app.buttons.starting(with: "Harbor Lights").waitForExistence(timeout: 30))
    }

    @MainActor
    func testEditRenamesThePlaylistAndDeleteReturnsToPlaylists() throws {
        let app = try launchApp(library: library)
        openPlaylists(app)
        newPlaylist(app, named: "Night Drive")

        app.buttons["Playlist options"].tap()
        app.buttons["Edit playlist…"].tap()
        let field = app.textFields["Name"]
        XCTAssertTrue(field.waitForExistence(timeout: 30))
        // A tap past the end of the name puts the cursor after it.
        field.coordinate(withNormalizedOffset: CGVector(dx: 0.95, dy: 0.5)).tap()
        field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: 20))
        field.typeText("Long Road")
        app.buttons["Done"].tap()
        XCTAssertTrue(app.staticTexts["Long Road"].waitForExistence(timeout: 30))

        app.buttons["Playlist options"].tap()
        app.buttons["Delete playlist…"].tap()
        XCTAssertTrue(app.staticTexts["Delete Long Road?"].waitForExistence(timeout: 30))
        app.buttons["Delete"].tap()
        XCTAssertTrue(app.staticTexts["No playlists yet"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testALongPressAndADragMovesAnEntry() throws {
        let app = try launchApp(library: library)
        openPlaylists(app)
        newPlaylist(app, named: "Night Drive")
        app.buttons["Playlists"].tap()
        app.buttons["Albums"].tap()
        app.buttons["Low Tide Hours, Mara Quill"].tap()
        addTrack(app, at: 0, to: "Night Drive")
        addTrack(app, at: 1, to: "Night Drive")
        openPlaylist(app, named: "Night Drive")

        let first = app.buttons.starting(with: "Harbor Lights")
        let second = app.buttons.starting(with: "Second Floor")
        XCTAssertTrue(second.waitForExistence(timeout: 30))
        XCTAssertLessThan(first.frame.minY, second.frame.minY)
        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(
                forDuration: 1.0,
                thenDragTo: second.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 1.2)),
                // The list lifts the row only after the press, and drops it
                // where the drag ends only once it has followed the drag.
                withVelocity: .slow,
                thenHoldForDuration: 0.5
            )
        let moved = expectation(
            for: NSPredicate { _, _ in first.frame.minY > second.frame.minY },
            evaluatedWith: nil
        )
        wait(for: [moved], timeout: 30)
    }
}
