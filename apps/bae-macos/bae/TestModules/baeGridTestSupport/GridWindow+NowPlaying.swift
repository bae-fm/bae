import Testing

@testable import baeAppHost

/// What the now-playing bar says plays.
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
    /// "Now playing, Track Title by Artist Name".
    func isPlaying(_ title: String) throws -> Bool {
        try element(
            startingWith: Self.nowPlayingPrefix + title + Self.nowPlayingBy,
            as: .button
        ) != nil
    }
}
