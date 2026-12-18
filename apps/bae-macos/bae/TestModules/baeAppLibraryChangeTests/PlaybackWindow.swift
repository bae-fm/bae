import BaeKit
import BaeKitServices

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// A window in which a test may play: once the test ends, playback stops and
/// the queue is empty, so the bundle's next test starts with nothing playing.
@MainActor
enum PlaybackWindow {
    static func open(_ body: (GridWindow) async throws -> Void) async throws {
        // Read before the window opens, which holds every other test back.
        let queue = try await AppHostedWindow.store(Queue.self)
        try await GridWindow.open(.landscape) { run in
            do {
                try await body(run)
            }
            catch {
                try await stop(run, queue)
                throw error
            }
            try await stop(run, queue)
        }
    }

    private static func stop(_ run: GridWindow, _ queue: Queue) async throws {
        queue.setShuffle(false)
        try await queue.clearUpNext()
        try await queue.clearPlayingFrom()
        run.target.playback.nextTrack()
        try await run.settled("playback to stop") {
            run.target.playbackStore.nowPlaying.trackId == nil
        }
    }
}
