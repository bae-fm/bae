import XCTest

/// A drag down that starts on one of the full player's sliders stays the
/// slider's, and leaves the player open. Which of the player's recognizers
/// takes a touch is UIKit's to decide from the touch itself, which only the
/// OS's input makes, so this test launches the app and drags with it: the
/// person kept it as an XCUITest beside the launch tests (2026-12-07).
final class FullPlayerSliderDragTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    /// Opens the full player once, then drags far down from the position
    /// line and from the volume bar in turn, and checks after each drag that
    /// the player stays open.
    @MainActor
    func testADragDownFromASliderLeavesTheFullPlayerOpen() throws {
        let app = try launchPlaying()
        let player = app.openFullPlayer()
        for label in ["Position", "Volume"] {
            let slider = player.descendants(matching: .any)[label]
            XCTAssertTrue(slider.appears(timeout: 30), "\(label) shows")
            let start = slider.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            start.press(
                forDuration: 0.05,
                thenDragTo: start.withOffset(CGVector(dx: 0, dy: 300))
            )
            XCTAssertTrue(player.exists, "a drag down from \(label) leaves the player open")
        }
    }
}
