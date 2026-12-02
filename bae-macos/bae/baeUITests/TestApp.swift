import AppKit
import XCTest

/// The state a UI test opens the app's library on, as bae-library's
/// `LibraryFixture` reads it. The app writes it straight into the library's
/// tables as it opens the library, before any of its services starts.
struct LibraryFixture {
    /// One album, as the grid lists it.
    struct Album: Encodable {
        let title: String
        /// Who the album is credited to, in credit order.
        let artists: [String]
        let tracks: [String]
    }

    /// A folder the library watches, named below the test's own folder, and
    /// the candidates the import list lists under it. Nothing is on disk
    /// there: the import list reads as the fixture states it.
    struct WatchedFolder {
        let name: String
        let candidates: [Candidate]
    }

    /// One candidate folder of FLAC tracks, in one of Found's states.
    struct Candidate: Encodable {
        /// The folder's name, which the import list shows.
        let folder: String
        /// Its tracks' file names.
        let tracks: [String]
        let state: CandidateState
    }

    /// A state of Found's that the stored rows hold.
    enum CandidateState: String, Encodable {
        case notLookedUp = "not_looked_up"
        case needsYou = "needs_you"
        case identified
        case unmatched
        case lookupError = "lookup_error"
        case error
        case importError = "import_error"
    }

    /// The album playback is on as the app opens, added after `albums`: a
    /// disc image of silent CD audio the launch writes, which a CUE sheet
    /// carves into `tracks`.
    struct Playing {
        let title: String
        let artists: [String]
        let tracks: [PlayingTrack]
        /// The number of the track playback is on, from 1.
        let track: Int
        /// How far into that track's stream playback is: its pregap, then
        /// the track.
        let positionMs: Int
    }

    /// One track of the playing album's disc image.
    struct PlayingTrack {
        let title: String
        /// The track's own audio.
        let seconds: Int
        /// The audio before its INDEX 01 that belongs to it; none at 0.
        let pregapSeconds: Int
    }

    /// The library's albums in the order they were added, so the last is
    /// newest.
    var albums: [Album] = []
    var watchedFolders: [WatchedFolder] = []
    var playing: Playing?

    var isEmpty: Bool {
        albums.isEmpty && watchedFolders.isEmpty && playing == nil
    }
}

/// A fixture as the app reads it, with every folder at its path.
private struct EncodedFixture: Encodable {
    struct WatchedFolder: Encodable {
        let path: String
        let candidates: [LibraryFixture.Candidate]
    }

    struct Playing: Encodable {
        let title: String
        let artists: [String]
        let cueSheet: String
        let track: Int
        let positionMs: Int
    }

    let albums: [LibraryFixture.Album]
    let watchedFolders: [WatchedFolder]
    let playing: Playing?

    /// `fixture` with its folders under `root`, and the playing album's disc
    /// image and sheet written there.
    init(_ fixture: LibraryFixture, under root: URL) throws {
        albums = fixture.albums
        watchedFolders = fixture.watchedFolders.map { folder in
            WatchedFolder(
                path: root.appendingPathComponent(folder.name).path,
                candidates: folder.candidates
            )
        }
        playing = try fixture.playing.map { playing in
            Playing(
                title: playing.title,
                artists: playing.artists,
                cueSheet: try writeDiscImage(playing.tracks, in: root).path,
                track: playing.track,
                positionMs: playing.positionMs
            )
        }
    }
}

/// Write a WAV disc image of silent CD audio holding `tracks` one after the
/// other, each its pregap then its own audio, and the CUE sheet carving it,
/// in `folder`. Returns the sheet.
private func writeDiscImage(
    _ tracks: [LibraryFixture.PlayingTrack],
    in folder: URL
) throws -> URL {
    var sheet = "FILE \"disc.wav\" WAVE\n"
    var seconds = 0
    for (index, track) in tracks.enumerated() {
        sheet += String(format: "  TRACK %02d AUDIO\n", index + 1)
        sheet += "    TITLE \"\(track.title)\"\n"
        if track.pregapSeconds > 0 {
            sheet += "    INDEX 00 \(cuePosition(seconds: seconds))\n"
            seconds += track.pregapSeconds
        }
        sheet += "    INDEX 01 \(cuePosition(seconds: seconds))\n"
        seconds += track.seconds
    }
    try SilentCDAudio.wav(seconds: seconds)
        .write(to: folder.appendingPathComponent("disc.wav"))
    let sheetFile = folder.appendingPathComponent("disc.cue")
    try sheet.write(to: sheetFile, atomically: true, encoding: .utf8)
    return sheetFile
}

