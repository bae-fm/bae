import AppKit
import BaeKit
import BaeKitServices
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The albums of this bundle's library that the album page's tests read
/// (bae-macos/app-tests-library.py), each with four tracks of half a minute.
enum PageAlbum {
    /// Played and queued, and left as it was.
    static let played = "Album 41"
    static let rated = "Album 42"
    static let ratingCleared = "Album 43"
    static let hearted = "Album 44"
    static let unhearted = "Album 45"
    /// Each of its tracks is rated by one test.
    static let trackRated = "Album 46"
    /// Holds a second release.
    static let primaryChanged = "Album 47"
    /// Holds a second release.
    static let releaseDeleted = "Album 48"
    static let deleted = "Album 49"
}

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

extension GridWindow {
    /// Opens the side pane on the queue, as the test's setup.
    func openQueue() async throws {
        target.uiStore.openSidePane(.queue)
        try await settled("the queue to show") {
            try lists("Queue is empty") || lists("Up next")
        }
    }

    /// The titles of the tracks the queue lists under Up next, in order.
    func upNext() throws -> [String] {
        let texts = try texts()
        guard let heading = texts.first(where: { $0.text == "Up next" }) else {
            return []
        }
        let end =
            texts.first { $0.text.hasPrefix("Playing from") }?.frame.minY
            ?? .infinity
        return
            texts.filter {
                $0.frame.minX >= heading.frame.minX - 1
                    && $0.frame.midY > heading.frame.maxY
                    && $0.frame.midY < end
                    && $0.text.contains(" Track ")
            }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map(\.text)
    }

    /// The titles of `album`'s four tracks, in order.
    func tracks(of album: String) -> [String] {
        (1...4).map { "\(album) Track \($0)" }
    }

    /// Whether the open page's row of the track `title` carries the mark of
    /// the playing track.
    func pageMarksPlaying(_ title: String) throws -> Bool {
        let nodes = try pageNodes()
        guard
            let row = nodes.first(where: { $0.textWords == title })
        else { return false }
        return nodes.contains {
            names($0).contains("Now playing")
                && abs(frame(of: $0).midY - frame(of: row).midY) < 20
        }
    }

    /// The names of the elements on the line of the open page's row of the
    /// track `title`.
    func rowNames(_ title: String) throws -> [String] {
        let nodes = try pageNodes()
        let row = try #require(
            nodes.first { $0.textWords == title },
            "the page lists no track \(title)"
        )
        let line = frame(of: row).midY
        // The row's other column holds other tracks on the same line.
        let start = frame(of: row).minX
        let next =
            nodes.filter {
                abs(frame(of: $0).midY - line) < 20
                    && ($0.textWords?.contains(" Track ") ?? false)
                    && frame(of: $0).minX > start
            }
            .map { frame(of: $0).minX }.min() ?? .infinity
        return
            nodes.filter {
                abs(frame(of: $0).midY - line) < 20
                    && frame(of: $0).minX >= start
                    && frame(of: $0).minX < next
            }
            .flatMap(names)
    }

    /// Command-clicks the open page's rows of `titles`, which picks them.
    func pick(_ titles: [String]) async throws {
        for title in titles {
            let row = try await pageText(title)
            try queuedClick(at: row.center, modifiers: .command)
            try await settled("the row of \(title) to be picked")
        }
    }
}
