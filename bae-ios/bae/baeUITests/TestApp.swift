import XCTest

/// The state a UI test opens the app's library on, as bae-library's
/// `LibraryFixture` reads it. The app writes it straight into the library's
/// tables as it opens the library, before any of its services starts.
struct LibraryFixture {
    /// One album, as the grid lists it. Its tracks play nothing.
    struct Album: Encodable {
        let title: String
        /// Who the album is credited to, in credit order.
        let artists: [String]
        let tracks: [String]
    }

    /// The album playback is on as the app opens, added after `albums`: one
    /// WAV file of silent CD audio for each of `tracks`, which the launch
    /// writes.
    struct Playing {
        let title: String
        let artists: [String]
        let tracks: [SilentTrack]
        /// The number of the track playback is on, from 1.
        let track: Int
        /// How far into that track playback is.
        let positionMs: Int
    }

    /// One track of an album whose files the launch writes, and how long
    /// its file of silent CD audio plays.
    struct SilentTrack {
        let title: String
        let seconds: Int
    }

    /// Another of the person's devices, which the launch pairs with the
    /// library and which alone holds the files of its albums, added after
    /// `albums` and before the album playing: the iPhone lists each such
    /// album as on that device.
    struct OtherDevice {
        let name: String
        let albums: [OtherDeviceAlbum]
    }

    /// An album of the other device: one WAV file of silent CD audio for
    /// each of `tracks`, which the launch writes.
    struct OtherDeviceAlbum {
        let title: String
        let artists: [String]
        let tracks: [SilentTrack]
    }

    /// The library's albums in the order they were added, so the last is
    /// newest.
    var albums: [Album] = []
    var playing: Playing?
    var otherDevice: OtherDevice?

    var isEmpty: Bool {
        albums.isEmpty && playing == nil && otherDevice == nil
    }
}

/// A fixture as the app reads it, with the playing album's and the other
/// device's files at their paths.
private struct EncodedFixture: Encodable {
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

    struct OtherDevice: Encodable {
        let name: String
        let albums: [OtherDeviceAlbum]
    }

    struct OtherDeviceAlbum: Encodable {
        let title: String
        let artists: [String]
        let tracks: [TrackFile]
    }

    let albums: [LibraryFixture.Album]
    let playing: Playing?
    let otherDevice: OtherDevice?

    /// `fixture` with the playing album's and the other device's track files
    /// written in folders of `root`.
    init(_ fixture: LibraryFixture, under root: URL) throws {
        albums = fixture.albums
        playing = try fixture.playing.map { playing in
            Playing(
                title: playing.title,
                artists: playing.artists,
                trackFiles: try Self.trackFiles(
                    playing.tracks,
                    in: root.appendingPathComponent("playing", isDirectory: true)
                ),
                track: playing.track,
                positionMs: playing.positionMs
            )
        }
        otherDevice = try fixture.otherDevice.map { device in
            OtherDevice(
                name: device.name,
                albums: try device.albums.enumerated()
                    .map { index, album in
                        OtherDeviceAlbum(
                            title: album.title,
                            artists: album.artists,
                            tracks: try Self.trackFiles(
                                album.tracks,
                                in: root.appendingPathComponent(
                                    "other-device-\(index + 1)",
                                    isDirectory: true
                                )
                            )
                        )
                    }
            )
        }
    }

    /// A WAV file of silent CD audio for each of `tracks`, written in
    /// `folder` and numbered in order.
    private static func trackFiles(
        _ tracks: [LibraryFixture.SilentTrack],
        in folder: URL
    ) throws -> [TrackFile] {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        return try tracks.enumerated()
            .map { index, track in
                let file = folder.appendingPathComponent(String(format: "%02d.wav", index + 1))
                try SilentCDAudio.wav(seconds: track.seconds).write(to: file)
                return TrackFile(title: track.title, file: file.path)
            }
    }
}

extension XCTestCase {
    /// Launch the app on a library of its own, in a fresh temporary bae
    /// directory with its keys in an in-memory keychain, holding the state
    /// `library` names, and return once the library screen shows.
    @MainActor
    func launchApp(library: LibraryFixture = LibraryFixture()) throws -> XCUIApplication {
        let app = try startApp(createsLibrary: true, library: library)
        // The library screen's bar shows More once the library is open.
        guard app.buttons["More"].waitForExistence(timeout: 30) else {
            throw LibraryDidNotOpen()
        }
        return app
    }

    /// Launch the app as on an iPhone with no library, in a fresh temporary
    /// bae directory with its keys in an in-memory keychain.
    @MainActor
    func launchAppWithNoLibrary() throws -> XCUIApplication {
        try startApp(createsLibrary: false, library: LibraryFixture())
    }

    @MainActor
    private func startApp(
        createsLibrary: Bool,
        library: LibraryFixture
    ) throws -> XCUIApplication {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: root,
            withIntermediateDirectories: true
        )
        addTeardownBlock {
            try FileManager.default.removeItem(at: root)
        }

        let app = XCUIApplication()
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        if createsLibrary {
            app.launchEnvironment["BAE_UI_TESTING_CREATE_LIBRARY"] = "1"
        }
        // The app's log, at every level, which the test attaches and, when it
        // failed, prints into the job log.
        let appLog = root.appendingPathComponent("app.log")
        app.launchEnvironment["BAE_UI_TESTING_LOG"] = appLog.path
        if !library.isEmpty {
            let fixture = root.appendingPathComponent("library.json")
            let encoder = JSONEncoder()
            encoder.keyEncodingStrategy = .convertToSnakeCase
            try encoder.encode(EncodedFixture(library, under: root)).write(to: fixture)
            app.launchEnvironment["BAE_UI_TESTING_LIBRARY_FIXTURE"] = fixture.path
        }
        app.launch()
        addTeardownBlock { app.terminate() }
        // XCTest runs teardown blocks in reverse order, so this block runs
        // before the one that ends the app, while the app is still running.
        addTeardownBlock { [self, app] in
            let text = try String(contentsOf: appLog, encoding: .utf8)
            let attachment = XCTAttachment(string: text)
            attachment.name = "app.log"
            attachment.lifetime = .keepAlways
            add(attachment)
            if (testRun?.totalFailureCount ?? 0) > 0 {
                print("---- app log of \(name) ----\n\(text)---- end ----")
                let shown = String(app.debugDescription.prefix(60_000))
                print(
                    "---- accessibility tree of \(name) ----\n\(shown)\n---- end ----"
                )
            }
        }
        return app
    }
}

extension XCUIElementQuery {
    /// The element whose name starts with `words`, such as a row that reads
    /// its title then its subtitle.
    func starting(with words: String) -> XCUIElement {
        matching(NSPredicate(format: "label BEGINSWITH %@", words)).firstMatch
    }

    /// The element whose name holds `words`, such as a track's row, which
    /// reads its number, its title and its length.
    func containing(_ words: String) -> XCUIElement {
        matching(NSPredicate(format: "label CONTAINS %@", words)).firstMatch
    }
}

/// The launched app never showed its library.
private struct LibraryDidNotOpen: Error {}
