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
        let player = app.openFullPlayer()

        XCTAssertTrue(
            player.descendants(matching: .any).starting(with: "First Track")
                .appears(timeout: 30)
        )
        XCTAssertTrue(player.buttons["Play"].exists)
        XCTAssertFalse(player.buttons["Play on…"].exists)

        player.buttons["Next"].tap()
        XCTAssertTrue(
            player.descendants(matching: .any).starting(with: "Second Track")
                .appears(timeout: 30)
        )
    }

    /// The queue lists the track playing under Now playing and the album's
    /// next tracks under Playing from; a track's menu removes a row, and a long
    /// press and a drag lifts one to move it.
    @MainActor
    func testTheQueueListsTheAlbumAndRemovesAndMovesRows() throws {
        let app = try launchPlaying()
        let player = app.openFullPlayer()
        player.buttons["Queue"].tap()

        XCTAssertTrue(app.staticTexts["Now playing"].appears(timeout: 30))
        XCTAssertTrue(
            app.staticTexts["Playing from · Album Title"].appears(timeout: 30)
        )
        let second = queueRow("Second Track", in: app)
        let third = queueRow("Third Track", in: app)
        let fourth = queueRow("Fourth Track", in: app)
        XCTAssertTrue(fourth.appears(timeout: 30))
        XCTAssertTrue(second.exists)
        XCTAssertTrue(third.exists)
        XCTAssertLessThan(second.frame.minY, third.frame.minY)

        app.openTrackMenu(of: "Third Track")
        app.buttons["Remove from queue"].tap()
        XCTAssertTrue(third.disappears(timeout: 30))

        fourth.dragRow(onto: second, atEdge: 0.2)
        wait(
            until: { fourth.frame.minY < second.frame.minY },
            "Fourth Track moves above Second Track"
        )
    }

    /// The queue sheet's row of the track titled `title`, which reads its
    /// title, its artist and album, and its length.
    @MainActor
    private func queueRow(_ title: String, in app: XCUIApplication) -> XCUIElement {
        app.buttons.starting(with: "\(title), Artist Name, Album Title")
    }
}
