import XCTest

final class LibraryScreenTests: XCTestCase {
    private let library = LibraryFixture(albums: [
        .init(
            title: "Paper Lanterns",
            artists: ["The Slow Orchards"],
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

    @MainActor
    func testAnAlbumOpensItsPageAndBackReturnsToTheGrid() throws {
        let app = try launchApp(library: library)
        let tile = app.buttons["Low Tide Hours, Mara Quill"]
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        tile.tap()
        XCTAssertTrue(app.buttons.containing("Harbor Lights").waitForExistence(timeout: 30))
        XCTAssertTrue(app.buttons["Play"].exists)
        app.buttons["Albums"].tap()
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
    }

    /// An album whose files only another device holds says Not on this
    /// device, and its info button opens the sheet that names that device.
    @MainActor
    func testAnAlbumOnAnotherDeviceSaysWhichDeviceHasIt() throws {
        let app = try launchApp(
            library: LibraryFixture(
                otherDevice: LibraryFixture.OtherDevice(
                    name: "Other Device",
                    albums: [
                        LibraryFixture.OtherDeviceAlbum(
                            title: "Far Shore",
                            artists: ["Mara Quill"],
                            tracks: [LibraryFixture.SilentTrack(title: "Distant Bell", seconds: 5)]
                        )
                    ]
                )
            )
        )
        let tile = app.buttons["Far Shore, Mara Quill"]
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        tile.tap()
        XCTAssertTrue(app.staticTexts["Not on this device"].waitForExistence(timeout: 30))
        app.buttons["Show where it is"].tap()
        XCTAssertTrue(app.staticTexts["On Other Device"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testASwipeFromTheEdgeClosesAnAlbum() throws {
        let app = try launchApp(library: library)
        let tile = app.buttons["Low Tide Hours, Mara Quill"]
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        tile.tap()
        let track = app.buttons.containing("Harbor Lights")
        XCTAssertTrue(track.waitForExistence(timeout: 30))
        let edge = app.coordinate(withNormalizedOffset: CGVector(dx: 0.01, dy: 0.5))
        edge.press(
            forDuration: 0.05,
            thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5))
        )
        XCTAssertTrue(tile.waitForExistence(timeout: 30))
        XCTAssertFalse(track.exists)
    }

    @MainActor
    func testTheViewMenuOpensAnArtistsPage() throws {
        let app = try launchApp(library: library)
        app.buttons["Albums"].tap()
        app.buttons["Artists"].tap()
        let artist = app.buttons.starting(with: "Mara Quill")
        XCTAssertTrue(artist.waitForExistence(timeout: 30))
        artist.tap()
        XCTAssertTrue(app.buttons.starting(with: "Low Tide Hours").waitForExistence(timeout: 30))
    }

    @MainActor
    func testComposersSaysTheLibraryHasNone() throws {
        let app = try launchApp(library: library)
        app.buttons["Albums"].tap()
        app.buttons["Composers"].tap()
        XCTAssertTrue(app.staticTexts["No composers"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testGroupByArtistHeadsEachArtistsAlbums() throws {
        let app = try launchApp(library: library)
        app.buttons["More"].tap()
        app.buttons["Group by artist"].tap()
        let heading = app.buttons.starting(with: "The Slow Orchards")
        XCTAssertTrue(heading.waitForExistence(timeout: 30))
        heading.tap()
        XCTAssertTrue(app.buttons.starting(with: "Paper Lanterns").waitForExistence(timeout: 30))
    }

    @MainActor
    func testLibrariesListsTheOpenLibrary() throws {
        let app = try launchApp()
        app.buttons["More"].tap()
        app.buttons["Libraries"].tap()
        XCTAssertTrue(app.staticTexts["Libraries"].waitForExistence(timeout: 30))
        // The staged library has no cloud home.
        let row = app.buttons.matching(NSPredicate(format: "label ENDSWITH %@", "Local only"))
        XCTAssertTrue(row.firstMatch.waitForExistence(timeout: 30))
        app.buttons["Albums"].tap()
        XCTAssertTrue(app.buttons["More"].waitForExistence(timeout: 30))
    }

    @MainActor
    func testAnEmptyLibrarySaysItHasNoAlbums() throws {
        let app = try launchApp()
        XCTAssertTrue(app.staticTexts["No albums yet"].waitForExistence(timeout: 30))
    }
}
