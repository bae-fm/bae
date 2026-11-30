import XCTest

/// The full player and the queue sheet over an album the app opens on,
/// paused on its first track.
final class PlaybackScreenTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    /// The full player names the track playing and offers Play while it is
    /// paused, Next moves to the next track, and with Play on other devices
    /// off it offers no Play on….
    @MainActor
    func testTheFullPlayerNamesTheTrackAndNextMovesOn() throws {
        let app = try launchPlaying()
        let player = openFullPlayer(in: app)

        XCTAssertTrue(
            player.descendants(matching: .any).starting(with: "First Track")
                .waitForExistence(timeout: 30)
        )
        XCTAssertTrue(player.buttons["Play"].exists)
        XCTAssertFalse(player.buttons["Play on…"].exists)

        player.buttons["Next"].tap()
        XCTAssertTrue(
            player.descendants(matching: .any).starting(with: "Second Track")
                .waitForExistence(timeout: 30)
        )
    }

    /// The queue lists the track playing under Now playing and the album's
    /// next tracks under Playing from; a swipe removes a row, and a long
    /// press lifts one to move it.
    @MainActor
    func testTheQueueListsTheAlbumAndRemovesAndMovesRows() throws {
        let app = try launchPlaying()
        let player = openFullPlayer(in: app)
        player.buttons["Queue"].tap()

        XCTAssertTrue(app.staticTexts["Now playing"].waitForExistence(timeout: 30))
        XCTAssertTrue(
            app.staticTexts["Playing from · Album Title"].waitForExistence(timeout: 30)
        )
        let second = queueRow("Second Track", in: app)
        let third = queueRow("Third Track", in: app)
        let fourth = queueRow("Fourth Track", in: app)
        XCTAssertTrue(fourth.waitForExistence(timeout: 30))
        XCTAssertTrue(second.exists)
        XCTAssertTrue(third.exists)
        XCTAssertLessThan(second.frame.minY, third.frame.minY)

        third.swipeLeft()
        app.buttons["Remove"].tap()
        XCTAssertTrue(third.waitForNonExistence(timeout: 30))

        fourth.press(forDuration: 1, thenDragTo: second)
        wait(
            until: { fourth.frame.minY < second.frame.minY },
            "Fourth Track moves above Second Track"
        )
    }

    /// Launch the app on an album of four tracks, paused at the start of the
    /// first.
    @MainActor
    private func launchPlaying() throws -> XCUIApplication {
        try launchApp(
            library: LibraryFixture(
                playing: LibraryFixture.Playing(
                    title: "Album Title",
                    artists: ["Artist Name"],
                    tracks: ["First Track", "Second Track", "Third Track", "Fourth Track"]
                        .map { LibraryFixture.PlayingTrack(title: $0, seconds: 20) },
                    track: 1,
                    positionMs: 0
                )
            )
        )
    }

    /// Tap the mini player's track to open the full player, and return it.
    @MainActor
    private func openFullPlayer(in app: XCUIApplication) -> XCUIElement {
        let track = app.buttons.starting(with: "First Track")
        XCTAssertTrue(track.waitForExistence(timeout: 30))
        track.tap()
        let player = app.otherElements["Now playing"]
        XCTAssertTrue(player.waitForExistence(timeout: 30))
        return player
    }

    /// The queue sheet's row of the track titled `title`, which reads its
    /// title, its artist and album, and its length.
    @MainActor
    private func queueRow(_ title: String, in app: XCUIApplication) -> XCUIElement {
        app.buttons.starting(with: "\(title), Artist Name · Album Title")
    }

    /// Wait until `condition` holds, failing the test with `description`
    /// once 30 seconds pass without it.
    @MainActor
    private func wait(until condition: @escaping () -> Bool, _ description: String) {
        let holds = XCTNSPredicateExpectation(
            predicate: NSPredicate { _, _ in condition() },
            object: nil
        )
        holds.expectationDescription = description
        XCTAssertEqual(XCTWaiter().wait(for: [holds], timeout: 30), .completed, description)
    }
}
