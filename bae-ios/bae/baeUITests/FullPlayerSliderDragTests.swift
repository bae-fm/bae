import XCTest

/// A drag down that starts on one of the full player's sliders stays the
/// slider's, and leaves the player open. Which of the player's recognizers
/// takes a touch is UIKit's to decide from the touch itself, which only the
/// OS's input makes, so these tests launch the app and drag with it. The
/// class launches the app and opens the player once: each drag leaves the
/// player open, as the next test needs it.
final class FullPlayerSliderDragTests: XCTestCase {
    @MainActor
    private static var launched: LaunchedApp?
    @MainActor
    private static var player: XCUIElement?
    /// Why the class could not launch the app or open the player, which each
    /// test throws.
    @MainActor
    private static var launchFailure: (any Error)?

    override static func setUp() {
        super.setUp()
        MainActor.assumeIsolated {
            do {
                let launched = try LaunchedApp.start(createsLibrary: true, playing: .twoTracks)
                self.launched = launched
                player = try launched.libraryOpened().openFullPlayer()
            }
            catch {
                launchFailure = error
            }
        }
    }

    override static func tearDown() {
        MainActor.assumeIsolated {
            try? launched?.end()
            launched = nil
            player = nil
            launchFailure = nil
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
        if let failure = Self.launchFailure { throw failure }
        let launched = try XCTUnwrap(Self.launched, "the class launched the app")
        addTeardownBlock { [self] in try attachLog(of: launched) }
        let player = try XCTUnwrap(Self.player, "the class opened the full player")
        let slider = player.descendants(matching: .any)[label]
        XCTAssertTrue(slider.appears(timeout: 30))
        let start = slider.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        start.press(
            forDuration: 0.05,
            thenDragTo: start.withOffset(CGVector(dx: 0, dy: 300))
        )
        XCTAssertTrue(player.exists)
    }
}
