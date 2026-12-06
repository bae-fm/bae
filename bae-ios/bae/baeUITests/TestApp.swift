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
        let tracks: [PlayingTrack]
        /// The number of the track playback is on, from 1.
        let track: Int
        /// How far into that track playback is.
        let positionMs: Int
    }

    /// One track of the playing album, and how long its file plays.
    struct PlayingTrack {
        let title: String
        let seconds: Int
    }

    /// One of the person's own private playlists, holding `tracks` in
    /// order.
    struct Playlist: Encodable {
        let name: String
        let tracks: [PlaylistTrack]
    }

    /// The track titled `track` on the album titled `album`.
    struct PlaylistTrack: Encodable {
        let album: String
        let track: String
    }

    /// The library's albums in the order they were added, so the last is
    /// newest.
    var albums: [Album] = []
    var playing: Playing?
    /// The playlists, in the order they were made.
    var playlists: [Playlist] = []

    var isEmpty: Bool {
        albums.isEmpty && playing == nil && playlists.isEmpty
    }
}

/// A fixture as the app reads it, with the playing album's files at their
/// paths.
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

    let albums: [LibraryFixture.Album]
    let playing: Playing?
    let playlists: [LibraryFixture.Playlist]

    /// `fixture` with the playing album's track files written in `root`.
    init(_ fixture: LibraryFixture, under root: URL) throws {
        albums = fixture.albums
        playlists = fixture.playlists
        playing = try fixture.playing.map { playing in
            Playing(
                title: playing.title,
                artists: playing.artists,
                trackFiles: try playing.tracks.enumerated()
                    .map { index, track in
                        let file = root.appendingPathComponent(
                            String(format: "%02d.wav", index + 1)
                        )
                        try SilentCDAudio.wav(seconds: track.seconds).write(to: file)
                        return TrackFile(title: track.title, file: file.path)
                    },
                track: playing.track,
                positionMs: playing.positionMs
            )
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
        guard app.buttons["More"].appears(timeout: 30) else {
            throw LibraryDidNotOpen()
        }
        return app
    }

    /// Launch the app on an album of four tracks, paused at the start of the
    /// first.
    @MainActor
    func launchPlaying() throws -> XCUIApplication {
        try launchApp(
            library: LibraryFixture(
                playing: LibraryFixture.Playing(
                    title: "Album Title",
                    artists: ["Artist Name"],
                    tracks: ["First Track", "Second Track", "Third Track", "Fourth Track"]
                        .map { LibraryFixture.PlayingTrack(title: $0, seconds: 20) },
                    track: 1,
                    positionMs: 0
                )
            )
        )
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
        // This block runs after the one that ends the app. When ending the app
        // fails, the failed test prints what the app and its process were
        // doing, since the block before it ran while the app still ran.
        addTeardownBlock { [self, app] in
            guard (testRun?.totalFailureCount ?? 0) > 0 else { return }
            let text = try String(contentsOf: appLog, encoding: .utf8)
            print(
                "---- after the app ended, of \(name) ----\n"
                    + "state: \(app.state.rawValue) (1 not running, 2 suspended, "
                    + "3 background, 4 foreground)\n"
                    + "process: \(processState(logged: text))\n"
                    + "app log:\n\(text)---- end ----"
            )
        }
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

extension XCTestCase {
    /// Wait until `condition` holds, failing the test with `description`
    /// once 30 seconds pass without it.
    @MainActor
    func wait(until condition: @escaping () -> Bool, _ description: String) {
        // A predicate expectation checks first about a second after it
        // starts, so a condition that already holds returns at once.
        if condition() { return }
        let holds = XCTNSPredicateExpectation(
            predicate: NSPredicate { _, _ in condition() },
            object: nil
        )
        holds.expectationDescription = description
        XCTAssertEqual(XCTWaiter().wait(for: [holds], timeout: 30), .completed, description)
    }
}

extension XCUIApplication {
    /// How many times SwiftUI has done the work the app calls `work`
    /// (`SwiftUIWork`) since the app launched, as the app's log says. A
    /// gesture's events reach the app before XCTest returns from the
    /// gesture, so a read right after it counts all of it.
    func swiftUIWork(_ work: String) throws -> Int {
        let path = try XCTUnwrap(launchEnvironment["BAE_UI_TESTING_LOG"])
        let text = try String(contentsOfFile: path, encoding: .utf8)
        let line = " debug [SwiftUIWork] \(work)"
        return text.split(separator: "\n").filter { $0.hasSuffix(line) }.count
    }
}

extension XCUIElement {
    /// Whether the element shows, waiting up to `timeout` seconds for it
    /// only when it does not show yet: `waitForExistence` takes about a
    /// second before its first check, even for an element already there.
    func appears(timeout: TimeInterval) -> Bool {
        exists || waitForExistence(timeout: timeout)
    }

    /// Whether the element is gone, waiting up to `timeout` seconds for it
    /// only when it still shows.
    func disappears(timeout: TimeInterval) -> Bool {
        !exists || waitForNonExistence(timeout: timeout)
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

extension XCUIApplication {
    /// Open the track menu of the track row that reads `title`, with a long
    /// press, and return once the row exists.
    @MainActor
    func openTrackMenu(of title: String) {
        let row = buttons.containing(title)
        XCTAssertTrue(row.waitForExistence(timeout: 30))
        row.press(forDuration: 1.0)
    }
}

extension XCUIApplication {
    /// Tap the mini player's track to open the full player on the album
    /// `launchPlaying` opens on, and return the player.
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

/// The launched app never showed its library.
private struct LibraryDidNotOpen: Error {}

/// The kernel's state of the app's process, whose id the app wrote to its
/// log as it launched.
private func processState(logged text: String) -> String {
    guard
        let line = text.split(separator: "\n")
            .first(where: {
                $0.contains("application launched, pid ")
            }),
        let number = Int32(line.split(separator: " ").last ?? "")
    else { return "the app's log names no process id" }
    var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, number]
    var info = kinfo_proc()
    var size = MemoryLayout<kinfo_proc>.stride
    guard sysctl(&mib, UInt32(mib.count), &info, &size, nil, 0) == 0, size > 0
    else { return "pid \(number) has no process" }
    let names = [1: "idle", 2: "running", 3: "sleeping", 4: "stopped", 5: "zombie"]
    let stat = Int(info.kp_proc.p_stat)
    return "pid \(number) is \(names[stat] ?? "state \(stat)"), "
        + "flags \(String(info.kp_proc.p_flag, radix: 16))"
}