/// A CUE sheet's `mm:ss:ff` for a whole number of seconds.
private func cuePosition(seconds: Int) -> String {
    String(format: "%02d:%02d:00", seconds / 60, seconds % 60)
}

extension XCTestCase {
    /// The arguments that state `defaults` to the app, and with a playing
    /// album, "Restore on launch", without which the app opens on nothing
    /// playing whatever the library last played.
    static func launchArguments(
        library: LibraryFixture,
        defaults: [String: String]
    ) -> [String] {
        var arguments: [String] = []
        if library.playing != nil {
            arguments += ["-persistPlayback", "YES"]
        }
        for (name, value) in defaults.sorted(by: { $0.key < $1.key }) {
            arguments += ["-\(name)", value]
        }
        return arguments
    }

    /// Launches `app` and brings it to the front, and prints where the time
    /// went.
    @MainActor
    static func start(_ app: XCUIApplication) {
        let launching = CACurrentMediaTime()
        launchBegan = (launching, Date().timeIntervalSince1970)
        app.launch()
        let launched = CACurrentMediaTime()
        app.activate()
        print(
            "LAUNCH launch \(Int((launched - launching) * 1000)) ms, activate \(Int((CACurrentMediaTime() - launched) * 1000)) ms"
        )
    }

    /// When the last launch began, on `CACurrentMediaTime`'s clock and the
    /// calendar's.
    nonisolated(unsafe) static var launchBegan = (media: 0.0, epoch: 0.0)

    /// Prints when the app's process started its main function, and when it
    /// posted `grid_ready`, after the launch call began.
    static func printStartup(log: URL, folder: URL) {
        let first = (try? String(contentsOf: log, encoding: .utf8))?
            .split(separator: "\n").first?
            .split(separator: " ").first
            .flatMap { Double($0) }
        let posted =
            MotionRecording(folder: folder).events()
            .first { $0["event"] as? String == "grid_ready" }?["posted"]
            as? Double
        func ms(_ value: Double?, from base: Double) -> String {
            value.map { "\(Int(($0 - base) * 1000)) ms" } ?? "never"
        }
        for line in (try? String(contentsOf: log, encoding: .utf8))?
            .split(separator: "\n") ?? []
        {
            let parts = line.split(separator: " ", maxSplits: 1)
            guard let time = parts.first.flatMap({ Double($0) }),
                parts.count > 1
            else { continue }
            print(
                "APPLOG +\(Int((time - launchBegan.epoch) * 1000)) ms \(parts[1].prefix(110))"
            )
        }
        print(
            "STARTUP app main at \(ms(first, from: launchBegan.epoch)), grid_ready posted at \(ms(posted, from: launchBegan.media)) after the launch call began"
        )
    }

    /// Ends `app` at once. The test's library is thrown away with its home
    /// folder, so the app needs no graceful quit, which closes the library
    /// and takes seconds that the next test's launch would wait for.
    @MainActor
    static func end(_ app: XCUIApplication) {
        let running = NSRunningApplication.runningApplications(
            withBundleIdentifier: "fm.bae.desktop.xcode"
        )
        guard !running.isEmpty else { return app.terminate() }
        for app in running { app.forceTerminate() }
    }

