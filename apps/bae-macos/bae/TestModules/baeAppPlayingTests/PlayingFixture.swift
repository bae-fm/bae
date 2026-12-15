import Foundation

@testable import baeAppTestSupport

/// The album the run's library is playing, as `apps/bae-macos/test.sh` writes it
/// into the library the host opens: a CUE image of 40 tracks, paused five
/// seconds into the 38th, which has two seconds of pregap. The tests of the
/// bundle share it and may move playback, so each reads the track playback
/// is on from the bar.
enum PlayingFixture {
    /// The track playback is on, and the track before it.
    static let pregapTrack = "Pregap Track"
    static let trackBefore = "Opening Track"
}
