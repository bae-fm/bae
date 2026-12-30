import XCTest

/// The presses and drags on the full player and on the queue it opens. A drag
/// down that starts on one of the player's sliders stays the slider's, and
/// leaves the player open. A long press on a queue row opens the track's menu,
/// which stays open while the finger holds still and after it lifts. Which
/// recognizer takes a touch, and whether a list keeps a row as its menu opens,
/// show only under the OS's input, so these tests launch the app and press
/// with it. The class launches the app and opens the player once: each test
/// leaves the player open, as the next one needs it.
final class FullPlayerTests: XCTestCase {
    /// The class's launch: the app with its full player open, or why the
    /// launch failed, which each test throws.
    private enum Launch {
        case opened(LaunchedApp, player: XCUIElement)
        case failed(any Error)
    }

    @MainActor
    private static var launch: Launch?

    /// How the app's log lines on a row's press and its menu start.
    private static let pressLines = [
        "A long press opens the menu",
        "The long press ends",
        "The menu closes",
    ]

    override static func setUp() {
        super.setUp()
        MainActor.assumeIsolated {
            do {
                let launched = try LaunchedApp.start(createsLibrary: true, playing: .twoTracks)
                do {
                    let player = try launched.libraryOpened().openFullPlayer()
                    launch = .opened(launched, player: player)
                }
                catch {
                    // No test runs on this launch to attach its log, so the
                    // run's log prints why the app showed no library.
                    do {
                        let text = try String(contentsOf: launched.log, encoding: .utf8)
                        print("---- app log of the full player's launch ----\n\(text)---- end ----")
                    }
                    catch let read {
                        print("---- the full player's app log did not read: \(read) ----")
                    }
                    end(launched)
                    launch = .failed(error)
                }
            }
            catch {
                launch = .failed(error)
            }
        }
    }

    override static func tearDown() {
        MainActor.assumeIsolated {
            if case .opened(let launched, _) = launch {
                end(launched)
            }
            launch = nil
        }
        super.tearDown()
    }

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testADragDownFromThePositionLineLeavesTheFullPlayerOpen() throws {
        try assertADragDownKeepsThePlayerOpen(from: "Position")
    }

    @MainActor
    func testADragDownFromTheVolumeBarLeavesTheFullPlayerOpen() throws {
        try assertADragDownKeepsThePlayerOpen(from: "Volume")
    }

    @MainActor
    func testAStillFingerLeavesAQueueRowsMenuOpen() throws {
        let (launched, player) = try Self.opened()
        addTeardownBlock { [self] in try attachLog(of: launched) }
        let app = launched.app
        player.buttons["Queue"].tap()
        // A track of what's playing from, which the queue's list moves.
        let row = app.buttons.starting(with: "Second Track")
        XCTAssertTrue(row.appears(timeout: 30))
        // A place on the row beside where its menu opens: the open menu hides
        // the row from queries, and a tap there closes the menu.
        let besideMenu = app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: row.frame.minX + 20, dy: row.frame.midY))
        let remove = app.buttons["Remove from queue"]
        // Leaves the player open for the class's next test.
        addTeardownBlock { @MainActor in
            if remove.exists { besideMenu.tap() }
            let done = app.buttons["Done"]
            if done.exists { done.tap() }
        }
        // The press returns once the finger has lifted, so the log says
        // what happened before that.
        row.press(forDuration: 1.5)
        XCTAssertTrue(remove.appears(timeout: 30))
        XCTAssertTrue(app.buttons["Play next"].exists)
        let log = try String(contentsOf: launched.log, encoding: .utf8)
        let logged = log.split(separator: "\n")
            .compactMap { line in Self.pressLines.first { line.contains($0) } }
        XCTAssertEqual(logged, ["A long press opens the menu", "The long press ends"])
    }

    /// Drags far down from the slider VoiceOver calls `label`, and checks
    /// that the player stays open.
    @MainActor
    private func assertADragDownKeepsThePlayerOpen(from label: String) throws {
        let (launched, player) = try Self.opened()
        addTeardownBlock { [self] in try attachLog(of: launched) }
        let slider = player.descendants(matching: .any)[label]
        XCTAssertTrue(slider.appears(timeout: 30))
        let start = slider.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        start.press(
            forDuration: 0.05,
            thenDragTo: start.withOffset(CGVector(dx: 0, dy: 300))
        )
        XCTAssertTrue(player.exists)
    }

    /// Ends `launched`, and says so in the run's log when its folder stays:
    /// no test runs then to fail on it.
    @MainActor
    private static func end(_ launched: LaunchedApp) {
        do {
            try launched.end()
        }
        catch {
            print("---- the full player's app ended, but its folder stays: \(error) ----")
        }
    }

    /// The app and its open full player, or the launch's failure.
    @MainActor
    private static func opened() throws -> (LaunchedApp, XCUIElement) {
        switch launch {
        case .opened(let launched, let player):
            return (launched, player)
        case .failed(let error):
            throw error
        case nil:
            preconditionFailure("the class's setUp launched the app")
        }
    }
}
