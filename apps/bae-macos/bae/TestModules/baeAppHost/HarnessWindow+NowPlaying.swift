import Testing

/// What the now-playing bar says plays, and what the queue lists.
extension HarnessWindow {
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

    /// The titles of the tracks the queue lists under Up next, in order:
    /// those of its texts that `isTitle` takes.
    func upNext(
        listing isTitle: (String) -> Bool = { $0.contains(" Track ") }
    ) throws -> [String] {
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
                    && isTitle($0.text)
            }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map(\.text)
    }
}
