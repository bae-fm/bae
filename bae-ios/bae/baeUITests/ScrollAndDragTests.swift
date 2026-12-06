import XCTest

/// The scrolls and drags that move a screen's parts on every frame. UIKit
/// reads each one, or SwiftUI reads it only where it changes a threshold, so
/// no frame of the motion makes SwiftUI run a view's body: the app counts
/// each body run (`SwiftUIWork`) and the tests read the counts.
final class ScrollAndDragTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    /// Scrolling the grouped grid while an artist's heading stays pinned over
    /// that artist's tiles runs no artist section's body.
    @MainActor
    func testScrollingUnderAPinnedHeadingRunsNoSectionBody() throws {
        let app = try launchApp(
            library: LibraryFixture(albums: albums(by: ["Mara Quill", "Ivo Dane"], count: 16))
        )
        app.buttons["More"].tap()
        app.buttons["Group by artist"].tap()
        // The artists come in name order, so Ivo Dane's heading is first.
        XCTAssertTrue(app.buttons.starting(with: "Ivo Dane").appears(timeout: 30))

        // The first drag pins the first heading, which is one change of
        // what its section shows.
        app.drag(from: 0.7, to: 0.45)
        let pinned = app.swiftUIWork("gridSection")
        app.drag(from: 0.7, to: 0.45)
        app.drag(from: 0.7, to: 0.45)

        XCTAssertEqual(app.swiftUIWork("gridSection"), pinned)
    }

    /// Pulling the full player's card down and letting go before it closes
    /// runs no body of the full player.
    @MainActor
    func testPullingTheFullPlayerRunsNoBody() throws {
        let app = try launchPlaying()
        let track = app.buttons.starting(with: "Now playing, First Track")
        XCTAssertTrue(track.appears(timeout: 30))
        track.tap()
        let player = app.otherElements["Now playing"]
        XCTAssertTrue(player.appears(timeout: 30))
        let before = app.swiftUIWork("fullPlayer")

        let top = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.15))
        top.press(
            forDuration: 0.1,
            thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.19)),
            withVelocity: .slow,
            thenHoldForDuration: 0.5
        )

        XCTAssertEqual(app.swiftUIWork("fullPlayer"), before)
        XCTAssertTrue(player.exists, "a short pull leaves the player open")
    }

    /// Dragging a pushed screen from its leading edge, and letting go before
    /// it closes, runs no body of the swipe back.
    @MainActor
    func testSwipingBackRunsNoBody() throws {
        let app = try launchApp(
            library: LibraryFixture(albums: albums(by: ["Mara Quill"], count: 2))
        )
        let tile = app.buttons.starting(with: "Album 1")
        XCTAssertTrue(tile.appears(timeout: 30))
        tile.tap()
        let track = app.buttons.containing("Track 1")
        XCTAssertTrue(track.appears(timeout: 30))
        let before = app.swiftUIWork("swipeBack")

        app.coordinate(withNormalizedOffset: CGVector(dx: 0.01, dy: 0.5))
            .press(
                forDuration: 0.1,
                thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 0.5)),
                withVelocity: .slow,
                thenHoldForDuration: 0.5
            )

        XCTAssertEqual(app.swiftUIWork("swipeBack"), before)
        XCTAssertTrue(track.exists, "a short swipe leaves the album open")
    }

    /// Scrolling a person's page under its bar runs no body of the bar's
    /// title, which fades in as the header goes.
    @MainActor
    func testScrollingAPersonPageRunsNoBarTitleBody() throws {
        let app = try launchApp(
            library: LibraryFixture(albums: albums(by: ["Mara Quill"], count: 16))
        )
        app.buttons["Albums"].tap()
        app.buttons["Artists"].tap()
        let artist = app.buttons.starting(with: "Mara Quill")
        XCTAssertTrue(artist.appears(timeout: 30))
        artist.tap()
        XCTAssertTrue(app.staticTexts["Mara Quill"].appears(timeout: 30))
        let before = app.swiftUIWork("personBarTitle")

        app.drag(from: 0.7, to: 0.45)
        app.drag(from: 0.7, to: 0.45)

        XCTAssertEqual(app.swiftUIWork("personBarTitle"), before)
        // The header has gone, so the bar, at the top of the screen, names
        // the person.
        let bar = app.frame.height * 0.14
        XCTAssertTrue(
            app.staticTexts.matching(identifier: "Mara Quill").allElementsBoundByIndex
                .contains { $0.frame.midY < bar },
            "the bar shows the person's name"
        )
    }

    @MainActor
    private func launchPlaying() throws -> XCUIApplication {
        try launchApp(
            library: LibraryFixture(
                playing: LibraryFixture.Playing(
                    title: "Album Title",
                    artists: ["Artist Name"],
                    tracks: ["First Track", "Second Track"]
                        .map { LibraryFixture.PlayingTrack(title: $0, seconds: 20) },
                    track: 1,
                    positionMs: 0
                )
            )
        )
    }

    /// `count` albums for each of `artists`, each of two tracks.
    private func albums(by artists: [String], count: Int) -> [LibraryFixture.Album] {
        artists.flatMap { artist in
            (1...count)
                .map { number in
                    LibraryFixture.Album(
                        title: "Album \(number)",
                        artists: [artist],
                        tracks: ["Track 1", "Track 2"]
                    )
                }
        }
    }
}

extension XCUIApplication {
    /// Drag the screen's content up from `from` to `to`, each a share of the
    /// screen's height from its top, slowly enough that every step of the
    /// drag reaches the app as a frame of its own.
    @MainActor
    fileprivate func drag(from: CGFloat, to: CGFloat) {
        coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: from))
            .press(
                forDuration: 0.1,
                thenDragTo: coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: to)),
                withVelocity: .slow,
                thenHoldForDuration: 0.5
            )
    }
}