    /// Launch the app on a library of its own, under a fresh `HOME`, holding
    /// the state `library` names, with `defaults` read in place of the app's
    /// user defaults of those names, and return once the library is open. The
    /// app's user defaults are those of the person running the test, which
    /// `HOME` does not move, so a test states a default here rather than
    /// changing it in the app.
    @MainActor
    func launchApp(
        library: LibraryFixture = LibraryFixture(),
        defaults: [String: String] = [:],
        recordingMotionIn motionFolder: URL? = nil
    ) throws -> XCUIApplication {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let home = root.appendingPathComponent("home", isDirectory: true)
        try FileManager.default.createDirectory(
            at: home,
            withIntermediateDirectories: true
        )
        addTeardownBlock { try FileManager.default.removeItem(at: root) }

        let app = XCUIApplication()
        app.launchEnvironment["HOME"] = home.path
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        app.launchEnvironment["BAE_UI_TESTING_CREATE_LIBRARY"] = "1"
        // The app's log, at every level, which the test attaches and, when it
        // failed, prints into the job log.
        let appLog = root.appendingPathComponent("app.log")
        app.launchEnvironment["BAE_UI_TESTING_LOG"] = appLog.path
        if let motionFolder {
            MotionRecording(folder: motionFolder).configure(app)
        }
        if !library.isEmpty {
            let fixture = root.appendingPathComponent("library.json")
            let encoder = JSONEncoder()
            encoder.keyEncodingStrategy = .convertToSnakeCase
            try encoder.encode(EncodedFixture(library, under: root))
                .write(to: fixture)
            app.launchEnvironment["BAE_UI_TESTING_LIBRARY_FIXTURE"] =
                fixture.path
        }
        app.launchArguments += Self.launchArguments(
            library: library,
            defaults: defaults
        )
        Self.start(app)
        addTeardownBlock { Self.end(app) }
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
                // What the app showed when the test failed, cut to what a
                // job log can hold.
                let shown = String(app.debugDescription.prefix(60_000))
                print(
                    "---- accessibility tree of \(name) ----\n\(shown)\n---- end ----"
                )
            }
        }
        // A recording's app says when the grid shows its first rows.
        if let motionFolder {
            try awaitGrid(in: motionFolder)
            Self.printStartup(log: appLog, folder: motionFolder)
            return app
        }
        // The window says "Loading…" until the library opens, and only then
        // shows the title bar's Library section.
        guard
            app.windows.firstMatch.sectionTab("Library")
                .appears()
        else {
            throw LibraryDidNotOpen()
        }
        return app
    }
}

/// A user default the app stores as JSON, for `launchApp`'s `defaults`: the
/// property list data of `json`.
func storedDefault(json: String) -> String {
    let hex = json.utf8.map { String(format: "%02x", $0) }.joined()
    return "<\(hex)>"
}

extension XCUIElement {
    /// Whether the element exists within the hang guard. An element that
    /// already exists returns at once: XCUIElement's own wait spends a
    /// polling interval of about a second on it.
    func appears() -> Bool {
        exists || waitForExistence(timeout: HangGuard.seconds)
    }

    /// Whether the element is gone within the hang guard, at once when it
    /// already is.
    func disappears() -> Bool {
        !exists || waitForNonExistence(timeout: HangGuard.seconds)
    }

    /// The title bar's tab that selects the section named `name`: the strip
    /// reports each tab as a radio button with the tab subrole, which
    /// XCUITest reports as its own element type, `.tab`.
    func sectionTab(_ name: String) -> XCUIElement {
        descendants(matching: .tab)
            .matching(NSPredicate(format: "label == %@", name))
            .firstMatch
    }
}

extension XCUIElement {
    /// The now-playing bar's button for the track titled `title`, whose name
    /// also says the artist, such as "Now playing, Harbor Lights by Mara Quill".
    func nowPlayingButton(_ title: String) -> XCUIElement {
        buttons
            .matching(
                NSPredicate(
                    format: "label BEGINSWITH %@",
                    "Now playing, \(title) by "
                )
            )
            .firstMatch
    }
}

extension XCTestCase {
    /// Waits for the app that records into `folder` to show its grid.
    fileprivate func awaitGrid(in folder: URL) throws {
        guard
            MotionRecording(folder: folder)
                .waitFor(.gridReady, within: 30)
        else { throw LibraryDidNotOpen() }
    }
}

/// The launched app never showed its library.
private struct LibraryDidNotOpen: Error {}
