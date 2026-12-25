import UIKit
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// Playback controls follow time and level, not text, so they keep their
/// order in Arabic and Hebrew.
@MainActor
final class PlaybackDirectionTests: HostedTestCase {
    func testTheTransportKeepsItsOrderFromRightToLeft() async throws {
        let screen = try await PlayerFixture.open(for: self, fullPlayer: true).screen
        try await turnRightToLeft(screen)

        let previous = try await screen.element(.button("Previous")).frame
        let play = try await screen.element(.button("Play")).frame
        let next = try await screen.element(.button("Next")).frame
        XCTAssertLessThan(previous.midX, play.midX)
        XCTAssertLessThan(play.midX, next.midX)
        let read = screen.elements.map(\.label)
            .filter { ["Previous", "Play", "Next"].contains($0) }
        XCTAssertEqual(read, ["Previous", "Play", "Next"])
    }

    func testTheVolumeKeepsItsOrderFromRightToLeft() async throws {
        let screen = try await PlayerFixture.open(for: self, fullPlayer: true).screen
        let leftToRight = try await screen.element(.any(starting: "Volume")).frame
        try await turnRightToLeft(screen)

        // The speaker's glyph takes the room beside the slider, so the slider
        // stands where it did only while the glyph stays at its left.
        let rightToLeft = try await screen.element(.any(starting: "Volume")).frame
        XCTAssertEqual(rightToLeft, leftToRight)
    }

    /// A label with the natural alignment takes its side from the app's
    /// language, which a test cannot change, so no picture here shows the
    /// difference: the test reads each time's alignment.
    func testTheSeekBarsTimesStayAtTheirEnds() async throws {
        let screen = try await PlayerFixture.open(for: self, fullPlayer: true).screen

        let bar = try XCTUnwrap(seekBar(below: screen.window))
        let times = bar.subviews.compactMap { $0 as? UILabel }
            .sorted { $0.frame.minX < $1.frame.minX }
        XCTAssertEqual(times.map(\.textAlignment), [.left, .right])
    }

    func testTheMiniPlayerKeepsPlayAndNextInOrderFromRightToLeft() async throws {
        let screen = try await PlayerFixture.open(for: self).screen
        try await turnRightToLeft(screen)

        let track = try await screen.element(HostedScreen.miniPlayer)
        let play = try await screen.element(.button("Play"))
        let next = try await screen.element(.button("Next"))
        XCTAssertLessThan(play.frame.midX, next.frame.midX)
        XCTAssertLessThan(next.frame.maxX, track.frame.midX)
        let read = screen.elements.map(\.label)
        XCTAssertEqual(
            read.filter { [track.label, play.label, next.label].contains($0) },
            [track.label, play.label, next.label]
        )
    }

    /// Lays out `screen` as it does in Arabic and Hebrew.
    private func turnRightToLeft(_ screen: HostedScreen) async throws {
        screen.window.traitOverrides.layoutDirection = .rightToLeft
        try await screen.untilSettled("the player to lay out from right to left")
    }

    private func seekBar(below view: UIView) -> IosSeekBarView? {
        if let bar = view as? IosSeekBarView { return bar }
        return view.subviews.lazy.compactMap { self.seekBar(below: $0) }.first
    }
}
