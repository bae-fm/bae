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
        let pinned = try app.swiftUIWork("gridSection")
        app.drag(from: 0.7, to: 0.45)
        app.drag(from: 0.7, to: 0.45)

        XCTAssertEqual(try app.swiftUIWork("gridSection"), pinned)
    }

    /// Pulling the full player's card down and letting go before it closes
    /// runs no body of the full player.
    @MainActor
    func testPullingTheFullPlayerRunsNoBody() throws {
        let app = try launchPlaying()
        let player = app.openFullPlayer()
        let before = try app.swiftUIWork("fullPlayer")

        let top = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.15))
        top.press(
            forDuration: 0.1,
            thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.19)),
            withVelocity: .slow,
            thenHoldForDuration: 0.5
        )

        XCTAssertEqual(try app.swiftUIWork("fullPlayer"), before)
        XCTAssertTrue(player.exists, "a short pull leaves the player open")
    }

    /// A long pull on the full player's card closes it.
    @MainActor
    func testALongPullClosesTheFullPlayer() throws {
        let app = try launchPlaying()
        let player = app.openFullPlayer()

        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.15))
            .press(
                forDuration: 0.05,
                thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.8))
            )

        XCTAssertTrue(player.disappears(timeout: 30))
    }

    /// A drag down that starts on the position line stays the line's, and
    /// leaves the full player open.
    @MainActor
    func testADragDownFromThePositionLineLeavesTheFullPlayerOpen() throws {
        try assertADragDownKeepsThePlayerOpen(from: "Position")
    }

    /// A drag down that starts on the volume bar stays the bar's, and leaves
    /// the full player open.
    @MainActor
    func testADragDownFromTheVolumeBarLeavesTheFullPlayerOpen() throws {
        try assertADragDownKeepsThePlayerOpen(from: "Volume")
    }

    /// Open the full player, drag far down from the slider VoiceOver calls
    /// `label`, and check that the player stays open.
    @MainActor
    private func assertADragDownKeepsThePlayerOpen(from label: String) throws {
        let app = try launchPlaying()
        let player = app.openFullPlayer()
        let slider = player.descendants(matching: .any)[label]
        XCTAssertTrue(slider.appears(timeout: 30))
        let start = slider.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        start.press(
            forDuration: 0.05,
            thenDragTo: start.withOffset(CGVector(dx: 0, dy: 300))
        )
        XCTAssertTrue(player.exists)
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
        let before = try app.swiftUIWork("swipeBack")

        app.coordinate(withNormalizedOffset: CGVector(dx: 0.01, dy: 0.5))
            .press(
                forDuration: 0.1,
                thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 0.5)),
                withVelocity: .slow,
                thenHoldForDuration: 0.5
            )

        XCTAssertEqual(try app.swiftUIWork("swipeBack"), before)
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
        let before = try app.swiftUIWork("personBarTitle")

        app.drag(from: 0.7, to: 0.45)
        app.drag(from: 0.7, to: 0.45)

        XCTAssertEqual(try app.swiftUIWork("personBarTitle"), before)
        // The header has gone, so the bar, at the top of the screen, names
        // the person.
        let bar = app.frame.height * 0.14
        XCTAssertTrue(
            app.staticTexts.matching(identifier: "Mara Quill").allElementsBoundByIndex
                .contains { $0.frame.midY < bar },
            "the bar shows the person's name"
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
