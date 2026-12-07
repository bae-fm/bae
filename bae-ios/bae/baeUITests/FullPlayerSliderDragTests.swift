import XCTest

/// A drag down that starts on one of the full player's sliders stays the
/// slider's, and leaves the player open. Which of the player's recognizers
/// takes a touch is UIKit's to decide from the touch itself, which only the
/// OS's input makes, so these tests launch the app and drag with it: the
/// person kept them as XCUITests beside the launch tests (2026-12-07).
final class FullPlayerSliderDragTests: XCTestCase {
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

    /// Opens the full player, drags far down from the slider VoiceOver calls
    /// `label`, and checks that the player stays open.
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
}
