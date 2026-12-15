import XCTest

/// The playing album that the run's fixture opens the library on
/// (apps/bae-ios/hosted-tests-library.py): its tracks in order, paused at the start
/// of the first, each 20 seconds of silence.
enum FixturePlaying {
    static let album = "Album Title"
    static let artist = "Playing Artist"
    static let tracks = [
        "First Track", "Second Track", "Third Track", "Fourth Track", "Fifth Track",
    ]
}

extension HostedScreen {
    /// The mini player's track, which names the track playback is on.
    static let miniPlayer = HostedQuery.button(starting: "Now playing, ")
    /// A control only the full player shows.
    static let fullPlayerQueue = HostedQuery.button("Queue")

    /// The title of the track playback is on, as the mini player names it.
    func playingTitle() async throws -> String {
        let label = try await element(Self.miniPlayer).label
        let named = label.dropFirst("Now playing, ".count)
        guard let by = named.range(of: " by \(FixturePlaying.artist)") else {
            XCTFail("the mini player reads “\(label)”")
            return String(named)
        }
        return String(named[..<by.lowerBound])
    }

    /// Opens the full player from the mini player's track, and returns once
    /// it shows.
    func openFullPlayer() async throws {
        try await tap(Self.miniPlayer)
        _ = try await element(Self.fullPlayerQueue)
    }
}
