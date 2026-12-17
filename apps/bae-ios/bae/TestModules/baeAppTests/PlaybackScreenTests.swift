import BaeKit
import BaeKitServices
import IosPlayback
import IosServices
import SwiftUI
import XCTest

@testable import baeAppTestSupport

/// The full player's presentation while the queue status is pending.
final class PlaybackScreenTests: HostedTestCase {
    @MainActor
    func testTheFullPlayerWaitsForTheQueueStatus() async throws {
        let library = FakeLibrary()
        let playback = PlaybackStore()
        playback.applyLevel(volume: 0.5, isMuted: false)
        playback.apply(.paused(track: PlayerFixture.track, reason: .manual))
        let screens = PlaybackScreens()
        screens.openFullPlayer()
        let screen = try await HostedScreen.fakeView(
            Text("Library page")
                .modifier(IosFullPlayerContainer(animates: false))
                .environment(playback)
                .environment(screens),
            in: library,
            for: self
        )

        let libraryPage = HostedQuery.text("Library page")
        try await screen.untilSettled("the library page to show") {
            screen.find(libraryPage) != nil
        }
        XCTAssertNil(screen.find(HostedScreen.fullPlayerQueue))
        XCTAssertTrue(screens.isFullPlayerOpen)
        playback.applyQueueStatus(
            BridgeQueueStatus(
                context: nil,
                shuffled: false,
                repeatMode: .off,
                hasNext: false,
                hasPrevious: false,
                upNextCount: 0,
                isEmpty: true
            )
        )

        try await screen.untilSettled("the full player to replace the library page") {
            screen.find(HostedScreen.fullPlayerQueue) != nil && screen.find(libraryPage) == nil
        }
    }
}
