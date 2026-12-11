import Foundation

@testable import baeAppTestSupport

/// The album the run's library is playing, as `bae-macos/test.sh` writes it
/// into the library the host opens: a CUE image of 40 tracks, paused five
/// seconds into the 38th, which has two seconds of pregap. The tests of the
/// bundle share it and may move playback, so each reads the track playback
/// is on from the bar.
enum PlayingFixture {
    /// The track playback is on, and the track before it.
    static let pregapTrack = "Pregap Track"
    static let trackBefore = "Opening Track"
}

extension GridWindow {
    /// What the now-playing bar's name begins with, before the track's title.
    private static let nowPlayingPrefix = "Now playing, "
    /// What the bar's name has between the track's title and its artist.
    private static let nowPlayingBy = " by "

    /// The title of the track the now-playing bar names, once it does.
    func playingTitle() throws -> String? {
        let name = try elements(of: .button)
            .lazy.flatMap { self.names($0) }
            .first { $0.hasPrefix(Self.nowPlayingPrefix) }
        return name.flatMap { name in
            name.dropFirst(Self.nowPlayingPrefix.count)
                .components(separatedBy: Self.nowPlayingBy).first
        }
    }

    /// Whether the now-playing bar names the track titled `title`, such as
    /// "Now playing, Harbor Lights by Mara Quill".
    func isPlaying(_ title: String) throws -> Bool {
        try element(
            startingWith: Self.nowPlayingPrefix + title + Self.nowPlayingBy,
            as: .button
        ) != nil
    }
}
