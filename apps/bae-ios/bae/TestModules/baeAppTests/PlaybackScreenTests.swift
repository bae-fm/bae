import BaeKit
import BaeKitServices
import IosPlayback
import IosServices
import SwiftUI
import UIKit
import XCTest

@testable import baeAppTestSupport
@testable import ShotsHarness

/// The full player and the queue sheet over the fixture's playing album,
/// paused as the run starts on its first track.
final class PlaybackScreenTests: XCTestCase {
    @MainActor
    func testTheFullPlayerWaitsForTheQueueStatus() async throws {
        let service = try await HostedApp.library()
        try await Wait.until { service.stateForTesting.nowPlaying.nowPlayingTrack != nil }
        let playback = PlaybackStore()
        playback.applyLevel(volume: 0.5, isMuted: false)
        playback.apply(service.stateForTesting.nowPlaying)
        let screens = PlaybackScreens()
        screens.openFullPlayer()
        let screen = try await HostedScreen.view(
            service.installEnvironment(
                Text("Library page")
                    .modifier(IosFullPlayerContainer(animates: false))
                    .environment(playback)
                    .environment(screens)
            ),
            for: self
        )

        let libraryPage = HostedQuery.text("Library page")
        _ = try await screen.element(libraryPage)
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

        _ = try await screen.element(HostedScreen.fullPlayerQueue)
        try await screen.gone(libraryPage)
    }

    /// The full player names the track playing and offers Play while it is
    /// paused, Next moves to the next track, and with Play on other devices
    /// off it offers no Play on….
    @MainActor
    func testTheFullPlayerNamesTheTrackAndNextMovesOn() async throws {
        let screen = try await HostedScreen.library(for: self)
        let playing = try await screen.playingTitle()
        let next = try XCTUnwrap(
            FixturePlaying.tracks.firstIndex(of: playing).map { FixturePlaying.tracks[$0 + 1] }
        )
        try await screen.openFullPlayer()

        _ = try await screen.element(.any(starting: playing))
        _ = try await screen.element(.button("Play"))
        XCTAssertNil(screen.find(.button("Play on…")))

        try await screen.tap(.button("Next"))
        _ = try await screen.element(.any(starting: next))
    }

    /// The queue lists the track playing under Now playing and the album's
    /// next tracks under Playing from; a track's menu removes a row, and a
    /// lifted row moves to another's place. The test changes only the
    /// album's last three tracks, which the full player's test never reaches.
    @MainActor
    func testTheQueueListsTheAlbumAndRemovesAndMovesRows() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.openFullPlayer()
        try await screen.tap(HostedScreen.fullPlayerQueue)

        _ = try await screen.element(.text("Now playing"))
        _ = try await screen.element(.text("Playing from · \(FixturePlaying.album)"))

        // Give the list room to show all three rows the test uses.
        let sheet = try XCTUnwrap(
            screen.window.presentedControllers.last?.sheetPresentationController
        )
        sheet.selectedDetentIdentifier = .large

        let third = queueRow("Third Track")
        let fourth = queueRow("Fourth Track")
        let fifth = queueRow("Fifth Track")
        let fifthFrame = try await screen.element(fifth).frame
        let thirdFrame = try await screen.element(third).frame
        let fourthFrame = try await screen.element(fourth).frame
        XCTAssertLessThan(thirdFrame.minY, fourthFrame.minY)
        XCTAssertLessThan(fourthFrame.minY, fifthFrame.minY)

        try await screen.openMenu(ofRow: fourth)
        try await screen.tap(.button("Remove from queue"))
        try await screen.gone(fourth)

        try await screen.moveRow(fifth, to: third)
        try await screen.wait(for: "Fifth Track to move above Third Track") {
            guard let moved = screen.find(fifth), let other = screen.find(third) else {
                return false
            }
            return moved.frame.minY < other.frame.minY
        }
    }

    /// The queue sheet's row of the track titled `title`, which reads its
    /// title, its artist and album, and its length.
    private func queueRow(_ title: String) -> HostedQuery {
        .button(starting: "\(title), \(FixturePlaying.artist), \(FixturePlaying.album)")
    }
}
