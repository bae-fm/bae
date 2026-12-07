import XCTest

/// The album playback is on as the app opens its library, which holds no
/// other: one WAV file of silent CD audio for each of `tracks`, which the
/// launch writes. bae-library's `LibraryFixture` reads it, and the app writes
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

    private enum CodingKeys: String, CodingKey {
        case albums, playing, playlists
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

/// The app, launched on a library of its own in a fresh temporary bae
/// directory with its keys in an in-memory keychain, and the folder that
/// holds that directory's fixture and the app's log.
@MainActor
struct LaunchedApp {
    let app: XCUIApplication
    let root: URL
    /// The app's log, at every level, which a test attaches and, when it
    /// failed, prints into the job log.
    let log: URL

    /// Launch the app, creating its library when `createsLibrary`, holding
    /// `playing` alone when given and otherwise nothing.
    static func start(createsLibrary: Bool, playing: PlayingFixture?) throws -> LaunchedApp {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: root,
            withIntermediateDirectories: true
        )
        let app = XCUIApplication()
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        if createsLibrary {
            app.launchEnvironment["BAE_UI_TESTING_CREATE_LIBRARY"] = "1"
        }
        let log = root.appendingPathComponent("app.log")
        app.launchEnvironment["BAE_UI_TESTING_LOG"] = log.path
        if let playing {
            let fixture = root.appendingPathComponent("library.json")
            let encoder = JSONEncoder()
            encoder.keyEncodingStrategy = .convertToSnakeCase
            try encoder.encode(EncodedFixture(playing, under: root)).write(to: fixture)
            app.launchEnvironment["BAE_UI_TESTING_LIBRARY_FIXTURE"] = fixture.path
        }
        app.launch()
        return LaunchedApp(app: app, root: root, log: log)
    }

    /// Return once the library screen shows.
    func libraryOpened() throws -> XCUIApplication {
        // The library screen's bar shows More once the library is open.
        guard app.buttons["More"].appears(timeout: 30) else {
            throw LibraryDidNotOpen()
        }
        return app
    }

    /// End the app and delete its folder.
    func end() throws {
        app.terminate()
        try FileManager.default.removeItem(at: root)
    }
}

extension XCTestCase {
    /// Launch the app on a library of its own, holding `playing` alone when
    /// given and otherwise nothing, and return once the library screen
    /// shows; the test ends it.
    @MainActor
    func launchApp(playing: PlayingFixture? = nil) throws -> XCUIApplication {
        try startApp(createsLibrary: true, playing: playing).libraryOpened()
    }

    /// Launch the app as on an iPhone with no library; the test ends it.
    @MainActor
    func launchAppWithNoLibrary() throws -> XCUIApplication {
        try startApp(createsLibrary: false, playing: nil).app
    }

    /// Attach `launched`'s log to the test, and print it with the app's
    /// accessibility tree when the test failed.
    @MainActor
    func attachLog(of launched: LaunchedApp) throws {
        let text = try String(contentsOf: launched.log, encoding: .utf8)
        let attachment = XCTAttachment(string: text)
        attachment.name = "app.log"
        attachment.lifetime = .keepAlways
        add(attachment)
        if (testRun?.totalFailureCount ?? 0) > 0 {
            print("---- app log of \(name) ----\n\(text)---- end ----")
            let shown = String(launched.app.debugDescription.prefix(60_000))
            print(
                "---- accessibility tree of \(name) ----\n\(shown)\n---- end ----"
            )
        }
    }

    @MainActor
    private func startApp(
        createsLibrary: Bool,
        playing: PlayingFixture?
    ) throws -> LaunchedApp {
        let launched = try LaunchedApp.start(createsLibrary: createsLibrary, playing: playing)
        let app = launched.app
        let log = launched.log
        addTeardownBlock {
            try FileManager.default.removeItem(at: launched.root)
        }
        // This block runs after the one that ends the app. When ending the app
        // fails, the failed test prints what the app and its process were
        // doing, since the block before it ran while the app still ran.
        addTeardownBlock { [self, app] in
            guard (testRun?.totalFailureCount ?? 0) > 0 else { return }
            let text = try String(contentsOf: log, encoding: .utf8)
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
        addTeardownBlock { [self] in
            try attachLog(of: launched)
        }
        return launched
    }
}

extension XCUIElement {
    /// Whether the element shows, waiting up to `timeout` seconds for it
    /// only when it does not show yet: `waitForExistence` takes about a
    /// second before its first check, even for an element already there.
    func appears(timeout: TimeInterval) -> Bool {
        exists || waitForExistence(timeout: timeout)
    }
}

extension XCUIElementQuery {
    /// The element whose name starts with `words`, such as a row that reads
    /// its title then its subtitle.
    func starting(with words: String) -> XCUIElement {
        matching(NSPredicate(format: "label BEGINSWITH %@", words)).firstMatch
    }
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
