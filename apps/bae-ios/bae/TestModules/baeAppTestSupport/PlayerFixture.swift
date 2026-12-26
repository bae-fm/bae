import BaeKit
import FakeCore
import ShotsHarness
import ShownClock
import XCTest

/// A library over the fake core that is playing or paused on a track, with
/// the full player open when the test asks.
@MainActor
struct PlayerFixture {
    static let title = "First Song"
    static let track = FakePlaybackState.track(title)

    let library: FakeLibrary
    let screen: HostedScreen

    /// The calls the screens made, as the line records them.
    var calls: Calls { Calls(all: library.line.calls.all.map(\.description)) }

    struct Calls: CustomStringConvertible {
        let all: [String]
        func contains(_ call: String) -> Bool { all.contains(call) }
        func contains(where test: (String) -> Bool) -> Bool { all.contains(where: test) }
        var description: String { all.joined(separator: ", ") }
    }

    /// Returns once the screen made a call named `name` on the fake core.
    func untilCalled(_ name: String) async throws {
        try await screen.untilSettled("\(name) to reach the core") {
            calls.contains { $0.hasPrefix(name) }
        }
    }

    /// Opens the queue sheet from the full player, at its full height.
    func openQueue() async throws {
        try await screen.settledTap(HostedScreen.fullPlayerQueue)
        try expandQueue()
    }

    func expandQueue() throws {
        let sheet = try XCTUnwrap(
            screen.window.presentedControllers.last?.sheetPresentationController
        )
        sheet.selectedDetentIdentifier = .large
    }

    static func open(
        for test: HostedTestCase,
        playing: Bool = false,
        fullPlayer: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        playingFrom: [BridgeQueueEntry] = [],
        clock: ShownClock? = nil
    ) async throws -> PlayerFixture {
        let library = FakeLibrary(
            config: .fake(castEnabled: castEnabled),
            castReceivers: castEnabled ? [FakePlaybackState.receiver("Kitchen")] : nil
        )
        library.handle.fakePlayback.upcoming = playingFrom
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            clock: clock,
            for: test
        )
        library.handle.deliverPlayback(playing ? .fakePlaying(track) : .fakePaused(track))
        library.handle.deliverTimeline(FakePlaybackState.timeline(of: track, positionMs: 30_000))
        library.handle.deliverQueueStatus(
            .fake(
                upNextCount: UInt32(upNext.count),
                hasContext: !playingFrom.isEmpty,
                sourceTitle: playingFrom.isEmpty ? nil : FakePlaybackState.album
            )
        )
        library.handle.deliverUpNext(upNext)
        try await screen.untilSettled("the mini player to show \(title)") {
            screen.find(HostedScreen.miniPlayer) != nil
        }
        if fullPlayer {
            try await screen.tap(HostedScreen.miniPlayer)
            try await screen.untilSettled("the full player to show") {
                screen.find(HostedScreen.fullPlayerQueue) != nil
            }
        }
        return PlayerFixture(library: library, screen: screen)
    }
}
