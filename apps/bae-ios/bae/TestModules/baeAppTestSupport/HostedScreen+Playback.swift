import XCTest

/// The playing album that the run's fixture opens the library on
/// (apps/bae-ios/hosted-tests-library.py): its tracks in order, paused at the start
/// of the first, each 20 seconds of silence.
enum FixturePlaying {
    static let album = "Album Title"
    static let artist = "Playing Artist"
    static let firstTrack = "First Track"
}

extension HostedScreen {
    /// The mini player's track, which names the track playback is on.
    static let miniPlayer = HostedQuery.button(starting: "Now playing, ")
    /// A control only the full player shows.
    static let fullPlayerQueue = HostedQuery.button("Queue")
}
