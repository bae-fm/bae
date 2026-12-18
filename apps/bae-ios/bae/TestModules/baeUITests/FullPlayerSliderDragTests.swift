import XCTest

/// A drag down that starts on one of the full player's sliders stays the
/// slider's, and leaves the player open. Which of the player's recognizers
/// takes a touch is UIKit's to decide from the touch itself, which only the
/// OS's input makes, so these tests launch the app and drag with it. The
/// class launches the app and opens the player once: each drag leaves the
/// player open, as the next test needs it.
final class FullPlayerSliderDragTests: XCTestCase {
    /// The class's launch: the app with its full player open, or why the
    /// launch failed, which each test throws.
    private enum Launch {
        case opened(LaunchedApp, player: XCUIElement)
        case failed(any Error)
    }

    @MainActor
    private static var launch: Launch?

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
                        print("---- app log of the slider drags' launch ----\n\(text)---- end ----")
                    }
                    catch let read {
                        print("---- the slider drags' app log did not read: \(read) ----")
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
            print("---- the slider drags' app ended, but its folder stays: \(error) ----")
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
