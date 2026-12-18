import SilentCDAudio
import XCTest

/// The album playback is on as the app opens its library, which holds no
/// other: one WAV file of silent CD audio for each of `tracks`, which the
/// launch writes. bae-app-base's `LibraryFixture` reads it, and the app writes
/// it straight into the library's tables as it opens the library, before any
/// of its services starts.
struct PlayingFixture {
    /// One track of the album, and how long its file plays.
    struct Track {
        let title: String
        let seconds: Int
    }

    let title: String
    let artists: [String]
    let tracks: [Track]
    /// The number of the track playback is on, from 1.
    let track: Int
    /// How far into that track playback is.
    let positionMs: Int
}

/// A fixture as the app reads it, with the playing album's files at their
/// paths.
struct EncodedFixture: Encodable {
    struct Playing: Encodable {
        let title: String
        let artists: [String]
        let trackFiles: [TrackFile]
        let track: Int
        let positionMs: Int
    }

    struct TrackFile: Encodable {
        let title: String
        let file: String
    }

    private enum CodingKeys: String, CodingKey {
        case albums, playing, playlists, works
    }

    let playing: Playing

    /// `fixture` with its track files written in `root`.
    init(_ fixture: PlayingFixture, under root: URL) throws {
        playing = Playing(
            title: fixture.title,
            artists: fixture.artists,
            trackFiles: try fixture.tracks.enumerated()
                .map { index, track in
                    let file = root.appendingPathComponent(
                        String(format: "%02d.wav", index + 1)
                    )
                    try SilentCDAudio.wav(seconds: track.seconds).write(to: file)
                    return TrackFile(title: track.title, file: file.path)
                },
            track: fixture.track,
            positionMs: fixture.positionMs
        )
    }

    func encode(to encoder: any Encoder) throws {
        var keyed = encoder.container(keyedBy: CodingKeys.self)
        // The library holds the playing album and nothing else.
        try keyed.encode([String](), forKey: .albums)
        try keyed.encode(playing, forKey: .playing)
        try keyed.encode([String](), forKey: .playlists)
        try keyed.encode([String](), forKey: .works)
    }
}

extension PlayingFixture {
    /// An album of two tracks, paused at the start of the first.
    static let twoTracks = PlayingFixture(
        title: "Album Title",
        artists: ["Artist Name"],
        tracks: ["First Track", "Second Track"]
            .map { PlayingFixture.Track(title: $0, seconds: 20) },
        track: 1,
        positionMs: 0
    )
}

extension XCUIApplication {
    /// Tap the mini player's track to open the full player on
    /// `PlayingFixture.twoTracks`, and return the player.
    @MainActor
    func openFullPlayer() -> XCUIElement {
        let track = buttons.starting(with: "Now playing, First Track")
        XCTAssertTrue(track.appears(timeout: 30))
        track.tap()
        let player = otherElements["Now playing"]
        XCTAssertTrue(player.appears(timeout: 30))
        return player
    }
}
